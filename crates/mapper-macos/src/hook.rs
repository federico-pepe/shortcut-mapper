//! Global key event tap.

use crate::keymap::{keycode_to_key, mods_from_flags};
use crate::permissions::{check_permissions, missing_message};
use crate::EVENT_TAG;
use core_foundation::mach_port::CFMachPortRef;
use core_foundation::base::TCFType;
use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
use core_graphics::event::{
    CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, CallbackResult,
    EventField,
};
use mapper_core::chord::Chord;
use mapper_core::resolver::KeyInput;
use mapper_platform::traits::{HookDecision, HookError, InputHook};
use std::cell::{Cell, RefCell};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
}

pub struct MacHook;

impl InputHook for MacHook {
    fn run(&mut self, handler: &mut dyn FnMut(KeyInput) -> HookDecision) -> Result<(), HookError> {
        if let Some(msg) = missing_message(check_permissions()) {
            return Err(HookError::MissingPermission(msg));
        }
        let handler = RefCell::new(handler);
        let port: Cell<Option<CFMachPortRef>> = Cell::new(None);

        let callback = |_proxy, etype: CGEventType, event: &core_graphics::event::CGEvent| {
            match etype {
                CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                    // macOS disables a tap that is too slow or interrupted; turn it back on.
                    eprintln!("event tap was disabled by the system ({etype:?}); re-enabling");
                    if let Some(p) = port.get() {
                        unsafe { CGEventTapEnable(p, true) };
                    }
                    return CallbackResult::Keep;
                }
                CGEventType::KeyDown | CGEventType::KeyUp => {}
                _ => return CallbackResult::Keep,
            }
            let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16;
            let Some(key) = keycode_to_key(code) else {
                return CallbackResult::Keep;
            };
            let input = KeyInput {
                chord: Some(Chord { key, mods: mods_from_flags(event.get_flags().bits()) }),
                is_down: matches!(etype, CGEventType::KeyDown),
                is_repeat: event.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT) != 0,
                synthetic: event.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA) == EVENT_TAG,
            };
            match (handler.borrow_mut())(input) {
                HookDecision::Pass => CallbackResult::Keep,
                HookDecision::Suppress => CallbackResult::Drop,
            }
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
        CFRunLoop::run_current();
        Ok(())
    }
}
