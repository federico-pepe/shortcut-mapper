//! Menu-item fallback: find a menu item by title path and press it via Accessibility.

use crate::ax::{ax_application, AxNode};
use mapper_platform::traits::{AppId, MenuError, MenuInvoker};
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;

/// A node in a menu hierarchy, abstracted so path lookup can be tested without AX.
pub trait MenuNode: Sized {
    fn title(&self) -> Option<String>;
    /// Items directly under this node (menu bar items for the root, sub-items otherwise).
    fn children(&self) -> Vec<Self>;
}

/// Walk `path` by exact, case-sensitive title match, starting among `top`.
pub fn resolve_path<N: MenuNode>(top: Vec<N>, path: &[String]) -> Result<N, MenuError> {
    let mut level = top;
    let mut found: Option<N> = None;
    for (i, wanted) in path.iter().enumerate() {
        let next = level.into_iter().find(|n| n.title().as_deref() == Some(wanted.as_str()));
        match next {
            Some(n) => {
                level = if i + 1 < path.len() { n.children() } else { Vec::new() };
                found = Some(n);
            }
            None => return Err(MenuError::NotFound(path[..=i].join(" > "))),
        }
    }
    found.ok_or_else(|| MenuError::NotFound("(empty menu path)".into()))
}

impl MenuNode for AxNode {
    fn title(&self) -> Option<String> {
        self.string_attr("AXTitle")
    }

    /// AX nests items under an `AXMenu` wrapper; flatten it so children are the items.
    fn children(&self) -> Vec<AxNode> {
        self.raw_children()
            .into_iter()
            .flat_map(|c| {
                if c.string_attr("AXRole").as_deref() == Some("AXMenu") {
                    c.raw_children()
                } else {
                    vec![c]
                }
            })
            .collect()
    }
}


fn pid_for(app: &AppId) -> Result<i32, MenuError> {
    let apps = NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(&app.0));
    apps.iter()
        .next()
        .map(|a| a.processIdentifier())
        .ok_or_else(|| MenuError::NotFound(format!("application {} is not running", app.0)))
}

pub struct MacMenuInvoker;

impl MacMenuInvoker {
    fn locate(&self, app: &AppId, path: &[String]) -> Result<AxNode, MenuError> {
        let pid = pid_for(app)?;
        let root = ax_application(pid, 2.0)
            .ok_or_else(|| MenuError::Unavailable("could not create accessibility element".into()))?;
        let bar = root
            .attr("AXMenuBar")
            .ok_or_else(|| MenuError::Unavailable("menu bar not readable (is Accessibility granted?)".into()))?;
        resolve_path(AxNode::new(bar).children(), path)
    }
}

impl MenuInvoker for MacMenuInvoker {
    fn invoke(&self, app: &AppId, path: &[String]) -> Result<(), MenuError> {
        self.locate(app, path)?.press()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        title: &'static str,
        kids: Vec<Fake>,
    }
    impl MenuNode for Fake {
        fn title(&self) -> Option<String> {
            Some(self.title.to_string())
        }
        fn children(&self) -> Vec<Fake> {
            self.kids.iter().map(|k| Fake { title: k.title, kids: k.children_owned() }).collect()
        }
    }
    impl Fake {
        fn children_owned(&self) -> Vec<Fake> {
            self.children()
        }
    }
    fn leaf(title: &'static str) -> Fake {
        Fake { title, kids: vec![] }
    }
    fn tree() -> Vec<Fake> {
        vec![
            Fake { title: "File", kids: vec![leaf("Open")] },
            Fake { title: "View", kids: vec![leaf("Media Explorer"), Fake { title: "Zoom", kids: vec![leaf("In")] }] },
        ]
    }
    fn p(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn menu_path_lookup_matches_titles_case_sensitively() {
        assert_eq!(resolve_path(tree(), &p(&["View", "Media Explorer"])).unwrap().title, "Media Explorer");
        assert_eq!(resolve_path(tree(), &p(&["View", "Zoom", "In"])).unwrap().title, "In");
        assert!(resolve_path(tree(), &p(&["view", "Media Explorer"])).is_err());
    }

    #[test]
    fn missing_item_returns_menu_error_naming_the_path() {
        match resolve_path(tree(), &p(&["View", "Nope"])) {
            Err(MenuError::NotFound(s)) => assert_eq!(s, "View > Nope"),
            other => panic!("unexpected {:?}", other.map(|n| n.title)),
        }
    }

    #[test]
    fn empty_path_is_an_error() {
        assert!(resolve_path(tree(), &[]).is_err());
    }

    /// Read-only check of the real AX walk against Finder; needs Accessibility granted.
    /// Run with: cargo test -p mapper-macos -- --ignored finder
    #[test]
    #[ignore]
    fn finder_menu_path_is_found_without_pressing() {
        let found = MacMenuInvoker.locate(&AppId("com.apple.finder".into()), &p(&["File", "New Finder Window"]));
        if let Err(e) = &found {
            eprintln!("lookup error: {e}; permissions: {:?}", crate::permissions::check_permissions());
        }
        assert_eq!(found.ok().and_then(|n| n.title()).as_deref(), Some("New Finder Window"));
    }
}
