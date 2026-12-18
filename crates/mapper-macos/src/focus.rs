//! Text-field focus detection via the Accessibility API.

use crate::ax::ax_system_wide;
use mapper_platform::traits::Focus;
use std::sync::atomic::{AtomicBool, Ordering};

/// AX roles that mean the user is typing text.
pub fn is_text_role(role: &str) -> bool {
    matches!(role, "AXTextField" | "AXTextArea" | "AXComboBox" | "AXSearchField" | "AXSecureTextField")
}

pub struct MacFocus {
    warned: AtomicBool,
}

impl MacFocus {
    pub fn new() -> MacFocus {
        MacFocus { warned: AtomicBool::new(false) }
    }
}

impl Default for MacFocus {
    fn default() -> Self {
        Self::new()
    }
}

impl Focus for MacFocus {
    fn text_focused(&self) -> bool {
        let Some(system) = ax_system_wide(0.05) else { return false };
        let role = system
            .attr("AXFocusedUIElement")
            .and_then(|el| crate::ax::AxNode::new(el).string_attr("AXRole"));
        match role {
            Some(r) => is_text_role(&r),
            None => {
                // Unknown focus (no permission, or app doesn't expose it): keep remapping.
                if !self.warned.swap(true, Ordering::Relaxed) {
                    eprintln!("could not read the focused element; text-field detection is inactive");
                }
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_is_text_input() {
        for r in ["AXTextField", "AXTextArea", "AXComboBox", "AXSearchField", "AXSecureTextField"] {
            assert!(is_text_role(r), "{r}");
        }
        for r in ["AXButton", "AXGroup", "AXScrollArea", "AXWindow", ""] {
            assert!(!is_text_role(r), "{r}");
        }
    }
}
