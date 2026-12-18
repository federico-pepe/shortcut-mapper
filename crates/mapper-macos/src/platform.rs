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
    focus: MacFocus,
}

impl MacPlatform {
    pub fn new() -> MacPlatform {
        MacPlatform { app: MacActiveApp, emitter: MacEmitter, focus: MacFocus::new() }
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
    fn emit(&self, chord: Chord, is_down: bool, is_repeat: bool) {
        self.emitter.emit(chord, is_down, is_repeat)
    }
}

impl MenuInvoker for MacPlatform {
    /// The menu walk makes many cross-process calls; never run it inside the event tap, where
    /// it would stall every keystroke on the system. Failures are logged from the worker.
    fn invoke(&self, app: &AppId, path: &[String]) -> Result<(), MenuError> {
        let (app, path) = (app.clone(), path.to_vec());
        std::thread::spawn(move || {
            if let Err(e) = MacMenuInvoker.invoke(&app, &path) {
                eprintln!("menu fallback failed: {e}");
            }
        });
        Ok(())
    }
}

impl Focus for MacPlatform {
    fn text_focused(&self) -> bool {
        self.focus.text_focused()
    }
}
