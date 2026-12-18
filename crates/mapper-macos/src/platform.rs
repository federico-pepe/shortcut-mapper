//! The macOS platform bundle handed to the engine.

use crate::active_app::MacActiveApp;
use crate::emitter::MacEmitter;
use crate::focus::MacFocus;
use crate::menu::MacMenuInvoker;
use mapper_core::chord::Chord;
use mapper_platform::traits::{ActiveApp, AppId, Emitter, Focus, MenuError, MenuInvoker};

pub struct MacPlatform {
    app: MacActiveApp,
    emitter: MacEmitter,
    menu: MacMenuInvoker,
    focus: MacFocus,
}

impl MacPlatform {
    pub fn new() -> MacPlatform {
        MacPlatform { app: MacActiveApp, emitter: MacEmitter, menu: MacMenuInvoker, focus: MacFocus::new() }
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

impl MenuInvoker for MacPlatform {
    fn invoke(&self, app: &AppId, path: &[String]) -> Result<(), MenuError> {
        self.menu.invoke(app, path)
    }
}

impl Focus for MacPlatform {
    fn text_focused(&self) -> bool {
        self.focus.text_focused()
    }
}
