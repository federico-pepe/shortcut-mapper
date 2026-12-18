//! The real keyboard layout, read with Text Input Services (TIS) and `UCKeyTranslate`.
//!
//! TIS must only be called on the main thread. So the snapshot is built on the main thread
//! and refreshed there when macOS posts the input-source-changed notification; the event-tap
//! and emitter threads only read the shared `Layout`.

use crate::layout::{Layout, SharedLayout};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::data::{CFData, CFDataRef};
use core_foundation::string::{CFString, CFStringRef};
use std::ffi::c_void;

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn TISCopyCurrentKeyboardLayoutInputSource() -> CFTypeRef;
    fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> CFTypeRef;
    fn TISGetInputSourceProperty(source: CFTypeRef, key: CFStringRef) -> CFTypeRef;
    static kTISPropertyUnicodeKeyLayoutData: CFStringRef;
    fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const c_void,
        virtual_key_code: u16,
        key_action: u16,
        modifier_key_state: u32,
        keyboard_type: u32,
        options: u32,
        dead_key_state: *mut u32,
        max_len: usize,
        actual_len: *mut usize,
        out: *mut u16,
    ) -> i32;
}

const SHIFT_STATE: u32 = 2; // (shiftKey >> 8)
const NO_DEAD_KEYS: u32 = 1; // kUCKeyTranslateNoDeadKeysMask

/// Read the active layout. **Main thread only.**
pub fn current_layout() -> Layout {
    unsafe {
        let mut source = TISCopyCurrentKeyboardLayoutInputSource();
        let mut data = if source.is_null() { std::ptr::null() } else { TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) };
        if data.is_null() {
            // The current source has no Unicode layout (e.g. an input method): use the ASCII one.
            source = TISCopyCurrentASCIICapableKeyboardLayoutInputSource();
            data = if source.is_null() { std::ptr::null() } else { TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) };
        }
        if data.is_null() {
            eprintln!("could not read the keyboard layout; printable keys will not be remapped");
            return Layout::default();
        }
        // `source` is a +1 reference; `data` is borrowed from it, so keep both alive until the end.
        let _owner = CFType::wrap_under_create_rule(source);
        let cfdata = CFData::wrap_under_get_rule(data as CFDataRef);
        let ptr = cfdata.bytes().as_ptr() as *const c_void;
        let kbd_type = LMGetKbdType() as u32;
        Layout::build(&|code, shift| {
            let mut dead = 0u32;
            let mut len = 0usize;
            let mut buf = [0u16; 4];
            let state = if shift { SHIFT_STATE } else { 0 };
            let err = UCKeyTranslate(ptr, code, 0, state, kbd_type, NO_DEAD_KEYS, &mut dead, buf.len(), &mut len, buf.as_mut_ptr());
            if err != 0 || len != 1 {
                return None;
            }
            char::from_u32(buf[0] as u32)
        })
    }
}

type CFNotificationCenterRef = *const c_void;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFNotificationCenterGetDistributedCenter() -> CFNotificationCenterRef;
    fn CFNotificationCenterAddObserver(
        center: CFNotificationCenterRef,
        observer: *const c_void,
        callback: extern "C" fn(CFNotificationCenterRef, *mut c_void, CFStringRef, *const c_void, *const c_void),
        name: CFStringRef,
        object: *const c_void,
        suspension_behavior: isize,
    );
}

const DELIVER_IMMEDIATELY: isize = 4;

extern "C" fn layout_changed(_c: CFNotificationCenterRef, observer: *mut c_void, _n: CFStringRef, _o: *const c_void, _u: *const c_void) {
    // SAFETY: `observer` is the leaked `Box<SharedLayout>` registered in `install_layout_tracking`.
    let shared = unsafe { &*(observer as *const SharedLayout) };
    shared.set(current_layout());
}

/// Snapshot the layout now and keep it fresh. **Call on the main thread, before the run loop starts.**
pub fn install_layout_tracking() -> SharedLayout {
    let shared = SharedLayout::new(current_layout());
    let observer = Box::into_raw(Box::new(shared.clone())) as *const c_void; // lives for the process
    let name = CFString::from_static_string("com.apple.Carbon.TISNotifySelectedKeyboardInputSourceChanged");
    unsafe {
        CFNotificationCenterAddObserver(
            CFNotificationCenterGetDistributedCenter(),
            observer,
            layout_changed,
            name.as_concrete_TypeRef(),
            std::ptr::null(),
            DELIVER_IMMEDIATELY,
        );
    }
    shared
}
