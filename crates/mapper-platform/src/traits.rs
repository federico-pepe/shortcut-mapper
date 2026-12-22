//! What each OS must provide. The core never touches the OS directly.

use mapper_core::chord::Chord;
use mapper_core::resolver::KeyInput;

/// Opaque application identifier (bundle id on macOS, exe name on Windows).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AppId(pub String);

pub trait ActiveApp {
    fn frontmost(&self) -> Option<AppId>;
}

pub trait Focus {
    /// True when a text input has keyboard focus. Best effort; false if unknown.
    fn text_focused(&self) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EmitError {
    #[error("`{0}` cannot be typed on the active keyboard layout")]
    KeyUnavailable(String),
    #[error("`{0}` can be typed on the active keyboard layout only with Shift added")]
    NeedsShift(String),
}

pub trait Emitter {
    /// Post a synthetic key event, tagged so the hook reports it with `synthetic: true`.
    /// When `shift_fallback` is false, a key that the layout types only with Shift is refused
    /// (`EmitError::NeedsShift`) instead of being sent with Shift added.
    fn emit(&self, chord: Chord, is_down: bool, is_repeat: bool, shift_fallback: bool) -> Result<(), EmitError>;
}

#[derive(Debug, thiserror::Error)]
pub enum MenuError {
    #[error("menu item not found: {0}")]
    NotFound(String),
    #[error("accessibility unavailable: {0}")]
    Unavailable(String),
}

pub trait MenuInvoker {
    fn invoke(&self, app: &AppId, path: &[String]) -> Result<(), MenuError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookDecision {
    Pass,
    Suppress,
}

/// What a hook tells its handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookEvent {
    Key(KeyInput),
    /// The hook may have missed events (macOS turned the tap off): forget what is held down.
    Reset,
}

#[derive(Debug, thiserror::Error)]
pub enum HookError {
    #[error("missing permission: {0}")]
    MissingPermission(String),
    #[error("{0}")]
    Other(String),
}

pub trait InputHook {
    /// Blocks, calling `handler` for every key event until the hook stops.
    fn run(&mut self, handler: &mut dyn FnMut(HookEvent) -> HookDecision) -> Result<(), HookError>;
}
