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
        let line = format!("{}  {msg}", stamp(chrono::Local::now()));
        let mut inner = self.inner.lock().expect("activity lock");
        inner.entries.push_back(line.clone());
        while inner.entries.len() > inner.capacity {
            inner.entries.pop_front();
        }
        if let Some(path) = inner.path.clone() {
            // A log that cannot be written must never break the app.
            let _ = append_line(&path, &format!("{line}\n"), inner.max_file_bytes);
        }
    }

    /// Forget every entry and empty the log file.
    pub fn clear(&self) {
        let mut inner = self.inner.lock().expect("activity lock");
        inner.entries.clear();
        if let Some(path) = inner.path.clone() {
            let _ = std::fs::write(path, "");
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

/// `YYYY-MM-DD HH:MM:SS` in the time zone of `dt`, the way console logs write it.
fn stamp<Tz: chrono::TimeZone>(dt: chrono::DateTime<Tz>) -> String
where
    Tz::Offset: std::fmt::Display,
{
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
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
        let messages: Vec<String> = log.recent().iter().map(|l| l.split("  ").nth(1).unwrap().to_string()).collect();
        assert_eq!(messages, vec!["m3", "m4", "m5"]);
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
        assert!(log.recent()[0].ends_with("  a notice"));
    }

    fn looks_stamped(line: &str, message: &str) -> bool {
        let b = line.as_bytes();
        let digit = |i: usize| b.get(i).is_some_and(|c| c.is_ascii_digit());
        let at = |i: usize, c: u8| b.get(i) == Some(&c);
        [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18].iter().all(|&i| digit(i))
            && at(4, b'-') && at(7, b'-') && at(10, b' ') && at(13, b':') && at(16, b':')
            && &line[19..] == format!("  {message}")
    }

    #[test]
    fn stamp_formats_like_a_console_log() {
        use chrono::TimeZone;
        let tz = chrono::FixedOffset::east_opt(3600).unwrap();
        let t = tz.with_ymd_and_hms(2026, 12, 19, 14, 3, 22).unwrap();
        assert_eq!(stamp(t), "2026-12-19 14:03:22");
    }

    #[test]
    fn entries_and_file_lines_carry_a_timestamp() {
        let path = temp_file("stamp");
        let log = ActivityLog::new(Some(path.clone()), 5);
        log.push("hello");
        assert!(looks_stamped(&log.recent()[0], "hello"), "{:?}", log.recent());
        let file = std::fs::read_to_string(&path).unwrap();
        assert_eq!(file, format!("{}\n", log.recent()[0]));
        std::fs::remove_dir_all(path.parent().unwrap()).ok();
    }

    #[test]
    fn clear_empties_the_list_and_the_file() {
        let path = temp_file("clear");
        let log = ActivityLog::new(Some(path.clone()), 5);
        std::fs::write(&path, "[12:00:00] an old style line\n").unwrap();
        log.push("one");
        log.clear();
        assert!(log.recent().is_empty());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        log.push("after");
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 1, "logging continues after a clear");
        std::fs::remove_dir_all(path.parent().unwrap()).ok();
    }

    #[test]
    fn an_unwritable_path_never_panics() {
        let log = ActivityLog::new(Some(PathBuf::from("/nonexistent-dir-xyz/activity.log")), 3);
        log.push("still works");
        assert!(log.recent()[0].ends_with("  still works"));
    }
}
