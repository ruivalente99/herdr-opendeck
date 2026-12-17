use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use crate::state::{
    AgentSnapshot, AppState, HerdrSnapshot, HeroSnapshot, KnownAgentInfo, PackInfo, SpaceSnapshot,
    ThemePalette,
};
use log::{debug, info};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::process::Command;

static HERDR_ICON_DATA_URI: OnceLock<Option<String>> = OnceLock::new();

/// Loads Herdr's official icon (`~/.config/herdr-app/frame/welcome/herdr.png`) once as a PNG data URI
/// for the "Open Herdr" key shown when Herdr is closed.
pub fn herdr_icon_data_uri() -> Option<&'static str> {
    HERDR_ICON_DATA_URI
        .get_or_init(|| {
            let home = resolve_herdr_home()?;
            let bytes = std::fs::read(home.join("frame/welcome/herdr.png")).ok()?;
            if bytes.is_empty() {
                return None;
            }
            Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
        })
        .as_deref()
}

/// Resolves the `herdr-app` binary path even when OpenDeck is launched from macOS Finder/Dock
/// without `~/.local/bin` or Homebrew in `PATH`.
pub fn resolve_herdr_app_bin() -> PathBuf {
    if let Ok(explicit) = std::env::var("HERDR_APP_BIN") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(PathBuf::from(&home).join(".local/bin/herdr-app"));
        candidates.push(PathBuf::from(&home).join(".cargo/bin/herdr-app"));
    }
    candidates.push(PathBuf::from("/opt/homebrew/bin/herdr-app"));
    candidates.push(PathBuf::from("/usr/local/bin/herdr-app"));
    candidates.push(PathBuf::from("/Applications/Herdr.app/Contents/MacOS/herdr-app"));

    for path in candidates {
        if path.is_file() {
            return path;
        }
    }
    PathBuf::from("herdr-app")
}

/// Resolves the `hc` (herdr-core) binary path even under macOS minimal Finder/Dock PATH.
pub fn resolve_hc_bin() -> PathBuf {
    if let Ok(explicit) = std::env::var("HC_BIN") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(PathBuf::from(&home).join(".local/bin/hc"));
        candidates.push(PathBuf::from(&home).join(".cargo/bin/hc"));
    }
    candidates.push(PathBuf::from("/opt/homebrew/bin/hc"));
    candidates.push(PathBuf::from("/usr/local/bin/hc"));

    for path in candidates {
        if path.is_file() {
            return path;
        }
    }
    PathBuf::from("hc")
}

pub fn resolve_herdr_home() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("HERDR_APP_HOME") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config/herdr-app"))
}

#[derive(Debug, Deserialize)]
struct CliStatus {
    #[serde(default)]
    layout: String,
    #[serde(default)]
    agent: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CliLs {
    #[serde(default)]
    spaces: Vec<CliSpace>,
}

#[derive(Debug, Deserialize)]
struct CliSpace {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    tabs: Vec<CliTab>,
}

#[derive(Debug, Deserialize)]
struct CliTab {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    terminals: Vec<CliTerminal>,
}

#[derive(Debug, Deserialize)]
struct CliTerminal {
    #[serde(default)]
    terminal: String,
    #[serde(default)]
    pane: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    app: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Default)]
struct SyncCache {
    pack_configs: HashMap<String, Option<Value>>,
    sprites: HashMap<PathBuf, Option<String>>,
    last_digest: String,
}

/// Spawns a lightweight background loop that keeps OpenDeck synced with Herdr automatically
/// even when the `opendeck-bridge` overlay window is closed.
pub fn spawn_background_herdr_sync(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut cache = SyncCache::default();
        let mut logged_active = false;

        loop {
            // If the in-Herdr JS mod pushed state recently, let it remain the primary real-time source.
            if !state.is_bridge_mod_fresh().await {
                match poll_herdr_once(&mut cache).await {
                    Some(snapshot) => {
                        if !logged_active {
                            info!(
                                "Native Herdr auto-sync active (layout: {}, agents: {})",
                                snapshot.layout,
                                snapshot.agents.len()
                            );
                            logged_active = true;
                        }
                        let digest = snapshot_fingerprint(&snapshot);
                        let changed = digest != cache.last_digest;
                        cache.last_digest = digest;
                        state.update_snapshot_from_poller(snapshot, changed).await;
                    }
                    None => {
                        if logged_active {
                            debug!("Native Herdr auto-sync: Herdr window not reachable");
                            logged_active = false;
                        }
                    }
                }
            }

            tokio::time::sleep(Duration::from_millis(800)).await;
        }
    });
}

fn snapshot_fingerprint(s: &HerdrSnapshot) -> String {
    let mut parts = Vec::with_capacity(s.agents.len() + 3);
    parts.push(s.layout.clone());
    parts.push(s.pack.id.clone());
    parts.push(s.focused_address.clone().unwrap_or_default());
    for a in &s.agents {
        parts.push(format!(
            "{}:{}:{}:{}:{}:{}:{}:{}",
            a.address,
            a.status,
            a.focused,
            a.pinned,
            a.title,
            a.hero.id,
            a.hero.svg.is_some(),
            a.program_icon_svg.is_some()
        ));
    }
    parts.join("|")
}

async fn run_herdr_json(bin: &Path, args: &[&str]) -> Option<String> {
    let out = tokio::time::timeout(
        Duration::from_secs(3),
        Command::new(bin).args(args).output(),
    )
    .await
    .ok()?
    .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

#[derive(Debug, Default, Clone)]
struct HcTermDetail {
    title: Option<String>,
    status_msg: Option<String>,
    pinned: bool,
    status_ms: u64,
}

async fn fetch_hc_details(addresses: &[String]) -> HashMap<String, HcTermDetail> {
    let mut map = HashMap::new();
    if addresses.is_empty() {
        return map;
    }
    let hc_bin = resolve_hc_bin();
    let mut join_set = tokio::task::JoinSet::new();
    for addr in addresses.iter().take(24) {
        let bin = hc_bin.clone();
        let addr_owned = addr.clone();
        join_set.spawn(async move {
            let raw = run_herdr_json(&bin, &["get", &addr_owned, "--json"]).await?;
            let val: Value = serde_json::from_str(&raw).ok()?;
            let title = val
                .get("title")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let status_msg = val
                .get("status")
                .and_then(|s| s.get("msg"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let pinned = val
                .get("labels")
                .and_then(|l| l.get("herdr.pinned"))
                .and_then(Value::as_str)
                .map(|v| !v.is_empty() && v != "0" && v != "false")
                .unwrap_or(false);
            let status_ms = val
                .get("status_ms")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            Some((
                addr_owned,
                HcTermDetail {
                    title,
                    status_msg,
                    pinned,
                    status_ms,
                },
            ))
        });
    }
    while let Some(res) = join_set.join_next().await {
        if let Ok(Some((addr, detail))) = res {
            map.insert(addr, detail);
        }
    }
    map
}

fn clean_terminal_title(raw: &str) -> String {
    let trimmed = raw
        .trim_start_matches(|c: char| !c.is_alphanumeric() && c != '(' && c != '[' && c != '"' && c != '\'' && c != '~' && c != '/')
        .trim();
    let no_badge = trimmed
        .strip_prefix("[ ! ] ")
        .or_else(|| trimmed.strip_prefix("[ . ] "))
        .unwrap_or(trimmed)
        .trim();
    no_badge.to_string()
}

fn is_path_or_host(raw: &str) -> bool {
    let s = raw.trim();
    s.starts_with('/') || s.starts_with("~/") || s.contains('@')
}

async fn poll_herdr_once(cache: &mut SyncCache) -> Option<HerdrSnapshot> {
    let bin = resolve_herdr_app_bin();
    let home = resolve_herdr_home()?;

    let (status_raw, ls_raw) = tokio::join!(
        run_herdr_json(&bin, &["status"]),
        run_herdr_json(&bin, &["ls"]),
    );

    let status: CliStatus = serde_json::from_str(&status_raw?).ok()?;
    let ls: CliLs = serde_json::from_str(&ls_raw?).ok()?;

    // Collect live agent terminal addresses to query real tab titles, task messages, and pins from `hc`.
    let agent_addrs: Vec<String> = ls
        .spaces
        .iter()
        .flat_map(|s| s.tabs.iter())
        .flat_map(|t| t.terminals.iter())
        .filter(|term| term.status.is_some())
        .map(|term| term.terminal.clone())
        .collect();
    let hc_details = fetch_hc_details(&agent_addrs).await;

    let shared_json: Value = read_json_file(&home.join("shared.json")).unwrap_or(Value::Null);
    let settings_json: Value = read_json_file(&home.join("settings.json")).unwrap_or(Value::Null);

    let layout_name = if !status.layout.is_empty() {
        status.layout
    } else {
        shared_json
            .get("layout")
            .and_then(Value::as_str)
            .unwrap_or("main")
            .to_string()
    };

    let layout_json = read_json_file(&home.join("layouts").join(format!("{}.json", layout_name)));
    let agents_mod = layout_json
        .as_ref()
        .and_then(detect_agents_mod_from_layout)
        .unwrap_or_else(|| "agents".to_string());

    let dark = settings_json
        .get("appearance")
        .and_then(Value::as_str)
        .map(|v| v != "light")
        .unwrap_or(true);

    let pack_config = load_pack_config(cache, &home, &agents_mod);
    let theme = load_theme_palette(&home, layout_json.as_ref(), pack_config.as_ref(), dark);
    let known_agents = parse_known_agents(cache, &home, &shared_json);

    let sort_mode = shared_json
        .get("agents.sort")
        .and_then(Value::as_str)
        .unwrap_or("priority");

    let mut agents: Vec<AgentSnapshot> = Vec::new();
    let mut spaces: Vec<SpaceSnapshot> = Vec::new();

    for (space_idx, space) in ls.spaces.iter().enumerate() {
        let mut space_status: Option<String> = None;

        for (tab_idx, tab) in space.tabs.iter().enumerate() {
            for term in &tab.terminals {
                let Some(raw_status) = term.status.as_deref() else {
                    continue;
                };
                let norm_status = normalize_status(raw_status);
                space_status = merge_urgent_status(space_status.as_deref(), norm_status);

                let hero = resolve_hero(
                    cache,
                    &home,
                    &term.terminal,
                    pack_config.as_ref(),
                    &shared_json,
                );
                let mood = mood_for_status(norm_status, pack_config.as_ref());
                let program = format_program_name(term.app.as_deref());
                let hc_detail = hc_details.get(&term.terminal);
                let explicit_tab_name = {
                    let t = tab.name.trim();
                    if !t.is_empty() && !t.chars().all(|c| c.is_ascii_digit()) {
                        Some(t.to_string())
                    } else {
                        None
                    }
                };
                let live_osc_title = hc_detail
                    .and_then(|d| d.title.as_deref())
                    .map(clean_terminal_title)
                    .filter(|t| !t.is_empty() && !is_path_or_host(t) && t != &term.terminal);

                let title = term
                    .name
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_string)
                    .or(explicit_tab_name)
                    .or_else(|| hc_detail.and_then(|d| d.status_msg.clone()))
                    .or(live_osc_title)
                    .unwrap_or_else(|| program.clone());

                let focused = status
                    .agent
                    .as_deref()
                    .map(|a| a == term.terminal)
                    .unwrap_or(false);
                let pinned = hc_detail.map(|d| d.pinned).unwrap_or(false);
                let seq = hc_detail
                    .map(|d| d.status_ms)
                    .filter(|&ms| ms > 0)
                    .unwrap_or_else(|| (agents.len() + 1) as u64);
                let (program_icon_svg, program_tint) = resolve_provider_icon(
                    cache,
                    &home,
                    term.app.as_deref(),
                    &known_agents,
                );

                agents.push(AgentSnapshot {
                    address: term.terminal.clone(),
                    pane: term.pane.clone(),
                    space: Some(space.id.clone()),
                    space_name: space.name.clone(),
                    tab: Some(tab.id.clone()),
                    tab_index: (tab_idx + 1) as u32,
                    tab_name: tab.name.clone(),
                    title,
                    status: norm_status.to_string(),
                    mood,
                    program,
                    program_icon_svg,
                    program_tint,
                    model: None,
                    ctx: None,
                    focused,
                    pinned,
                    seq,
                    hero,
                });
            }
        }

        spaces.push(SpaceSnapshot {
            id: space.id.clone(),
            index: (space_idx + 1) as u32,
            name: space.name.clone(),
            active: space.active,
            status: space_status,
        });
    }

    if sort_mode != "grouped" {
        agents.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| status_rank(&b.status).cmp(&status_rank(&a.status)))
                .then_with(|| b.seq.cmp(&a.seq))
        });
    }

    let pack_name = format_pack_title(&agents_mod, &layout_name);

    Some(HerdrSnapshot {
        version: 1,
        timestamp: unix_millis(),
        layout: layout_name,
        pack: PackInfo {
            id: agents_mod,
            name: pack_name,
            dark,
        },
        theme,
        focused_address: status.agent,
        agents,
        spaces,
        known_agents,
    })
}

fn canonical_provider_key(raw: &str) -> &str {
    match raw {
        "claude-code" => "claude",
        "agy" => "antigravity",
        "openai-codex" => "codex",
        "gemini-cli" => "gemini",
        other => other,
    }
}

fn resolve_provider_icon(
    cache: &mut SyncCache,
    home: &Path,
    app: Option<&str>,
    known_agents: &[KnownAgentInfo],
) -> (Option<String>, bool) {
    let Some(raw) = app.map(str::trim).filter(|s| !s.is_empty()) else {
        return (None, false);
    };
    let lower = raw.to_lowercase();
    let key = canonical_provider_key(&lower);
    if let Some(found) = known_agents.iter().find(|k| k.key == key || k.key == lower) {
        if found.icon_svg.is_some() {
            return (found.icon_svg.clone(), found.tint);
        }
    }
    let svg = load_sprite_cached(cache, &home.join("icons").join(format!("{}.svg", key)));
    let tint = svg
        .as_deref()
        .map(|s| s.contains("currentColor"))
        .unwrap_or(false);
    (svg, tint)
}

fn parse_known_agents(cache: &mut SyncCache, home: &Path, shared_json: &Value) -> Vec<KnownAgentInfo> {
    let Some(map) = shared_json.get("new-menu.agents").and_then(Value::as_object) else {
        return Vec::new();
    };
    let list = map
        .get("")
        .or_else(|| map.values().next())
        .and_then(Value::as_array);
    let Some(arr) = list else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            let key = item.get("key")?.as_str()?.to_string();
            let name = item.get("name").and_then(Value::as_str).unwrap_or(&key).to_string();
            let run: Vec<String> = item
                .get("run")
                .and_then(Value::as_array)?
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            let installed = item.get("installed").and_then(Value::as_bool).unwrap_or(false);
            let tint = item.get("tint").and_then(Value::as_bool).unwrap_or(false);
            let icon_rel = item.get("icon").and_then(Value::as_str);
            let icon_svg = icon_rel
                .and_then(|rel| load_sprite_cached(cache, &home.join(rel)))
                .or_else(|| load_sprite_cached(cache, &home.join("icons").join(format!("{}.svg", key))));
            if run.is_empty() {
                return None;
            }
            Some(KnownAgentInfo {
                key,
                name,
                run,
                installed,
                icon_svg,
                tint,
            })
        })
        .collect()
}

fn read_json_file(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn detect_agents_mod_from_layout(node: &Value) -> Option<String> {
    if node.get("id").and_then(Value::as_str) == Some("agents") {
        if let Some(m) = node
            .get("content")
            .and_then(|c| c.get("mod"))
            .and_then(Value::as_str)
        {
            return Some(m.to_string());
        }
    }
    if let Some(children) = node.get("children").and_then(Value::as_array) {
        for child in children {
            if let Some(found) = detect_agents_mod_from_layout(child) {
                return Some(found);
            }
        }
    }
    None
}

/// Parses `export const AGENTS_CONFIG = { ... };` from a Herdr theme pack's `config.js`.
pub fn parse_agents_config_js(source: &str) -> Option<Value> {
    let idx = source.find("AGENTS_CONFIG")?;
    let brace_start = source[idx..].find('{')? + idx;
    let bytes = source.as_bytes();
    let mut depth: i32 = 0;
    let mut in_string = false;
    let mut escaped = false;
    let mut brace_end = None;

    for (i, &b) in bytes.iter().enumerate().skip(brace_start) {
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    brace_end = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }

    let end = brace_end?;
    serde_json::from_str(&source[brace_start..=end]).ok()
}

fn load_pack_config(cache: &mut SyncCache, home: &Path, agents_mod: &str) -> Option<Value> {
    if agents_mod == "agents" || agents_mod.is_empty() {
        return None;
    }
    if let Some(cached) = cache.pack_configs.get(agents_mod) {
        return cached.clone();
    }
    let path = home.join("mods").join(agents_mod).join("config.js");
    let parsed = std::fs::read_to_string(path)
        .ok()
        .and_then(|src| parse_agents_config_js(&src));
    cache.pack_configs.insert(agents_mod.to_string(), parsed.clone());
    parsed
}

fn load_sprite_cached(cache: &mut SyncCache, path: &Path) -> Option<String> {
    if let Some(cached) = cache.sprites.get(path) {
        return cached.clone();
    }
    let svg = std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| s.contains("<svg"));
    cache.sprites.insert(path.to_path_buf(), svg.clone());
    svg
}

fn resolve_hero(
    cache: &mut SyncCache,
    home: &Path,
    address: &str,
    pack_config: Option<&Value>,
    shared_json: &Value,
) -> HeroSnapshot {
    if let Some(cfg) = pack_config {
        let cast_key = cfg.get("castKey").and_then(Value::as_str);
        let legacy_key = cfg.get("legacyCastKey").and_then(Value::as_str);
        let cast_map = cast_key
            .and_then(|k| shared_json.get(k))
            .or_else(|| legacy_key.and_then(|k| shared_json.get(k)))
            .and_then(Value::as_object);

        let hero_id = cast_map
            .and_then(|m| m.get(address))
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                let pool = cfg.get("cast").and_then(Value::as_array)?;
                if pool.is_empty() {
                    return None;
                }
                let idx = deterministic_index(address, pool.len());
                pool[idx].as_str().map(str::to_string)
            });

        if let Some(id) = hero_id {
            let name = cfg
                .get("heroes")
                .and_then(|h| h.get(&id))
                .and_then(|h| h.get("name"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| title_case_slug(&id));
            let sprite_rel = cfg
                .get("spriteDir")
                .and_then(Value::as_str)
                .map(|dir| format!("{}/{}.svg", dir, id));
            let svg = sprite_rel
                .as_deref()
                .and_then(|rel| load_sprite_cached(cache, &home.join(rel)));
            return HeroSnapshot {
                id,
                name,
                sprite_path: sprite_rel,
                svg,
            };
        }
    }

    // No themed character pack active -> leave svg as None so the renderer displays the
    // agent provider's official icon prominently instead of a generic placeholder.
    HeroSnapshot {
        id: String::new(),
        name: String::new(),
        sprite_path: None,
        svg: None,
    }
}

fn load_theme_palette(
    home: &Path,
    layout_json: Option<&Value>,
    pack_config: Option<&Value>,
    dark: bool,
) -> ThemePalette {
    let mut palette = ThemePalette::default();
    let key = if dark { "dark" } else { "light" };
    let theme_name = layout_json
        .and_then(|l| l.get("theme"))
        .and_then(|t| t.get(key))
        .and_then(Value::as_str)
        .or_else(|| {
            pack_config
                .and_then(|c| c.get("themes"))
                .and_then(|t| t.get(key))
                .and_then(Value::as_str)
        });

    let Some(name) = theme_name else {
        return palette;
    };
    let Some(theme_json) = read_json_file(&home.join("themes").join(format!("{}.json", name))) else {
        return palette;
    };

    if let Some(bg) = theme_json.get("background").and_then(Value::as_str) {
        palette.background = bg.to_string();
    }
    if let Some(fg) = theme_json.get("foreground").and_then(Value::as_str) {
        palette.foreground = fg.to_string();
    }
    if let Some(colors) = theme_json.get("colors").and_then(Value::as_object) {
        let pick = |k: &str, dest: &mut String| {
            if let Some(v) = colors.get(k).and_then(Value::as_str) {
                *dest = v.to_string();
            }
        };
        pick("surface", &mut palette.surface);
        pick("chrome", &mut palette.chrome);
        pick("border", &mut palette.border);
        pick("muted", &mut palette.muted);
        pick("dim", &mut palette.dim);
        pick("accent", &mut palette.accent);
        pick("working", &mut palette.working);
        pick("blocked", &mut palette.blocked);
        pick("done", &mut palette.done);
        pick("idle", &mut palette.idle);
    }

    palette
}

fn deterministic_index(key: &str, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let mut h: u32 = 2166136261;
    for b in key.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    (h as usize) % len
}

fn normalize_status(raw: &str) -> &'static str {
    match raw {
        "blocked" | "error" => "blocked",
        "done" => "done",
        "working" => "working",
        _ => "idle",
    }
}

fn status_rank(status: &str) -> u8 {
    match status {
        "blocked" => 4,
        "done" => 3,
        "working" => 2,
        "idle" => 1,
        _ => 0,
    }
}

fn merge_urgent_status(current: Option<&str>, next: &str) -> Option<String> {
    match current {
        Some(c) if status_rank(c) >= status_rank(next) => Some(c.to_string()),
        _ => Some(next.to_string()),
    }
}

fn mood_for_status(status: &str, pack_config: Option<&Value>) -> String {
    if let Some(m) = pack_config
        .and_then(|c| c.get("mood"))
        .and_then(|m| m.get(status))
        .and_then(Value::as_str)
    {
        return m.to_string();
    }
    match status {
        "blocked" => "Needs you",
        "done" => "Done",
        "working" => "Working",
        _ => "Idle",
    }
    .to_string()
}

fn format_program_name(app: Option<&str>) -> String {
    match app.unwrap_or("agent") {
        "claude-code" | "claude" => "Claude Code".to_string(),
        "antigravity" => "Antigravity".to_string(),
        "codex" => "Codex".to_string(),
        "pi" => "Pi".to_string(),
        other => title_case_slug(other),
    }
}

fn title_case_slug(raw: &str) -> String {
    raw.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_pack_title(agents_mod: &str, layout_name: &str) -> String {
    let base = if !layout_name.is_empty() && layout_name != "main" {
        layout_name
    } else {
        agents_mod.trim_end_matches("-agents")
    };
    let titled = title_case_slug(base);
    if titled.is_empty() { "Herdr".to_string() } else { titled }
}

fn unix_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
