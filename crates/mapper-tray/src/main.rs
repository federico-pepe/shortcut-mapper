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

/// The window's page: the HTML with the stylesheet and script inlined.
pub fn page_html() -> String {
    include_str!("../ui/index.html")
        .replace("/*CSS*/", include_str!("../ui/style.css"))
        .replace("/*JS*/", include_str!("../ui/app.js"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_html_inlines_the_style_and_script() {
        let html = page_html();
        assert!(!html.contains("/*CSS*/") && !html.contains("/*JS*/"), "placeholders are replaced");
        assert!(html.contains("window.__reply") && html.contains("--accent"));
        assert!(html.contains("window.ipc.postMessage"));
    }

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
    use mapper_cli::activity::ActivityLog;
    use mapper_cli::app::AppCore;
    use mapper_cli::{config_dir, load_all};
    use mapper_macos::hook::MacHook;
    use mapper_macos::permissions::check_permissions;
    use mapper_macos::platform::MacPlatform;
    use mapper_platform::engine::Engine;
    use mapper_platform::traits::InputHook;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
    use tao::window::{Window, WindowBuilder};
    use wry::{WebView, WebViewBuilder};
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, TrayIconBuilder};

    enum UserEvent {
        Menu(MenuEvent),
        Fatal(String),
        /// A script to run in the page (the reply to one of its requests).
        Eval(String),
    }

    /// Requests only the tray can answer (they need the OS); everything else goes to `AppCore`.
    fn tray_command(core: &Mutex<AppCore>, request: &str) -> String {
        let v: serde_json::Value = serde_json::from_str(request).unwrap_or(serde_json::Value::Null);
        match v["cmd"].as_str() {
            Some("open_settings") => {
                let pane = match v["pane"].as_str() {
                    Some("accessibility") => "Privacy_Accessibility",
                    Some("input_monitoring") => "Privacy_ListenEvent",
                    _ => return r#"{"ok":false,"error":"unknown settings pane"}"#.to_string(),
                };
                let url = format!("x-apple.systempreferences:com.apple.preference.security?{pane}");
                let _ = std::process::Command::new("open").arg(url).spawn();
                r#"{"ok":true}"#.to_string()
            }
            _ => {
                let reply = core.lock().expect("app core lock").handle(request);
                // The page asks for a link to be opened; only the two known links ever come back.
                if v["cmd"] == "open_url" {
                    if let Some(url) = serde_json::from_str::<serde_json::Value>(&reply).ok().and_then(|r| r["url"].as_str().map(String::from)) {
                        let _ = std::process::Command::new("open").arg(url).spawn();
                    }
                }
                reply
            }
        }
    }

    struct Ui {
        window: Window,
        webview: WebView,
    }

    fn open_window(
        ui: &mut Option<Ui>,
        target: &tao::event_loop::EventLoopWindowTarget<UserEvent>,
        core: &Arc<Mutex<AppCore>>,
        proxy: &EventLoopProxy<UserEvent>,
    ) {
        if let Some(ui) = ui {
            ui.window.set_visible(true);
            ui.window.set_focus();
            let _ = ui.webview.evaluate_script("window.__refresh && window.__refresh()");
            return;
        }
        let window = WindowBuilder::new()
            .with_title("DAW Shortcut Mapper")
            .with_inner_size(LogicalSize::new(780.0, 680.0))
            .build(target)
            .expect("window builds");
        let (core, proxy) = (core.clone(), proxy.clone());
        let webview = WebViewBuilder::new()
            .with_html(super::page_html())
            .with_ipc_handler(move |req| {
                let body = req.body();
                let id = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v["id"].as_u64()).unwrap_or(0);
                let reply = tray_command(&core, body);
                let _ = proxy.send_event(UserEvent::Eval(format!("window.__reply({id}, {reply})")));
            })
            .build(&window)
            .expect("web view builds");
        window.set_focus();
        *ui = Some(Ui { window, webview });
    }

    fn macos_version() -> String {
        std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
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
        let activity = ActivityLog::new(Some(config_dir().join("activity.log")), 50);
        let (reload_tx, reload_rx) = std::sync::mpsc::channel();
        {
            // The remapper runs on its own thread with its own CFRunLoop.
            let paused = paused.clone();
            let layout = layout.clone();
            let proxy = event_loop.create_proxy();
            let notices = activity.handler();
            std::thread::spawn(move || {
                let mut engine = Engine::new(loaded.resolver, MacPlatform::new(layout.clone()), loaded.app_to_daw, paused);
                engine.set_notice_handler(notices);
                let _ = reload_tx.send(engine.reload_sender());
                if let Err(e) = MacHook::new(layout).run(&mut |input| engine.handle(input)) {
                    let _ = proxy.send_event(UserEvent::Fatal(e.to_string()));
                }
            });
        }
        let engine_reload = reload_rx.recv().expect("the engine thread starts");
        let core = Arc::new(Mutex::new(AppCore::new(
            config_dir(),
            engine_reload,
            activity.clone(),
            Box::new(|| {
                let s = check_permissions();
                (s.accessibility, s.input_monitoring)
            }),
            env!("CARGO_PKG_VERSION").to_string(),
        )));
        core.lock().expect("app core lock").macos_version = macos_version();
        let proxy = event_loop.create_proxy();
        let mut ui: Option<Ui> = None;

        let enabled_item = CheckMenuItem::new("Enabled", true, true, None);
        let paused_item = CheckMenuItem::new("Paused", true, false, None);
        let edit_item = MenuItem::new("Edit shortcuts…", true, None);
        let open_item = MenuItem::new("Open config folder", true, None);
        let quit_item = MenuItem::new("Quit", true, None);
        let menu = Menu::new();
        menu.append_items(&[&enabled_item, &paused_item, &PredefinedMenuItem::separator(), &edit_item, &open_item, &quit_item])
            .expect("menu builds");
        let _tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon_templated(icon())
            .with_tooltip("Shortcut Mapper")
            .build()
            .expect("tray icon builds (must run on the main thread)");

        let mut state = TrayState::new();
        event_loop.run(move |event, target, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(UserEvent::Fatal(msg)) => {
                    eprintln!("error: {msg}");
                    *control_flow = ControlFlow::Exit;
                }
                Event::UserEvent(UserEvent::Eval(script)) => {
                    if let Some(ui) = &ui {
                        let _ = ui.webview.evaluate_script(&script);
                    }
                }
                Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                    // Closing the window only hides it; the app keeps running in the menu bar.
                    if let Some(ui) = &ui {
                        ui.window.set_visible(false);
                    }
                }
                Event::UserEvent(UserEvent::Menu(e)) => {
                    if e.id == edit_item.id() {
                        open_window(&mut ui, target, &core, &proxy);
                    } else if e.id == quit_item.id() {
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
