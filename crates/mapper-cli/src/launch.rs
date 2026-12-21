//! "Launch at login" as a LaunchAgent file: one plist in `~/Library/LaunchAgents`. macOS reads the folder
//! at login, so writing or removing the file is all it takes. No OS call is made here.

use crate::edit::save_atomic;
use std::path::{Path, PathBuf};

/// The agent's label and file name. It is the app's bundle id, which must not change (`CLAUDE.md`).
pub const LABEL: &str = "io.github.federico-pepe.daw-shortcut-mapper";

/// `~/Library/LaunchAgents`, if the home folder is known.
pub fn default_agents_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/LaunchAgents"))
}

fn plist_path(dir: &Path) -> PathBuf {
    dir.join(format!("{LABEL}.plist"))
}

/// What to start at login: the `.app` (through `open`) when `exe` is inside one, else the program itself.
pub fn program_arguments(exe: &Path) -> Vec<String> {
    let text = exe.to_string_lossy();
    match text.find(".app/Contents/MacOS/") {
        Some(i) => vec!["/usr/bin/open".into(), "-a".into(), text[..i + 4].to_string()],
        None => vec![text.to_string()],
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn plist(args: &[String]) -> String {
    let items: String = args.iter().map(|a| format!("    <string>{}</string>\n", escape(a))).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key>\n  <string>{LABEL}</string>\n  <key>ProgramArguments</key>\n  <array>\n{items}  </array>\n  <key>RunAtLoad</key>\n  <true/>\n</dict>\n</plist>\n"
    )
}

pub fn is_enabled(dir: &Path) -> bool {
    plist_path(dir).is_file()
}

/// Start the app at login (takes effect at the next login).
pub fn enable(dir: &Path, exe: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    save_atomic(&plist_path(dir), &plist(&program_arguments(exe))).map_err(|e| format!("cannot write the login item: {e}"))
}

pub fn disable(dir: &Path) -> Result<(), String> {
    match std::fs::remove_file(plist_path(dir)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("cannot remove the login item: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dsm-launch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn an_app_bundle_is_started_through_open_and_a_plain_program_by_itself() {
        let exe = Path::new("/Applications/DAW Shortcuts Mapper.app/Contents/MacOS/daw-shortcut-mapper");
        assert_eq!(program_arguments(exe), vec!["/usr/bin/open", "-a", "/Applications/DAW Shortcuts Mapper.app"]);
        assert_eq!(program_arguments(Path::new("/tmp/x/daw-shortcut-mapper")), vec!["/tmp/x/daw-shortcut-mapper"]);
    }

    #[test]
    fn the_plist_has_the_label_the_arguments_and_run_at_load_and_escapes_text() {
        let text = plist(&["/usr/bin/open".into(), "-a".into(), "/Apps/A & B <x>.app".into()]);
        assert!(text.contains(&format!("<string>{LABEL}</string>")));
        assert!(text.contains("<string>/Apps/A &amp; B &lt;x&gt;.app</string>"));
        assert!(text.contains("<key>RunAtLoad</key>\n  <true/>"));
    }

    #[test]
    fn enable_then_disable_writes_and_removes_the_file() {
        let dir = temp("toggle");
        assert!(!is_enabled(&dir));
        enable(&dir, Path::new("/tmp/x/daw-shortcut-mapper")).unwrap();
        assert!(is_enabled(&dir));
        assert!(std::fs::read_to_string(dir.join(format!("{LABEL}.plist"))).unwrap().contains("/tmp/x/daw-shortcut-mapper"));
        disable(&dir).unwrap();
        assert!(!is_enabled(&dir));
        assert!(disable(&dir).is_ok(), "turning it off twice is fine");
        std::fs::remove_dir_all(&dir).ok();
    }
}
