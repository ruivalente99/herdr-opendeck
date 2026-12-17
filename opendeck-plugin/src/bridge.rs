use crate::state::{AppState, HerdrSnapshot, ProviderLauncherPrefs};
use log::{debug, info, warn};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;
const HEADER_LIMIT: usize = 16 * 1024;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageUpdateRequest {
    page: Option<usize>,
    delta: Option<isize>,
    page_size: Option<usize>,
    #[serde(default = "default_wrap")]
    wrap: bool,
}

fn default_wrap() -> bool {
    true
}

pub async fn spawn_bridge_server(port: u16, state: Arc<AppState>) -> std::io::Result<std::net::SocketAddr> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    let addr = listener.local_addr()?;
    info!("Herdr OpenDeck bridge listening on http://{}", addr);

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _peer)) => {
                    let st = Arc::clone(&state);
                    tokio::spawn(async move {
                        if let Err(err) = handle_connection(stream, st).await {
                            debug!("bridge connection closed: {}", err);
                        }
                    });
                }
                Err(err) => {
                    warn!("bridge accept error: {}", err);
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    });

    Ok(addr)
}

async fn handle_connection(mut stream: TcpStream, state: Arc<AppState>) -> std::io::Result<()> {
    let req = match read_http_request(&mut stream).await? {
        Some(r) => r,
        None => return Ok(()),
    };

    if req.method == "OPTIONS" {
        return write_http_response(&mut stream, 204, "No Content", "").await;
    }

    let (path, query) = split_path_query(&req.target);

    match (req.method.as_str(), path) {
        ("GET", "/api/health") => {
            let meta = state.page_meta().await;
            let body = json!({
                "ok": true,
                "version": env!("CARGO_PKG_VERSION"),
                "connected": meta.connected,
                "page": meta.page,
                "pageSize": meta.page_size,
                "totalPages": meta.total_pages,
                "agentCount": meta.agent_count,
            })
            .to_string();
            write_http_response(&mut stream, 200, "OK", &body).await
        }

        ("POST", "/api/state") => match serde_json::from_slice::<HerdrSnapshot>(&req.body) {
            Ok(snapshot) => {
                let meta = state.update_snapshot(snapshot).await;
                let body = json!({
                    "ok": true,
                    "page": meta.page,
                    "pageSize": meta.page_size,
                    "totalPages": meta.total_pages,
                    "agentCount": meta.agent_count,
                })
                .to_string();
                write_http_response(&mut stream, 200, "OK", &body).await
            }
            Err(err) => {
                let msg = format!("Invalid snapshot JSON: {}", err);
                state.record_error(msg.clone()).await;
                let body = json!({ "ok": false, "error": msg }).to_string();
                write_http_response(&mut stream, 400, "Bad Request", &body).await
            }
        },

        ("GET", "/api/commands/poll") => {
            let wait_ms = query
                .get("waitMs")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(15000)
                .clamp(50, 25000);

            let mut cmds = state.drain_commands().await;
            if cmds.is_empty() {
                let notified = state.cmd_notify.notified();
                let _ = tokio::time::timeout(Duration::from_millis(wait_ms), notified).await;
                cmds = state.drain_commands().await;
            }
            let meta = state.page_meta().await;
            let body = json!({
                "commands": cmds,
                "page": meta.page,
                "pageSize": meta.page_size,
                "totalPages": meta.total_pages,
                "agentCount": meta.agent_count,
            })
            .to_string();
            write_http_response(&mut stream, 200, "OK", &body).await
        }

        ("POST", "/api/bridge-closed") => {
            state.mark_bridge_closed().await;
            let body = json!({ "ok": true }).to_string();
            write_http_response(&mut stream, 200, "OK", &body).await
        }

        ("GET", "/api/debug") => {
            let report = state.debug_report().await;
            write_http_response(&mut stream, 200, "OK", &report.to_string()).await
        }

        ("GET", "/api/providers") => {
            let payload = state.providers_api_payload().await;
            write_http_response(&mut stream, 200, "OK", &payload.to_string()).await
        }

        ("POST", "/api/providers") => match serde_json::from_slice::<ProviderLauncherPrefs>(&req.body) {
            Ok(prefs) => {
                state.set_provider_prefs(prefs, true).await;
                let payload = state.providers_api_payload().await;
                write_http_response(&mut stream, 200, "OK", &payload.to_string()).await
            }
            Err(err) => {
                let body = json!({ "ok": false, "error": format!("Invalid provider prefs: {}", err) }).to_string();
                write_http_response(&mut stream, 400, "Bad Request", &body).await
            }
        },

        ("GET", "/api/logs") => {
            let tail = query
                .get("tail")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(80)
                .clamp(1, 500);
            let plugin_lines = crate::diagnostics::read_tail_lines(&crate::diagnostics::plugin_log_path(), tail);
            let crash_lines = crate::diagnostics::read_tail_lines(&crate::diagnostics::crash_log_path(), tail);
            let body = json!({
                "ok": true,
                "pluginLogPath": crate::diagnostics::plugin_log_path(),
                "crashLogPath": crate::diagnostics::crash_log_path(),
                "hasCrashes": !crash_lines.is_empty(),
                "pluginLog": plugin_lines,
                "crashLog": crash_lines,
            })
            .to_string();
            write_http_response(&mut stream, 200, "OK", &body).await
        }

        ("POST", "/api/debug/refresh") => {
            state.render_notify.notify_waiters();
            let body = json!({ "ok": true }).to_string();
            write_http_response(&mut stream, 200, "OK", &body).await
        }

        ("POST", "/api/debug/clear-logs") => {
            state.clear_errors().await;
            let _ = std::fs::remove_file(crate::diagnostics::crash_log_path());
            let body = json!({ "ok": true }).to_string();
            write_http_response(&mut stream, 200, "OK", &body).await
        }

        ("POST", "/api/page") => match serde_json::from_slice::<PageUpdateRequest>(&req.body) {
            Ok(update) => {
                if let Some(size) = update.page_size {
                    state.set_page_size(size).await;
                }
                let meta = if let Some(delta) = update.delta {
                    state.step_page(delta, update.wrap).await
                } else if let Some(page) = update.page {
                    state.set_page(page).await
                } else {
                    state.page_meta().await
                };
                let body = json!({
                    "ok": true,
                    "page": meta.page,
                    "pageSize": meta.page_size,
                    "totalPages": meta.total_pages,
                    "agentCount": meta.agent_count,
                })
                .to_string();
                write_http_response(&mut stream, 200, "OK", &body).await
            }
            Err(err) => {
                let body = json!({ "ok": false, "error": format!("Invalid page payload: {}", err) }).to_string();
                write_http_response(&mut stream, 400, "Bad Request", &body).await
            }
        },

        _ => {
            let body = json!({ "ok": false, "error": "Not found" }).to_string();
            write_http_response(&mut stream, 404, "Not Found", &body).await
        }
    }
}

struct ParsedHttpRequest {
    method: String,
    target: String,
    body: Vec<u8>,
}

async fn read_http_request(stream: &mut TcpStream) -> std::io::Result<Option<ParsedHttpRequest>> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];

    let header_end = loop {
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() > HEADER_LIMIT {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "HTTP headers too large"));
        }
    };

    let header_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_str.split("\r\n");
    let request_line = lines.next().unwrap_or_default();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let target = parts.next().unwrap_or("/").to_string();

    let mut content_length: usize = 0;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_length > MAX_BODY_BYTES {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "HTTP body too large"));
    }

    let body_start = header_end + 4;
    let mut body = Vec::with_capacity(content_length);
    if buf.len() > body_start {
        body.extend_from_slice(&buf[body_start..]);
    }

    while body.len() < content_length {
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(content_length);

    Ok(Some(ParsedHttpRequest { method, target, body }))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn split_path_query(target: &str) -> (&str, HashMap<String, String>) {
    let mut query = HashMap::new();
    match target.split_once('?') {
        Some((path, qs)) => {
            for pair in qs.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    query.insert(k.to_string(), v.to_string());
                }
            }
            (path, query)
        }
        None => (target, query),
    }
}

async fn write_http_response(stream: &mut TcpStream, status: u16, reason: &str, body: &str) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        reason,
        body.len(),
        body
    );
    stream.write_all(resp.as_bytes()).await?;
    stream.flush().await
}
