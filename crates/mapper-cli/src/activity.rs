//! Recent notices, shown in the app and kept in a log file for bug reports.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct ActivityLog {
    inner: Arc<Mutex<Inner>>,
}

struct Inner {
    entries: VecDeque<String>,
    capacity: usize,
    path: Option<PathBuf>,
    max_file_bytes: u64,
}

impl ActivityLog {
    pub fn new(path: Option<PathBuf>, capacity: usize) -> ActivityLog {
        ActivityLog {
            inner: Arc::new(Mutex::new(Inner { entries: VecDeque::new(), capacity, path, max_file_bytes: 200_000 })),
        }
    }

    /// A smaller file limit (for tests).
    pub fn with_max_file_bytes(self, bytes: u64) -> ActivityLog {
        self.inner.lock().expect("activity lock").max_file_bytes = bytes;
        self
    }

    pub fn push(&self, msg: &str) {
        let mut inner = self.inner.lock().expect("activity lock");
        inner.entries.push_back(msg.to_string());
        while inner.entries.len() > inner.capacity {
            inner.entries.pop_front();
        }
        if let Some(path) = inner.path.clone() {
            // A log that cannot be written must never break the app.
            let _ = append_line(&path, &format!("[{}] {msg}\n", clock()), inner.max_file_bytes);
        }
    }

    /// Newest last.
    pub fn recent(&self) -> Vec<String> {
        self.inner.lock().expect("activity lock").entries.iter().cloned().collect()
    }

    /// A notice handler for the engine.
    pub fn handler(&self) -> Box<dyn FnMut(&str) + Send> {
        let log = self.clone();
        Box::new(move |m| log.push(m))
    }
}

/// `HH:MM:SS` (UTC) of now, enough to tell lines apart in a bug report.
fn clock() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        % 86_400;
    format!("{:02}:{:02}:{:02}", secs / 3600, secs % 3600 / 60, secs % 60)
}

fn append_line(path: &std::path::Path, line: &str, max_bytes: u64) -> std::io::Result<()> {
    use std::io::Write;
    if std::fs::metadata(path).map(|m| m.len() + line.len() as u64 > max_bytes).unwrap_or(false) {
        // Keep the newest half of the lines.
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let kept = lines[lines.len() / 2..].join("\n");
        std::fs::write(path, if kept.is_empty() { String::new() } else { kept + "\n" })?;
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    f.write_all(line.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dsm-act-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("activity.log")
    }

    #[test]
    fn keeps_only_the_newest_entries() {
        let log = ActivityLog::new(None, 3);
        for i in 1..=5 {
            log.push(&format!("m{i}"));
        }
        assert_eq!(log.recent(), vec!["m3", "m4", "m5"]);
    }

    #[test]
    fn appends_to_the_file_and_truncates_when_large() {
        let path = temp_file("file");
        let log = ActivityLog::new(Some(path.clone()), 10).with_max_file_bytes(400);
        log.push("first message");
        assert!(std::fs::read_to_string(&path).unwrap().contains("first message"));
        for i in 0..40 {
            log.push(&format!("message number {i}"));
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.len() <= 400 + 100, "stays near the limit, got {}", text.len());
        assert!(text.contains("message number 39"), "the newest line is kept");
        assert!(!text.contains("first message"), "the oldest lines go first");
        std::fs::remove_dir_all(path.parent().unwrap()).ok();
    }

    #[test]
    fn handler_writes_into_the_log() {
        let log = ActivityLog::new(None, 5);
        let mut h = log.handler();
        h("a notice");
        assert_eq!(log.recent(), vec!["a notice"]);
    }

    #[test]
    fn an_unwritable_path_never_panics() {
        let log = ActivityLog::new(Some(PathBuf::from("/nonexistent-dir-xyz/activity.log")), 3);
        log.push("still works");
        assert_eq!(log.recent(), vec!["still works"]);
    }
}
