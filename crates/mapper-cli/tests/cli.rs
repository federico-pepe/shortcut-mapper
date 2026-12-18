use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tmp(name: &str, content: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&p, content).unwrap();
    p
}

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mapper-cli"))
        .args(args)
        .env("SHORTCUT_MAPPER_HOME", env!("CARGO_TARGET_TMPDIR"))
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

#[test]
fn validate_accepts_bundled_preset() {
    let p = root().join("data/presets/reaper/macos.json");
    let out = cli(&["validate", p.to_str().unwrap()]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("preset"));
}

#[test]
fn validate_accepts_example_usermap() {
    let p = root().join("examples/usermap.json");
    let out = cli(&["validate", p.to_str().unwrap()]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("user map"));
}

#[test]
fn validate_rejects_bad_preset_with_path() {
    let p = tmp(
        "bad_preset.json",
        r#"{"daw":"x","version":"1","platform":"macos","actions":{"edit.undo":{"keys":"cmd+z","bogus":1}}}"#,
    );
    let out = cli(&["validate", p.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("/actions/edit.undo"), "{}", text(&out.stderr));
}

#[test]
fn list_actions_prints_every_vocabulary_id() {
    let out = cli(&["list-actions"]);
    assert!(out.status.success());
    let s = text(&out.stdout);
    let vocab = mapper_core::actions::ActionVocab::bundled();
    assert_eq!(s.lines().count(), vocab.all().count());
    assert!(s.lines().count() >= 30);
    assert!(s.lines().any(|l| l == "transport.play_stop"));
    assert!(s.lines().any(|l| l == "view.toggle_mixer"));
}

#[test]
fn run_with_missing_usermap_prints_actionable_error() {
    let out = cli(&["run", "--usermap", "/nonexistent/usermap.json"]);
    assert_eq!(out.status.code(), Some(1));
    let e = text(&out.stderr);
    assert!(e.contains("/nonexistent/usermap.json") && e.contains("user map"), "{e}");
}

#[test]
fn run_with_unknown_base_names_available_bases() {
    let p = tmp("unknown_base.json", r#"{"name":"m","base":"nope"}"#);
    let out = cli(&["run", "--usermap", p.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let e = text(&out.stderr);
    assert!(e.contains("nope") && e.contains("ableton-live") && e.contains("reaper"), "{e}");
}

#[cfg(target_os = "macos")]
#[test]
fn layout_command_lists_every_printable_key() {
    let out = cli(&["layout"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let s = text(&out.stdout);
    let line = s.lines().find(|l| l.split_whitespace().next() == Some("a")).expect("a is listed");
    assert!(line.contains("0x"), "{line}");
    assert!(s.lines().any(|l| l.split_whitespace().next() == Some("plus")), "plus is listed");
    assert!(!s.lines().any(|l| l.split_whitespace().next() == Some("space")), "non-printing keys are not layout-dependent");
}

#[test]
fn export_reaper_writes_key_lines_for_the_user_map() {
    let usermap = root().join("examples/usermap.json");
    let out_path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("export_test.ReaperKeyMap");
    let _ = std::fs::remove_file(&out_path);
    let out = cli(&["export", "reaper", "--usermap", usermap.to_str().unwrap(), "--out", out_path.to_str().unwrap()]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let file = std::fs::read_to_string(&out_path).unwrap();
    assert!(file.lines().any(|l| l == "KEY 37 69 40012 0"), "{file}"); // ctrl+shift+e -> split
    assert!(file.lines().all(|l| l.starts_with("KEY ")));
    assert!(text(&out.stdout).contains("export_test.ReaperKeyMap"));
}

#[test]
fn export_with_missing_usermap_prints_actionable_error() {
    let out = cli(&["export", "reaper", "--usermap", "/nonexistent/usermap.json", "--out", "/tmp/x"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("/nonexistent/usermap.json"));
}

#[test]
fn export_summarises_skipped_actions_and_lists_them_with_verbose() {
    let usermap = root().join("examples/usermap.json");
    let out_path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("export_verbose.ReaperKeyMap");
    let quiet = cli(&["export", "reaper", "--usermap", usermap.to_str().unwrap(), "--out", out_path.to_str().unwrap()]);
    assert!(quiet.status.success());
    let err = text(&quiet.stderr);
    assert_eq!(err.lines().count(), 1, "one summary line, got: {err}");
    assert!(err.contains("skipped") && err.contains("--verbose"), "{err}");
    let loud = cli(&["export", "reaper", "--usermap", usermap.to_str().unwrap(), "--out", out_path.to_str().unwrap(), "--verbose"]);
    let err = text(&loud.stderr);
    assert!(err.lines().count() > 10, "{err}");
    assert!(err.lines().any(|l| l.starts_with("skipped audio.toggle_engine: ")), "{err}");
}
