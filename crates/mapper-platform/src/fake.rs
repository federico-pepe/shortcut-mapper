//! In-memory platform for tests: scripted state in, recorded actions out.

use crate::traits::{ActiveApp, AppId, EmitError, Emitter, Focus, MenuError, MenuInvoker};
use mapper_core::key::Key;
use std::collections::HashSet;
use mapper_core::chord::Chord;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Default)]
pub struct FakePlatform {
    pub frontmost: Mutex<Option<AppId>>,
    pub text_focus: Mutex<bool>,
    pub emitted: Mutex<Vec<(Chord, bool)>>,
    pub emitted_repeats: Mutex<Vec<bool>>,
    pub focus_queries: AtomicUsize,
    /// Keys the fake layout cannot type; emitting them fails.
    pub untypable: Mutex<HashSet<Key>>,
    /// Keys the fake layout types only with Shift; they fail when the fallback is off.
    pub needs_shift: Mutex<HashSet<Key>>,
    pub menu_calls: Mutex<Vec<(AppId, Vec<String>)>>,
}

impl FakePlatform {
    pub fn with_frontmost(app: &str) -> FakePlatform {
        let f = FakePlatform::default();
        *f.frontmost.lock().unwrap() = Some(AppId(app.to_string()));
        f
    }
    pub fn emitted(&self) -> Vec<(Chord, bool)> {
        self.emitted.lock().unwrap().clone()
    }
}

impl ActiveApp for FakePlatform {
    fn frontmost(&self) -> Option<AppId> {
        self.frontmost.lock().unwrap().clone()
    }
}
impl Focus for FakePlatform {
    fn text_focused(&self) -> bool {
        self.focus_queries.fetch_add(1, Ordering::SeqCst);
        *self.text_focus.lock().unwrap()
    }
}
impl Emitter for FakePlatform {
    fn emit(&self, chord: Chord, is_down: bool, is_repeat: bool, shift_fallback: bool) -> Result<(), EmitError> {
        if self.untypable.lock().unwrap().contains(&chord.key) {
            return Err(EmitError::KeyUnavailable(chord.key.name().to_string()));
        }
        if !shift_fallback && self.needs_shift.lock().unwrap().contains(&chord.key) {
            return Err(EmitError::NeedsShift(chord.key.name().to_string()));
        }
        self.emitted.lock().unwrap().push((chord, is_down));
        self.emitted_repeats.lock().unwrap().push(is_repeat);
        Ok(())
    }
}
impl MenuInvoker for FakePlatform {
    fn invoke(&self, app: &AppId, path: &[String]) -> Result<(), MenuError> {
        self.menu_calls.lock().unwrap().push((app.clone(), path.to_vec()));
        Ok(())
    }
}
