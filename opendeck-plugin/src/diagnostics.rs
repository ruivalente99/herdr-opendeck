use log::LevelFilter;
use simplelog::{ColorChoice, CombinedLogger, ConfigBuilder, TermLogger, TerminalMode, WriteLogger};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn log_dir() -> PathBuf {
    crate::herdr_sync::resolve_herdr_home()
        .map(|h| h.join("data/opendeck"))
        .unwrap_or_else(|| std::env::temp_dir().join("herdr-opendeck"))
}

pub fn plugin_log_path() -> PathBuf {
    log_dir().join("plugin.log")
}

pub fn crash_log_path() -> PathBuf {
    log_dir().join("crash.log")
}

fn resolve_log_level() -> LevelFilter {
    match std::env::var("HERDR_DECK_LOG")
        .unwrap_or_default()
        .trim()
        .to_lowercase()
        .as_str()
    {
        "trace" => LevelFilter::Trace,
        "debug" => LevelFilter::Debug,
        "warn" | "warning" => LevelFilter::Warn,
        "error" => LevelFilter::Error,
        "off" => LevelFilter::Off,
        _ => LevelFilter::Info,
    }
}

/// Initializes combined stderr + rotating-size file logger and installs a panic hook
/// that writes full backtraces to `~/.config/herdr-app/data/opendeck/crash.log`.
pub fn init_logging_and_crash_handler() {
    let dir = log_dir();
    let _ = fs::create_dir_all(&dir);

    let log_path = plugin_log_path();
    // Truncate plugin.log if it grew past 2 MiB so it never bloats disk.
    if let Ok(meta) = fs::metadata(&log_path) {
        if meta.len() > 2 * 1024 * 1024 {
            let _ = fs::write(&log_path, b"");
        }
    }

    let level = resolve_log_level();
    let cfg = ConfigBuilder::new()
        .set_time_format_rfc3339()
        .build();

    let mut loggers: Vec<Box<dyn simplelog::SharedLogger>> = vec![TermLogger::new(
        level,
        cfg.clone(),
        TerminalMode::Stderr,
        ColorChoice::Never,
    )];

    if let Ok(file) = OpenOptions::new().create(true).append(true).open(&log_path) {
        loggers.push(WriteLogger::new(level, cfg, file));
    }

    let _ = CombinedLogger::init(loggers);

    // Install panic hook capturing thread name, location, payload, and full backtrace.
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".to_string());
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "non-string panic payload".to_string()
        };
        let bt = std::backtrace::Backtrace::force_capture();
        let report = format!(
            "=== CRASH @ unix:{} | v{} | thread: {} ===\nLocation: {}\nMessage: {}\nBacktrace:\n{}\n\n",
            ts,
            env!("CARGO_PKG_VERSION"),
            thread,
            location,
            payload,
            bt
        );

        log::error!("PANIC in thread '{}' at {}: {}", thread, location, payload);
        let path = crash_log_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = file.write_all(report.as_bytes());
            let _ = file.flush();
        }

        prev_hook(info);
    }));
}

pub fn read_tail_lines(path: &PathBuf, max_lines: usize) -> Vec<String> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].iter().map(|s| (*s).to_string()).collect()
}
