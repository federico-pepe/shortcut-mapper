//! Accessibility and Input Monitoring permission checks.

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionStatus {
    pub accessibility: bool,
    pub input_monitoring: bool,
}

pub fn check_permissions() -> PermissionStatus {
    // Both are read-only preflight checks; neither shows a system prompt.
    unsafe {
        PermissionStatus { accessibility: AXIsProcessTrusted(), input_monitoring: CGPreflightListenEventAccess() }
    }
}

/// Human-readable instructions when something is missing; `None` when all granted.
pub fn missing_message(s: PermissionStatus) -> Option<String> {
    let mut missing = Vec::new();
    if !s.accessibility {
        missing.push("Accessibility");
    }
    if !s.input_monitoring {
        missing.push("Input Monitoring");
    }
    if missing.is_empty() {
        None
    } else {
        Some(format!(
            "Missing macOS permission(s): {}. Grant them to your terminal (or this app) in \
             System Settings > Privacy & Security, then restart.",
            missing.join(" and ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_names_each_missing_permission() {
        let none = PermissionStatus { accessibility: false, input_monitoring: false };
        let m = missing_message(none).unwrap();
        assert!(m.contains("Accessibility") && m.contains("Input Monitoring"));
        let one = PermissionStatus { accessibility: true, input_monitoring: false };
        let m = missing_message(one).unwrap();
        assert!(m.contains("Input Monitoring") && !m.contains("Accessibility and"));
    }

    #[test]
    fn no_message_when_all_granted() {
        assert_eq!(missing_message(PermissionStatus { accessibility: true, input_monitoring: true }), None);
    }
}
