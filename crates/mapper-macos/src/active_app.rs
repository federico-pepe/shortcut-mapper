//! Frontmost application via NSWorkspace.

use mapper_platform::traits::{ActiveApp, AppId};
use objc2_app_kit::NSWorkspace;

pub struct MacActiveApp;

impl ActiveApp for MacActiveApp {
    fn frontmost(&self) -> Option<AppId> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let id = app.bundleIdentifier()?;
        Some(AppId(id.to_string()))
    }
}
