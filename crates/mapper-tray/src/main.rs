//! Menu bar app: enable / pause toggles around the same engine the CLI runs.

use std::sync::atomic::{AtomicBool, Ordering};

/// What the menu shows; `apply` pushes it into the engine's shared pause flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayState {
    pub enabled: bool,
    pub paused: bool,
}

impl TrayState {
    pub fn new() -> TrayState {
        TrayState { enabled: true, paused: false }
    }

    /// The engine only knows "paused"; disabling the tool is the same as pausing it.
    pub fn engine_paused(&self) -> bool {
        !self.enabled || self.paused
    }

    pub fn apply(&self, engine_paused_flag: &AtomicBool) {
        engine_paused_flag.store(self.engine_paused(), Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_state_maps_to_engine_flags() {
        let flag = AtomicBool::new(false);
        let mut s = TrayState::new();
        s.apply(&flag);
        assert!(!flag.load(Ordering::SeqCst), "enabled and not paused runs the engine");

        s.paused = true;
        s.apply(&flag);
        assert!(flag.load(Ordering::SeqCst), "paused stops remapping");

        s.paused = false;
        s.enabled = false;
        s.apply(&flag);
        assert!(flag.load(Ordering::SeqCst), "disabled stops remapping");

        s.enabled = true;
        s.apply(&flag);
        assert!(!flag.load(Ordering::SeqCst), "re-enabled resumes");
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use super::TrayState;
    use mapper_cli::{config_dir, load_all};
    use mapper_macos::hook::MacHook;
    use mapper_macos::platform::MacPlatform;
    use mapper_platform::engine::Engine;
    use mapper_platform::traits::InputHook;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use tao::event::Event;
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, TrayIconBuilder};

    enum UserEvent {
        Menu(MenuEvent),
        Fatal(String),
    }

    /// A 22x22 template icon (black disc); macOS tints it for light/dark menu bars.
    fn icon() -> Icon {
        const N: u32 = 22;
        let mut rgba = Vec::with_capacity((N * N * 4) as usize);
        for y in 0..N {
            for x in 0..N {
                let (dx, dy) = (x as f32 - 10.5, y as f32 - 10.5);
                let alpha = if dx * dx + dy * dy <= 8.0 * 8.0 { 255 } else { 0 };
                rgba.extend_from_slice(&[0, 0, 0, alpha]);
            }
        }
        Icon::from_rgba(rgba, N, N).expect("valid icon")
    }

    pub fn run() {
        let usermap = config_dir().join("usermap.json");
        let loaded = match load_all(&usermap, None) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("error: {e:#}\nCreate {} (see examples/usermap.json).", usermap.display());
                std::process::exit(1);
            }
        };

        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
            let _ = proxy.send_event(UserEvent::Menu(e));
        })));

        // The layout snapshot (and its change observer) must be set up on the main thread.
        let layout = mapper_macos::layout_provider::install_layout_tracking();
        let paused = Arc::new(AtomicBool::new(false));
        {
            // The remapper runs on its own thread with its own CFRunLoop.
            let paused = paused.clone();
            let layout = layout.clone();
            let proxy = event_loop.create_proxy();
            std::thread::spawn(move || {
                let mut engine = Engine::new(loaded.resolver, MacPlatform::new(layout.clone()), loaded.app_to_daw, paused);
                if let Err(e) = MacHook::new(layout).run(&mut |input| engine.handle(input)) {
                    let _ = proxy.send_event(UserEvent::Fatal(e.to_string()));
                }
            });
        }

        let enabled_item = CheckMenuItem::new("Enabled", true, true, None);
        let paused_item = CheckMenuItem::new("Paused", true, false, None);
        let open_item = MenuItem::new("Open config folder", true, None);
        let quit_item = MenuItem::new("Quit", true, None);
        let menu = Menu::new();
        menu.append_items(&[&enabled_item, &paused_item, &PredefinedMenuItem::separator(), &open_item, &quit_item])
            .expect("menu builds");
        let _tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon_templated(icon())
            .with_tooltip("Shortcut Mapper")
            .build()
            .expect("tray icon builds (must run on the main thread)");

        let mut state = TrayState::new();
        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(UserEvent::Fatal(msg)) => {
                    eprintln!("error: {msg}");
                    *control_flow = ControlFlow::Exit;
                }
                Event::UserEvent(UserEvent::Menu(e)) => {
                    if e.id == quit_item.id() {
                        *control_flow = ControlFlow::Exit;
                    } else if e.id == open_item.id() {
                        let _ = std::process::Command::new("open").arg(config_dir()).spawn();
                    } else if e.id == enabled_item.id() {
                        state.enabled = enabled_item.is_checked();
                        state.apply(&paused);
                    } else if e.id == paused_item.id() {
                        state.paused = paused_item.is_checked();
                        state.apply(&paused);
                    }
                }
                _ => {}
            }
        });
    }
}

#[cfg(target_os = "macos")]
fn main() {
    mac::run();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("the tray app is macOS-only for now");
    std::process::exit(1);
}
