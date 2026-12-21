//! Is there a newer release on GitHub? The only network use of the app: one GET to GitHub's public releases
//! list, made with the `curl` that ships with macOS. It sends no personal data and no identifier except
//! the program name.

use serde_json::Value;
use std::cmp::Ordering;

pub const RELEASES_API: &str = "https://api.github.com/repos/federico-pepe/shortcut-mapper/releases?per_page=5";

/// A release found on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub url: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Version {
    numbers: Vec<u64>,
    /// The part after `-` (`beta`); none for a final release.
    pre: Option<String>,
}

fn parse(text: &str) -> Option<Version> {
    let text = text.trim().trim_start_matches('v');
    let (core, pre) = match text.split_once('-') {
        Some((c, p)) => (c, Some(p.to_string())),
        None => (text, None),
    };
    let numbers: Option<Vec<u64>> = core.split('.').map(|n| n.parse().ok()).collect();
    numbers.filter(|n| !n.is_empty()).map(|numbers| Version { numbers, pre })
}

fn pre_order(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.split('.'), b.split('.'));
    loop {
        match (a.next(), b.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                let o = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(x), Ok(y)) => x.cmp(&y),
                    _ => x.cmp(y),
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
        }
    }
}

/// True when `latest` (a tag such as `v0.1.1-beta`) is a newer version than `current` (`0.1.0-beta`).
/// A final release is newer than a pre-release with the same numbers. A text that is not a version is never newer.
pub fn is_newer(current: &str, latest: &str) -> bool {
    let (Some(cur), Some(new)) = (parse(current), parse(latest)) else { return false };
    let mut c = cur.numbers.clone();
    let mut n = new.numbers.clone();
    let len = c.len().max(n.len());
    c.resize(len, 0);
    n.resize(len, 0);
    match n.cmp(&c) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => match (&cur.pre, &new.pre) {
            (Some(_), None) => true,
            (Some(a), Some(b)) => pre_order(b, a) == Ordering::Greater,
            _ => false,
        },
    }
}

/// The newest release in GitHub's answer (the first one that is not a draft), if the answer makes sense.
pub fn latest_release(body: &str) -> Option<Release> {
    let list: Value = serde_json::from_str(body).ok()?;
    let first = list.as_array()?.iter().find(|r| r["draft"] != Value::Bool(true))?;
    Some(Release { tag: first["tag_name"].as_str()?.to_string(), url: first["html_url"].as_str()?.to_string() })
}

/// Ask GitHub. Blocks for up to about ten seconds. Any failure (offline, a limit, a bad answer) is `None`:
/// the check is a courtesy and never an error for the tester.
pub fn fetch_latest() -> Option<Release> {
    let out = std::process::Command::new("/usr/bin/curl")
        .args(["-sS", "--fail", "--max-time", "10", "-A", "daw-shortcut-mapper", "-H", "Accept: application/vnd.github+json", RELEASES_API])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    latest_release(&String::from_utf8_lossy(&out.stdout))
}

/// The release to tell the tester about: the newest one, if it is newer than `current`.
pub fn newer_release(current: &str, latest: Option<Release>) -> Option<Release> {
    latest.filter(|r| is_newer(current, &r.tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_numbers_win_and_equal_or_older_do_not() {
        assert!(is_newer("0.1.0-beta", "v0.1.1-beta"));
        assert!(is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("0.9.0", "v0.10.0"), "numbers, not text");
        assert!(is_newer("1.0", "1.0.1"));
        assert!(!is_newer("0.1.0-beta", "v0.1.0-beta"));
        assert!(!is_newer("0.2.0", "v0.1.9"));
    }

    #[test]
    fn a_final_release_beats_its_pre_release_and_pre_releases_are_ordered() {
        assert!(is_newer("0.1.0-beta", "v0.1.0"));
        assert!(!is_newer("0.1.0", "v0.1.0-beta"));
        assert!(is_newer("0.1.0-beta", "v0.1.0-beta.2"));
        assert!(is_newer("0.1.0-beta.2", "v0.1.0-beta.10"));
        assert!(!is_newer("0.1.0-beta.10", "v0.1.0-beta.2"));
    }

    #[test]
    fn text_that_is_not_a_version_is_never_newer() {
        for bad in ["", "latest", "v", "1.x", "nightly-2026"] {
            assert!(!is_newer("0.1.0", bad), "{bad:?}");
            assert!(!is_newer(bad, "0.2.0"), "{bad:?}");
        }
    }

    #[test]
    fn the_first_release_that_is_not_a_draft_is_used() {
        let body = r#"[{"tag_name":"v9","html_url":"https://x/9","draft":true},
            {"tag_name":"v0.1.1-beta","html_url":"https://github.com/federico-pepe/shortcut-mapper/releases/tag/v0.1.1-beta","draft":false,"prerelease":true},
            {"tag_name":"v0.1.0-beta","html_url":"https://x/0","draft":false}]"#;
        let r = latest_release(body).unwrap();
        assert_eq!(r.tag, "v0.1.1-beta");
        assert!(r.url.ends_with("/v0.1.1-beta"));
        assert_eq!(newer_release("0.1.0-beta", Some(r.clone())), Some(r.clone()));
        assert_eq!(newer_release("0.1.1-beta", Some(r)), None);
        assert_eq!(newer_release("0.1.0", None), None);
    }

    #[test]
    fn a_bad_answer_is_none_not_a_crash() {
        for body in ["", "not json", "{}", "[]", r#"[{"draft":false}]"#, r#"{"message":"API rate limit exceeded"}"#] {
            assert_eq!(latest_release(body), None, "{body:?}");
        }
    }
}
