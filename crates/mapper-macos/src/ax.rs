//! Thin Accessibility (AX) FFI shared by the menu fallback and focus detection.

use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::string::{CFString, CFStringRef};
use mapper_platform::traits::MenuError;
use std::ffi::c_void;

type AxRef = *const c_void;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> AxRef;
    fn AXUIElementCreateSystemWide() -> AxRef;
    fn AXUIElementCopyAttributeValue(el: AxRef, attr: CFStringRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementPerformAction(el: AxRef, action: CFStringRef) -> i32;
    fn AXUIElementSetMessagingTimeout(el: AxRef, seconds: f32) -> i32;
}

pub const AX_API_DISABLED: i32 = -25211;

pub struct AxNode(pub CFType);

/// An application element with its own messaging timeout, so a slow menu walk is not cut
/// short by the short system-wide timeout used for focus checks.
pub fn ax_application(pid: i32, timeout_secs: f32) -> Option<AxNode> {
    let p = unsafe { AXUIElementCreateApplication(pid) };
    if p.is_null() {
        return None;
    }
    unsafe { AXUIElementSetMessagingTimeout(p, timeout_secs) };
    Some(AxNode(unsafe { CFType::wrap_under_create_rule(p as CFTypeRef) }))
}

/// The system-wide element, with a short messaging timeout so a hung app can't stall key handling.
pub fn ax_system_wide(timeout_secs: f32) -> Option<AxNode> {
    let p = unsafe { AXUIElementCreateSystemWide() };
    if p.is_null() {
        return None;
    }
    unsafe { AXUIElementSetMessagingTimeout(p, timeout_secs) };
    Some(AxNode(unsafe { CFType::wrap_under_create_rule(p as CFTypeRef) }))
}

impl AxNode {
    pub fn new(v: CFType) -> AxNode {
        AxNode(v)
    }

    pub fn attr(&self, name: &'static str) -> Option<CFType> {
        let key = CFString::from_static_string(name);
        let mut out: CFTypeRef = std::ptr::null();
        let err = unsafe { AXUIElementCopyAttributeValue(self.0.as_CFTypeRef(), key.as_concrete_TypeRef(), &mut out) };
        if err != 0 || out.is_null() {
            return None;
        }
        Some(unsafe { CFType::wrap_under_create_rule(out) })
    }

    pub fn string_attr(&self, name: &'static str) -> Option<String> {
        let v = self.attr(name)?;
        let s = v.downcast::<CFString>()?;
        Some(s.to_string())
    }

    pub fn raw_children(&self) -> Vec<AxNode> {
        let Some(v) = self.attr("AXChildren") else { return Vec::new() };
        let ptr = v.as_CFTypeRef() as CFArrayRef;
        let arr: CFArray<CFType> = unsafe { CFArray::wrap_under_get_rule(ptr) };
        arr.iter().map(|item| AxNode((*item).clone())).collect()
    }

    pub fn press(&self) -> Result<(), MenuError> {
        let action = CFString::from_static_string("AXPress");
        let err = unsafe { AXUIElementPerformAction(self.0.as_CFTypeRef(), action.as_concrete_TypeRef()) };
        match err {
            0 => Ok(()),
            AX_API_DISABLED => Err(MenuError::Unavailable("Accessibility permission not granted".into())),
            e => Err(MenuError::Unavailable(format!("AXPress failed with error {e}"))),
        }
    }
}
