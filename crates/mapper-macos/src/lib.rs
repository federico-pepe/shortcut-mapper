//! macOS platform implementation: event tap, emitter, active app, permissions.
#![cfg(target_os = "macos")]

pub mod active_app;
pub mod ax;
pub mod emitter;
pub mod focus;
pub mod hook;
pub mod keymap;
pub mod layout;
pub mod layout_provider;
pub mod menu;
pub mod menu_title;
pub mod platform;
pub mod permissions;

/// Value stored in `EVENT_SOURCE_USER_DATA` on every event we post, so the hook can
/// recognise and ignore our own output. ASCII "SHMP".
pub const EVENT_TAG: i64 = 0x5348_4D50;
