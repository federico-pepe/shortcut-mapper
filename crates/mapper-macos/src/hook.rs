//! Global key event tap.

use crate::keymap::mods_from_flags;
use crate::layout::{Layout, SharedLayout};
use crate::permissions::{check_permissions, missing_message, PermissionStatus};
use crate::EVENT_TAG;
use core_foundation::mach_port::CFMachPortRef;
use core_foundation::base::TCFType;
use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
use core_graphics::event::{
    CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, CallbackResult,
    EventField,
};
use mapper_core::chord::{Chord, Mods};
use mapper_core::resolver::KeyInput;
use mapper_platform::traits::{HookDecision, HookError, HookEvent, InputHook};
use std::sync::{Arc, Mutex};
use std::cell::{Cell, RefCell};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventTapIsEnabled(tap: CFMachPortRef) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRunLoopStop(rl: *const std::ffi::c_void);
}

/// Stops a running hook from another thread, so the thread can release held keys before the app quits.
#[derive(Clone, Default)]
pub struct StopHandle {
    /// The hook thread's run loop while `run` is going (a raw `CFRunLoopRef`), else none.
    run_loop: Arc<Mutex<Option<usize>>>,
}

impl StopHandle {
    /// Ask the hook to return. Does nothing if it is not running.
    pub fn stop(&self) {
        if let Some(rl) = *self.run_loop.lock().expect("stop handle lock") {
            // SAFETY: `run` clears the pointer under this lock before it returns, so the run loop is alive.
            unsafe { CFRunLoopStop(rl as *const std::ffi::c_void) };
        }
    }
}

/// Why the tap can no longer be trusted after macOS disabled it, if it can't.
pub fn tap_failure(perms: PermissionStatus, tap_enabled: bool) -> Option<String> {
    if let Some(msg) = missing_message(perms) {
        return Some(msg);
    }
    if !tap_enabled {
        return Some("the event tap is disabled and could not be re-enabled".to_string());
    }
    None
}

/// Name a key event for the engine, or `None` for a key we have no name for.
fn key_input(layout: &Layout, code: u16, flags: u64, is_down: bool, is_repeat: bool, synthetic: bool) -> Option<KeyInput> {
    let mods = mods_from_flags(flags);
    let chord = Chord { key: layout.key_for_keycode(code)?, mods };
    // The Shift that types the character belongs to the character, so it is not a modifier of the chord.
    let shifted = layout
        .shifted_key_for_keycode(code)
        .filter(|_| mods.contains(Mods::SHIFT))
        .map(|key| Chord { key, mods: Mods(mods.0 & !Mods::SHIFT.0) });
    Some(KeyInput { chord: Some(chord), shifted, is_down, is_repeat, synthetic })
}

pub struct MacHook {
    layout: SharedLayout,
    stop: StopHandle,
}

impl MacHook {
    pub fn new(layout: SharedLayout) -> MacHook {
        MacHook { layout, stop: StopHandle::default() }
    }

    /// A handle that can stop `run` from another thread.
    pub fn stop_handle(&self) -> StopHandle {
        self.stop.clone()
    }
}

impl InputHook for MacHook {
    fn run(&mut self, handler: &mut dyn FnMut(HookEvent) -> HookDecision) -> Result<(), HookError> {
        if let Some(msg) = missing_message(check_permissions()) {
            return Err(HookError::MissingPermission(msg));
        }
        let handler = RefCell::new(handler);
        let port: Cell<Option<CFMachPortRef>> = Cell::new(None);
        let failure: RefCell<Option<String>> = RefCell::new(None);

        // Each event gets its own autorelease pool: the run loop's pool is only emptied when the loop returns,
        // so Objective-C objects made while handling events (focus and layout calls) would pile up all day.
        let callback = |_proxy, etype: CGEventType, event: &core_graphics::event::CGEvent| {
            objc2::rc::autoreleasepool(|_pool| {
                match etype {
                    CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                        // macOS disables a tap that is too slow or interrupted; turn it back on.
                        eprintln!("event tap was disabled by the system ({etype:?}); re-enabling");
                        // Key events were lost while the tap was off: tell the engine to release held keys.
                        (handler.borrow_mut())(HookEvent::Reset);
                        if let Some(p) = port.get() {
                            unsafe { CGEventTapEnable(p, true) };
                            // Re-enabling can't help if permission was revoked: stop instead of
                            // silently leaving the user without remapping.
                            let enabled = unsafe { CGEventTapIsEnabled(p) };
                            if let Some(msg) = tap_failure(check_permissions(), enabled) {
                                *failure.borrow_mut() = Some(msg);
                                CFRunLoop::get_current().stop();
                            }
                        }
                        return CallbackResult::Keep;
                    }
                    CGEventType::KeyDown | CGEventType::KeyUp => {}
                    _ => return CallbackResult::Keep,
                }
                let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16;
                let Some(input) = key_input(
                    &self.layout.snapshot(),
                    code,
                    event.get_flags().bits(),
                    matches!(etype, CGEventType::KeyDown),
                    event.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT) != 0,
                    event.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA) == EVENT_TAG,
                ) else {
                    return CallbackResult::Keep;
                };
                match (handler.borrow_mut())(HookEvent::Key(input)) {
                    HookDecision::Pass => CallbackResult::Keep,
                    HookDecision::Suppress => CallbackResult::Drop,
                }
            })
        };

        // SAFETY: the tap is dropped before this function returns, so the callback
        // (which borrows `handler` and `port`) is never called after they are gone.
        let tap = unsafe {
            CGEventTap::new_unchecked(
                CGEventTapLocation::Session,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::Default,
                vec![CGEventType::KeyDown, CGEventType::KeyUp],
                callback,
            )
        }
        .map_err(|_| {
            HookError::Other("could not create the event tap (is Input Monitoring granted?)".into())
        })?;

        port.set(Some(tap.mach_port().as_concrete_TypeRef()));
        let source = tap
            .mach_port()
            .create_runloop_source(0)
            .map_err(|_| HookError::Other("could not create run loop source".into()))?;
        CFRunLoop::get_current().add_source(&source, unsafe { kCFRunLoopCommonModes });
        tap.enable();
        let current = CFRunLoop::get_current();
        {
            use core_foundation::base::TCFType as _;
            *self.stop.run_loop.lock().expect("stop handle lock") = Some(current.as_concrete_TypeRef() as usize);
        }
        CFRunLoop::run_current();
        *self.stop.run_loop.lock().expect("stop handle lock") = None;
        // The tap ends here, so key-ups can no longer reach the engine.
        (handler.borrow_mut())(HookEvent::Reset);
        let outcome = failure.borrow_mut().take();
        drop(tap); // the callback borrows `failure`; end the tap before leaving scope
        match outcome {
            Some(msg) => Err(HookError::MissingPermission(msg)),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both names of a key press, as text.
    fn names(layout: &Layout, code: u16, mods: &str) -> (String, Option<String>) {
        let flags = crate::keymap::flags_from_mods(Chord::parse(&format!("{mods}+a")).unwrap().mods);
        let i = key_input(layout, code, flags, true, false, false).unwrap();
        (i.chord.unwrap().to_string(), i.shifted.map(|c| c.to_string()))
    }

    #[test]
    fn a_press_with_shift_is_also_named_by_the_character_it_types() {
        use crate::layout::fixtures::{italian_pro, layout_from, US};
        let us = layout_from(US);
        assert_eq!(names(&us, 0x18, "cmd+shift"), ("cmd+shift+equal".into(), Some("cmd+plus".into())));
        assert_eq!(names(&us, 0x18, "cmd"), ("cmd+equal".into(), None), "no Shift, one name");
        assert_eq!(names(&us, 0x01, "cmd+shift"), ("cmd+shift+s".into(), None), "a capital letter is the same key");
        assert_eq!(names(&us, 0x12, "shift"), ("shift+1".into(), None), "`!` has no key name");
        assert_eq!(names(&layout_from(&italian_pro()), 0x1D, "cmd+shift"), ("cmd+shift+0".into(), Some("cmd+equal".into())));
    }

    fn perms(a: bool, i: bool) -> PermissionStatus {
        PermissionStatus { accessibility: a, input_monitoring: i }
    }

    #[test]
    fn tap_failure_reports_lost_permission_or_disabled_tap() {
        assert_eq!(tap_failure(perms(true, true), true), None);
        assert!(tap_failure(perms(false, true), true).unwrap().contains("Accessibility"));
        assert!(tap_failure(perms(true, false), true).unwrap().contains("Input Monitoring"));
        assert!(tap_failure(perms(true, true), false).unwrap().contains("disabled"));
    }
}
