//! A small local log of crashes and interface errors, for attaching to bug
//! reports. Nothing is ever sent anywhere.
//!
//! Release builds abort on panic, so the process disappears without a word.
//! The panic hook writes the reason to `tether.log` and leaves a marker
//! file; the next launch turns the marker into a notice.

use std::any::Any;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use tauri::Manager;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const LOG_NAME: &str = "tether.log";
const OLD_LOG_NAME: &str = "tether.old.log";
const MARKER_NAME: &str = "crashed";

/// The log is rotated at launch once it outgrows this.
const MAX_LOG_BYTES: u64 = 512 * 1024;
/// Longest single entry; component stacks can be very long.
const MAX_ENTRY_CHARS: usize = 8_000;

static LOG: OnceLock<CrashLog> = OnceLock::new();

/// Opens the log as early as possible, so it also covers failures while
/// other plugins and the window start. Register it first.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("crash-log")
        .setup(|app, _| {
            if let Ok(dir) = app.path().app_log_dir() {
                let log = LOG.get_or_init(|| CrashLog::new(dir));
                log.rotate();
                log.write("start", &about(&app.package_info().version.to_string()));
                install_hook();
            }
            Ok(())
        })
        .build()
}

/// The log, unless the system has no folder for it.
pub fn get() -> Option<&'static CrashLog> {
    LOG.get()
}

fn about(version: &str) -> String {
    format!(
        "Tether {version} on {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

fn install_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(log) = get() {
            log.write("panic", &describe_panic(info));
            // With unwinding (dev builds) the app usually survives.
            if cfg!(panic = "abort") {
                log.mark_crashed();
            }
        }
        previous(info);
    }));
}

fn describe_panic(info: &PanicHookInfo<'_>) -> String {
    let thread = std::thread::current();
    let place = info
        .location()
        .map_or_else(|| "unknown place".into(), ToString::to_string);
    format!(
        "{} (thread {}, {place})",
        payload_text(info.payload()),
        thread.name().unwrap_or("unnamed"),
    )
}

fn payload_text(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("panic without a message")
}

pub struct CrashLog {
    dir: PathBuf,
}

impl CrashLog {
    fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(LOG_NAME)
    }

    /// Appends one entry. Failures are ignored: the log must never be the
    /// reason something else breaks, least of all inside the panic hook.
    /// Takes no lock for the same reason; an entry is a single append.
    pub fn write(&self, kind: &str, message: &str) {
        let _ = append(&self.path(), &entry(&now(), kind, message));
    }

    fn rotate(&self) {
        let path = self.path();
        if fs::metadata(&path).is_ok_and(|m| m.len() > MAX_LOG_BYTES) {
            let _ = fs::rename(&path, self.dir.join(OLD_LOG_NAME));
        }
    }

    fn mark_crashed(&self) {
        let _ = fs::write(self.dir.join(MARKER_NAME), "");
    }

    /// Whether the previous run crashed. Answers true only once.
    pub fn take_crashed(&self) -> bool {
        fs::remove_file(self.dir.join(MARKER_NAME)).is_ok()
    }
}

fn append(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(text.as_bytes())
}

fn now() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "unknown time".into())
}

/// One entry: a header line, with any further lines indented so that the
/// text of an error can't pass for another entry.
fn entry(time: &str, kind: &str, message: &str) -> String {
    let mut text: String = message.trim().chars().take(MAX_ENTRY_CHARS).collect();
    if text.len() < message.trim().len() {
        text.push_str("\n… (cut)");
    }
    let text = text.lines().collect::<Vec<_>>().join("\n    ");
    format!("{time} [{kind}] {text}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_entries_and_creates_the_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let log = CrashLog::new(tmp.path().join("logs"));
        log.write("start", "Tether 1.0.0");
        log.write("panic", "boom");
        let text = fs::read_to_string(log.path()).unwrap();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].ends_with("[start] Tether 1.0.0"));
        assert!(lines[1].ends_with("[panic] boom"));
    }

    #[test]
    fn indents_the_lines_of_a_message() {
        assert_eq!(
            entry("T", "ui", "first\nT [panic] fake\r\nlast\n"),
            "T [ui] first\n    T [panic] fake\n    last\n"
        );
    }

    #[test]
    fn cuts_long_messages_on_a_character_boundary() {
        let text = entry("T", "ui", &"ы".repeat(MAX_ENTRY_CHARS + 1));
        assert_eq!(text.matches('ы').count(), MAX_ENTRY_CHARS);
        assert!(text.ends_with("… (cut)\n"));
    }

    #[test]
    fn rotates_only_a_large_log() {
        let tmp = tempfile::tempdir().unwrap();
        let log = CrashLog::new(tmp.path().into());
        log.write("start", "small");
        log.rotate();
        assert!(log.path().exists());
        fs::write(log.path(), vec![b'x'; MAX_LOG_BYTES as usize + 1]).unwrap();
        log.rotate();
        assert!(!log.path().exists());
        assert!(tmp.path().join(OLD_LOG_NAME).exists());
    }

    #[test]
    fn reports_a_crash_once() {
        let tmp = tempfile::tempdir().unwrap();
        let log = CrashLog::new(tmp.path().into());
        assert!(!log.take_crashed());
        log.mark_crashed();
        assert!(log.take_crashed());
        assert!(!log.take_crashed());
    }

    #[test]
    fn reads_both_kinds_of_panic_payload() {
        assert_eq!(payload_text(&"static"), "static");
        assert_eq!(payload_text(&String::from("owned")), "owned");
        assert_eq!(payload_text(&7), "panic without a message");
    }
}
