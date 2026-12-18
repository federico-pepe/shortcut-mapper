//! The macOS platform bundle handed to the engine.

use crate::active_app::MacActiveApp;
use crate::emitter::MacEmitter;
use mapper_core::chord::Chord;
use mapper_platform::traits::{ActiveApp, AppId, Emitter, Focus, MenuError, MenuInvoker};

pub struct MacPlatform {
    app: MacActiveApp,
    emitter: MacEmitter,
}

impl MacPlatform {
    pub fn new() -> MacPlatform {
        MacPlatform { app: MacActiveApp, emitter: MacEmitter }
    }
}

impl Default for MacPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl ActiveApp for MacPlatform {
    fn frontmost(&self) -> Option<AppId> {
        self.app.frontmost()
    }
}

impl Emitter for MacPlatform {
    fn emit(&self, chord: Chord, is_down: bool) {
        self.emitter.emit(chord, is_down)
    }
}

// Replaced by the accessibility-based implementations in later tasks.
impl Focus for MacPlatform {
    fn text_focused(&self) -> bool {
        false
    }
}

impl MenuInvoker for MacPlatform {
    fn invoke(&self, _app: &AppId, _path: &[String]) -> Result<(), MenuError> {
        Err(MenuError::Unavailable("menu fallback not implemented yet".into()))
    }
}
