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

/// The pause file (`mapper-cli pause`) acts as a command to the tray. This returns the new value of
/// the menu's Paused item when the file appeared or went away since the last look, else none. The
/// menu stays the single place that holds the state, and it can still be changed by hand.
pub fn pause_file_change(last_seen: &mut bool, exists_now: bool) -> Option<bool> {
    if *last_seen == exists_now {
        return None;
    }
    *last_seen = exists_now;
    Some(exists_now)
}

/// Decides when the key listener may start again after it stopped. Every request from the page asks for a
/// start, so without this a listener that cannot start would fail, open the window and start again, for ever.
#[derive(Debug, Default)]
pub struct StartGate {
    blocked: bool,
}

/// A listener that ran at least this long was working: after a failure it may start again by itself.
const WORKED_FOR: std::time::Duration = std::time::Duration::from_secs(30);

impl StartGate {
    /// The listener stopped after `ran_for`. `ready` says whether the user map and both permissions are in place.
    pub fn stopped(&mut self, ready: bool, ran_for: std::time::Duration) {
        self.blocked = ready && ran_for < WORKED_FOR;
    }

    /// May it start now?
    pub fn may_start(&mut self, running: bool, ready: bool) -> bool {
        if !ready {
            self.blocked = false; // something changed, so the next start is worth a try
        }
        !running && ready && !self.blocked
    }
}

/// `Some(now)` when a polled value differs from the last one seen (and remembers it), else none.
pub fn changed_value<T: PartialEq + Clone>(last: &mut T, now: T) -> Option<T> {
    if *last == now {
        return None;
    }
    *last = now.clone();
    Some(now)
}

/// How long the menu bar item shows the last notice.
/// The menu bar icon: a 44x44 (22 points at 2x) black-on-transparent PNG, which macOS tints as a template.
const MENUBAR_PNG: &[u8] = include_bytes!("../../../assets/icons/menu-bar-template.png");

/// The bundled menu bar icon as 8-bit RGBA pixels with its width and height.
pub fn menubar_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(MENUBAR_PNG)).read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some((buf, info.width, info.height))
}

pub const NOTICE_SECONDS: u64 = 10;
const TITLE_CHARS: usize = 48;

/// The text next to the menu bar icon: the last notice for ten seconds, shortened to fit, then nothing.
pub fn menu_title(last: Option<(std::time::Instant, &str)>, now: std::time::Instant) -> Option<String> {
    let (at, text) = last?;
    if now.saturating_duration_since(at) >= std::time::Duration::from_secs(NOTICE_SECONDS) {
        return None;
    }
    if text.chars().count() <= TITLE_CHARS {
        return Some(text.to_string());
    }
    let short: String = text.chars().take(TITLE_CHARS - 1).collect();
    Some(format!("{short}…"))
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
    fn notice_shows_for_ten_seconds_then_clears() {
        use std::time::{Duration, Instant};
        let t0 = Instant::now();
        assert_eq!(menu_title(None, t0), None);
        assert_eq!(menu_title(Some((t0, "no binding")), t0 + Duration::from_secs(1)), Some("no binding".into()));
        assert!(menu_title(Some((t0, "no binding")), t0 + Duration::from_secs(9)).is_some());
        assert_eq!(menu_title(Some((t0, "no binding")), t0 + Duration::from_secs(10)), None);
        assert_eq!(menu_title(Some((t0, "no binding")), t0 + Duration::from_secs(60)), None);
    }

    #[test]
    fn a_long_notice_is_shortened_to_fit_the_menu_bar() {
        let t0 = std::time::Instant::now();
        let long = "x".repeat(200);
        let title = menu_title(Some((t0, &long)), t0).unwrap();
        assert!(title.chars().count() <= 48, "got {} chars", title.chars().count());
        assert!(title.ends_with('…'));
    }

    #[test]
    fn the_menu_bar_icon_is_a_black_template_image() {
        let (rgba, w, h) = menubar_rgba().expect("the bundled icon decodes");
        assert_eq!((w, h), (44, 44), "22 points at 2x");
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        let visible: Vec<&[u8]> = rgba.chunks(4).filter(|p| p[3] > 0).collect();
        assert!(visible.len() > 50, "the glyph is not empty");
        assert!(visible.iter().all(|p| p[..3] == [0, 0, 0]), "template images are black; macOS tints them");
    }

    #[test]
    fn page_html_inlines_the_style_and_script() {
        let html = page_html();
        assert!(!html.contains("/*CSS*/") && !html.contains("/*JS*/"), "placeholders are replaced");
        assert!(html.contains("window.__reply") && html.contains("--accent"));
        assert!(html.contains("window.ipc.postMessage"));
    }

    #[test]
    fn changed_value_reports_only_changes() {
        let mut last = (vec!["A".to_string()], None::<String>);
        assert_eq!(changed_value(&mut last, (vec!["A".to_string()], None)), None);
        let now = (vec!["A".to_string(), "B".to_string()], Some("B".to_string()));
        assert_eq!(changed_value(&mut last, now.clone()), Some(now.clone()));
        assert_eq!(changed_value(&mut last, now), None, "the new value is remembered");
    }

    #[test]
    fn pause_file_change_reports_only_edges() {
        let mut seen = false;
        assert_eq!(pause_file_change(&mut seen, false), None);
        assert_eq!(pause_file_change(&mut seen, true), Some(true), "`mapper-cli pause`");
        assert_eq!(pause_file_change(&mut seen, true), None, "no repeat while the file stays");
        assert_eq!(pause_file_change(&mut seen, false), Some(false), "`mapper-cli resume`");
        assert_eq!(pause_file_change(&mut seen, false), None);
    }

    #[test]
    fn a_listener_that_cannot_start_is_not_started_again_and_again() {
        use std::time::Duration;
        let mut gate = StartGate::default();
        assert!(gate.may_start(false, true));
        assert!(!gate.may_start(true, true), "one listener at a time");
        // Both permissions read as granted, yet it failed at once: trying again would only loop.
        gate.stopped(true, Duration::from_millis(5));
        assert!(!gate.may_start(false, true));
        assert!(!gate.may_start(false, true), "still blocked");
        // Turning a permission off and on again is a real change.
        assert!(!gate.may_start(false, false));
        assert!(gate.may_start(false, true));
    }

    #[test]
    fn a_listener_starts_again_after_a_permission_comes_back_or_a_failure_after_a_long_run() {
        use std::time::Duration;
        let mut gate = StartGate::default();
        gate.stopped(false, Duration::from_millis(5));
        assert!(gate.may_start(false, true), "the missing permission was granted");
        gate.stopped(true, Duration::from_secs(3600));
        assert!(gate.may_start(false, true), "it was working for an hour");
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
    use mapper_cli::setup::setup_needed;
    use mapper_cli::{config_dir, load_all, pause_file};
    use mapper_macos::hook::MacHook;
    use mapper_macos::layout::SharedLayout;
    use mapper_macos::permissions::check_permissions;
    use mapper_macos::platform::MacPlatform;
    use super::{menu_title, NOTICE_SECONDS};
    use mapper_platform::engine::Engine;
    use mapper_platform::traits::{HookDecision, InputHook};
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};
    use std::time::Instant;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
    use tao::window::{Window, WindowBuilder};
    use wry::{WebView, WebViewBuilder};
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
    use tray_icon::{Icon, TrayIconBuilder};

    enum UserEvent {
        Menu(MenuEvent),
        Fatal(String),
        /// A script to run in the page (the reply to one of its requests).
        Eval(String),
        /// The engine said something the tester should know (shown in the menu bar for a while).
        Notice(String),
        /// The pause file appeared (true) or went away (false).
        PauseFile(bool),
        /// Something may have changed the saved presets: look, and rebuild the Preset submenu if so.
        PresetsCheck,
        /// GitHub has a newer release than this app (the tag, for the menu).
        UpdateFound(String),
        /// Start the engine if the map exists and the permissions are granted (it may have just become true).
        MaybeStartEngine,
        OpenEditor,
    }

    /// Requests only the tray can answer (they need the OS); everything else goes to `AppCore`.
    fn tray_command(core: &Mutex<AppCore>, layout: &SharedLayout, proxy: &EventLoopProxy<UserEvent>, request: &str) -> String {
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
            Some("restart") => restart(),
            Some("copy_diagnostics") => {
                core.lock().expect("app core lock").layout = layout.snapshot().describe();
                let reply = core.lock().expect("app core lock").handle(r#"{"cmd":"diagnostics"}"#);
                match serde_json::from_str::<serde_json::Value>(&reply).ok().and_then(|r| r["text"].as_str().map(String::from)) {
                    Some(text) => {
                        copy_to_clipboard(&text);
                        r#"{"ok":true}"#.to_string()
                    }
                    None => r#"{"ok":false,"error":"no diagnostic text"}"#.to_string(),
                }
            }
            _ => {
                if v["cmd"] == "diagnostics" {
                    core.lock().expect("app core lock").layout = layout.snapshot().describe();
                }
                let reply = core.lock().expect("app core lock").handle(request);
                // A setup or a permission change may have made the engine startable.
                let _ = proxy.send_event(UserEvent::MaybeStartEngine);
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
        layout: &SharedLayout,
        proxy: &EventLoopProxy<UserEvent>,
    ) {
        if let Some(ui) = ui {
            ui.window.set_visible(true);
            ui.window.set_focus();
            let _ = ui.webview.evaluate_script("window.__refresh && window.__refresh()");
            return;
        }
        let window = WindowBuilder::new()
            .with_title("DAW Shortcuts Mapper")
            .with_inner_size(LogicalSize::new(780.0, 680.0))
            .build(target)
            .expect("window builds");
        let (core, proxy, layout) = (core.clone(), proxy.clone(), layout.clone());
        let webview = WebViewBuilder::new()
            .with_html(super::page_html())
            .with_ipc_handler(move |req| {
                let body = req.body();
                let id = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v["id"].as_u64()).unwrap_or(0);
                let reply = tray_command(&core, &layout, &proxy, body);
                let _ = proxy.send_event(UserEvent::Eval(format!("window.__reply({id}, {reply})")));
                let _ = proxy.send_event(UserEvent::PresetsCheck);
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

    /// The menu bar icon (a template image: macOS tints it for light and dark menu bars).
    fn icon() -> Icon {
        if let Some((rgba, w, h)) = super::menubar_rgba() {
            if let Ok(icon) = Icon::from_rgba(rgba, w, h) {
                return icon;
            }
        }
        // Fallback if the bundled image cannot be read: a plain black disc.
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

    /// Show one of the page's tray-only buttons' results: copy text to the clipboard.
    fn copy_to_clipboard(text: &str) {
        use std::io::Write;
        if let Ok(mut child) = std::process::Command::new("pbcopy").stdin(std::process::Stdio::piped()).spawn() {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    }

    /// Open the app again (a new process) and quit this one; used after permissions change.
    fn restart() -> ! {
        let exe = std::env::current_exe().unwrap_or_default();
        let path = exe.to_string_lossy().to_string();
        match path.find(".app/Contents/MacOS/") {
            Some(i) => {
                let _ = std::process::Command::new("open").args(["-n", &path[..i + 4]]).spawn();
            }
            None => {
                let _ = std::process::Command::new(&exe).spawn();
            }
        }
        std::process::exit(0);
    }

    fn engine_prerequisites_met() -> bool {
        let p = check_permissions();
        config_dir().join("usermap.json").is_file() && p.accessibility && p.input_monitoring
    }

    pub fn run() {
        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        {
            let proxy = proxy.clone();
            MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
                let _ = proxy.send_event(UserEvent::Menu(e));
            })));
        }

        // The layout snapshot (and its change observer) must be set up on the main thread.
        let layout = mapper_macos::layout_provider::install_layout_tracking();
        let paused = Arc::new(AtomicBool::new(false));
        let activity = ActivityLog::new(Some(config_dir().join("activity.log")), 50);
        let (reload_tx, reload_rx) = std::sync::mpsc::channel();
        let mut reload_rx = Some(reload_rx);
        let mut last_load_error: Option<String> = None;
        let core = Arc::new(Mutex::new(AppCore::new(
            config_dir(),
            reload_tx,
            activity.clone(),
            Box::new(|| {
                let s = check_permissions();
                (s.accessibility, s.input_monitoring)
            }),
            env!("CARGO_PKG_VERSION").to_string(),
        )));
        {
            let mut c = core.lock().expect("app core lock");
            c.macos_version = macos_version();
            // The tester's own Reaper keys fill gaps in what Reaper receives; the file is watched below.
            c.set_local_keys_path(mapper_cli::reaper_keymap_path());
            c.layout = layout.snapshot().describe();
            // Option and Shift keys are recorded by position, then named by the layout, as the engine does.
            let lookup_layout = layout.clone();
            c.set_key_lookup(Box::new(move |code| {
                let keycode = mapper_macos::keymap::ansi_keycode_for_code(code)?;
                lookup_layout.snapshot().key_for_keycode(keycode)
            }));
        }
        {
            // Notice a changed Reaper keymap within a few seconds (one `stat` when nothing changed).
            // The same beat asks the main thread to look at the saved presets (a file may have been copied in).
            let core = core.clone();
            let proxy = proxy.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(5));
                if let Ok(mut c) = core.lock() {
                    c.refresh_local_keys();
                }
                let _ = proxy.send_event(UserEvent::PresetsCheck);
            });
        }
        let mut ui: Option<Ui> = None;
        let mut engine_running = false;
        let mut engine_started = Instant::now();
        let mut gate = super::StartGate::default();
        // To stop the key listener and wait for it to release held keys before the app quits.
        let mut engine_thread: Option<(mapper_macos::hook::StopHandle, std::thread::JoinHandle<()>)> = None;

        let version_item = MenuItem::new(format!("Version {}", env!("CARGO_PKG_VERSION")), false, None);
        let enabled_item = CheckMenuItem::new("Enabled", true, true, None);
        let paused_item = CheckMenuItem::new("Paused", true, false, None);
        let edit_item = MenuItem::new("Edit shortcuts…", true, None);
        let preset_menu = Submenu::new("Preset", true);
        let open_item = MenuItem::new("Open config folder", true, None);
        let login_on = mapper_cli::launch::default_agents_dir().is_some_and(|d| mapper_cli::launch::is_enabled(&d));
        let login_item = CheckMenuItem::new("Launch at login", true, login_on, None);
        let copy_item = MenuItem::new("Copy diagnostic info", true, None);
        let feedback_item = MenuItem::new("Send feedback", true, None);
        let update_item = MenuItem::new("Check for updates", true, None);
        let check_updates_item = CheckMenuItem::new("Look for updates at launch", true, core.lock().expect("app core lock").check_updates(), None);
        let quit_item = MenuItem::new("Quit", true, None);
        let menu = Menu::new();
        menu.append_items(&[
            &enabled_item,
            &paused_item,
            &PredefinedMenuItem::separator(),
            &edit_item,
            &preset_menu,
            &open_item,
            &login_item,
            &PredefinedMenuItem::separator(),
            &copy_item,
            &feedback_item,
            &update_item,
            &check_updates_item,
            &version_item,
            &PredefinedMenuItem::separator(),
            &quit_item,
        ])
        .expect("menu builds");
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon_templated(icon())
            .with_tooltip("DAW Shortcuts Mapper")
            .build()
            .expect("tray icon builds (must run on the main thread)");

        // The menu bar while the editor window is in front. Without an Edit menu, Cmd+V, Cmd+C and Cmd+A
        // do nothing in the search box and the name fields. (The tray menu above is separate.)
        {
            let app_menu = Menu::new();
            let app_sub = Submenu::new("DAW Shortcuts Mapper", true);
            let edit_sub = Submenu::new("Edit", true);
            let _ = app_sub.append(&PredefinedMenuItem::close_window(None));
            let _ = edit_sub.append_items(&[
                &PredefinedMenuItem::undo(None),
                &PredefinedMenuItem::redo(None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::cut(None),
                &PredefinedMenuItem::copy(None),
                &PredefinedMenuItem::paste(None),
                &PredefinedMenuItem::select_all(None),
            ]);
            let _ = app_menu.append_items(&[&app_sub, &edit_sub]);
            app_menu.init_for_nsapp();
            std::mem::forget(app_menu); // it lives as long as the app
        }

        let mut state = TrayState::new();
        if core.lock().expect("app core lock").check_updates() {
            // One request to GitHub a few seconds after launch, off the main thread. Silent when it fails.
            let proxy = proxy.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(5));
                let found = mapper_cli::update::newer_release(env!("CARGO_PKG_VERSION"), mapper_cli::update::fetch_latest());
                if let Some(release) = found {
                    let _ = proxy.send_event(UserEvent::UpdateFound(release.tag));
                }
            });
        }
        // The Preset submenu: one check item per saved preset, rebuilt when the list or the active one changes.
        let mut preset_items: Vec<(CheckMenuItem, String)> = Vec::new();
        let mut last_presets: (Vec<String>, Option<String>) = core.lock().expect("app core lock").preset_names();
        let rebuild_presets = |menu: &Submenu, items: &mut Vec<(CheckMenuItem, String)>, now: &(Vec<String>, Option<String>)| {
            while menu.remove_at(0).is_some() {}
            items.clear();
            if now.0.is_empty() {
                let _ = menu.append(&MenuItem::new("No saved presets", false, None));
            }
            for name in &now.0 {
                let item = CheckMenuItem::new(name, true, now.1.as_deref() == Some(name.as_str()), None);
                let _ = menu.append(&item);
                items.push((item, name.clone()));
            }
        };
        rebuild_presets(&preset_menu, &mut preset_items, &last_presets);
        let mut last_notice: Option<(Instant, String)> = None;
        let mut shown_title: Option<String> = None;
        // At launch: start the engine if everything is in place, and open the setup page if not.
        let _ = proxy.send_event(UserEvent::MaybeStartEngine);
        {
            let p = check_permissions();
            if setup_needed(config_dir().join("usermap.json").is_file(), p.accessibility, p.input_monitoring).is_some() {
                let _ = proxy.send_event(UserEvent::OpenEditor);
            }
        }

        {
            // `mapper-cli pause` and `resume` work through a file; look at it four times a second.
            let proxy = proxy.clone();
            std::thread::spawn(move || {
                let mut seen = false;
                loop {
                    if let Some(on) = super::pause_file_change(&mut seen, pause_file().exists()) {
                        let _ = proxy.send_event(UserEvent::PauseFile(on));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            });
        }

        event_loop.run(move |event, target, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(UserEvent::Fatal(msg)) => {
                    // The event tap stopped (usually a missing permission). Keep the app alive and say so.
                    engine_running = false;
                    engine_thread = None;
                    gate.stopped(engine_prerequisites_met(), engine_started.elapsed());
                    activity.push(&format!("The key listener stopped: {msg}"));
                    last_notice = Some((Instant::now(), "Key listener stopped: see Activity".to_string()));
                    // The old engine took its channel with it: make a new one so a later start works,
                    // and tell the page, which shows the reason with a Restart button.
                    let (tx, rx) = std::sync::mpsc::channel();
                    reload_rx = Some(rx);
                    {
                        let mut c = core.lock().expect("app core lock");
                        c.set_reload_sender(tx);
                        c.set_engine_error(Some(msg));
                    }
                    open_window(&mut ui, target, &core, &layout, &proxy);
                    // An open window keeps its old state: make it ask again so the banner shows.
                    let _ = proxy.send_event(UserEvent::Eval("window.__refresh && window.__refresh()".to_string()));
                }
                Event::UserEvent(UserEvent::Notice(msg)) => {
                    activity.push(&msg);
                    last_notice = Some((Instant::now(), msg));
                }
                Event::UserEvent(UserEvent::PauseFile(on)) => {
                    paused_item.set_checked(on);
                    state.paused = on;
                    state.apply(&paused);
                    activity.push(if on { "Paused by `mapper-cli pause`." } else { "Resumed by `mapper-cli resume`." });
                }
                Event::UserEvent(UserEvent::UpdateFound(tag)) => {
                    update_item.set_text(format!("Update available: {tag}"));
                    activity.push(&format!("A newer release is available: {tag}. Choose \"Update available\" in the menu to open the download page."));
                    last_notice = Some((Instant::now(), format!("Update available: {tag}")));
                }
                Event::UserEvent(UserEvent::PresetsCheck) => {
                    let now = core.lock().expect("app core lock").preset_names();
                    if let Some(now) = super::changed_value(&mut last_presets, now) {
                        rebuild_presets(&preset_menu, &mut preset_items, &now);
                    }
                }
                Event::UserEvent(UserEvent::OpenEditor) => open_window(&mut ui, target, &core, &layout, &proxy),
                Event::UserEvent(UserEvent::MaybeStartEngine) => {
                    if gate.may_start(engine_running, engine_prerequisites_met()) {
                        let usermap = config_dir().join("usermap.json");
                        match load_all(&usermap, None) {
                            Ok(loaded) => {
                                last_load_error = None;
                                if let Some(rx) = reload_rx.take() {
                                    engine_running = true;
                                    engine_started = Instant::now();
                                    core.lock().expect("app core lock").set_engine_error(None);
                                    let (layout, paused, proxy2) = (layout.clone(), paused.clone(), proxy.clone());
                                    let (notice_proxy, core2) = (proxy.clone(), core.clone());
                                    let hook = MacHook::new(layout.clone());
                                    let stop = hook.stop_handle();
                                    let handle = std::thread::spawn(move || {
                                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                            let mut engine =
                                                Engine::new(loaded.resolver, MacPlatform::new(layout.clone()), loaded.app_to_daw, paused)
                                                    .with_no_shift_fallback(loaded.no_shift_fallback);
                                            engine.set_reload_receiver(rx);
                                            core2.lock().expect("app core lock").last_daw = engine.last_daw_handle();
                                            // No file work on this thread: the main thread logs the notice.
                                            engine.set_notice_handler(Box::new(move |m| {
                                                let _ = notice_proxy.send_event(UserEvent::Notice(m.to_string()));
                                            }));
                                            let mut hook = hook;
                                            let result = hook.run(&mut |event| {
                                                // A panic must not unwind into the system callback (that aborts the
                                                // app with a key held down). Release the keys, let the key through.
                                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.handle_event(event)))
                                                    .unwrap_or_else(|_| {
                                                        eprintln!("the key handler panicked; releasing held keys");
                                                        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.release_held()));
                                                        HookDecision::Pass
                                                    })
                                            });
                                            // The hook stopped for any reason: no key-up can reach us now.
                                            engine.release_held();
                                            result
                                        }));
                                        let reason = match result {
                                            Ok(Ok(())) => "the key listener ended unexpectedly".to_string(),
                                            Ok(Err(e)) => e.to_string(),
                                            Err(_) => "the key listener crashed".to_string(),
                                        };
                                        let _ = proxy2.send_event(UserEvent::Fatal(reason));
                                    });
                                    engine_thread = Some((stop, handle));
                                }
                            }
                            Err(e) => {
                                // Said once, not on every request the page makes.
                                let text = format!("Could not load your shortcuts: {e:#}");
                                if last_load_error.as_deref() != Some(text.as_str()) {
                                    activity.push(&text);
                                    last_notice = Some((Instant::now(), "Your shortcuts file has a problem: see Activity".to_string()));
                                    last_load_error = Some(text);
                                }
                            }
                        }
                    }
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
                        open_window(&mut ui, target, &core, &layout, &proxy);
                    } else if e.id == quit_item.id() {
                        // Let the listener release any key it holds down before the process ends.
                        if let Some((stop, handle)) = engine_thread.take() {
                            stop.stop();
                            let deadline = Instant::now() + std::time::Duration::from_secs(2);
                            while !handle.is_finished() && Instant::now() < deadline {
                                std::thread::sleep(std::time::Duration::from_millis(10));
                            }
                        }
                        *control_flow = ControlFlow::Exit;
                    } else if let Some((_, name)) = preset_items.iter().find(|(item, _)| e.id == *item.id()) {
                        let request = serde_json::json!({"cmd": "switch_preset", "name": name}).to_string();
                        let reply: serde_json::Value =
                            serde_json::from_str(&core.lock().expect("app core lock").handle(&request)).unwrap_or_default();
                        if reply["ok"] != true {
                            let why = if reply["needs_discard"] == true {
                                "your current keys are not saved as a preset: open the editor and save them first".to_string()
                            } else {
                                reply["error"].as_str().unwrap_or("unknown error").to_string()
                            };
                            activity.push(&format!("Could not switch to the preset \"{name}\": {why}."));
                            last_notice = Some((Instant::now(), "Could not switch preset: see Activity".to_string()));
                        } else {
                            activity.push(&format!("Switched to the preset \"{name}\"."));
                        }
                        // The check marks follow the real state, and an open window shows the new keys.
                        let _ = proxy.send_event(UserEvent::PresetsCheck);
                        let _ = proxy.send_event(UserEvent::Eval("window.__refresh && window.__refresh()".to_string()));
                    } else if e.id == check_updates_item.id() {
                        let request = serde_json::json!({"cmd": "set_setting", "key": "check_updates", "value": check_updates_item.is_checked()});
                        core.lock().expect("app core lock").handle(&request.to_string());
                    } else if e.id == login_item.id() {
                        let want = login_item.is_checked();
                        let done = match mapper_cli::launch::default_agents_dir() {
                            Some(dir) if want => std::env::current_exe()
                                .map_err(|e| e.to_string())
                                .and_then(|exe| mapper_cli::launch::enable(&dir, &exe)),
                            Some(dir) => mapper_cli::launch::disable(&dir),
                            None => Err("the home folder is not known".to_string()),
                        };
                        match done {
                            Ok(()) => activity.push(if want { "The app will start at login." } else { "The app will not start at login." }),
                            Err(e) => {
                                login_item.set_checked(!want);
                                activity.push(&format!("Could not change Launch at login: {e}."));
                                last_notice = Some((Instant::now(), "Could not change Launch at login: see Activity".to_string()));
                            }
                        }
                    } else if e.id == open_item.id() {
                        let _ = std::process::Command::new("open").arg(config_dir()).spawn();
                    } else if e.id == copy_item.id() {
                        if tray_command(&core, &layout, &proxy, r#"{"cmd":"copy_diagnostics"}"#).contains("\"ok\":true") {
                            activity.push("Diagnostic information copied to the clipboard.");
                        }
                    } else if e.id == feedback_item.id() {
                        tray_command(&core, &layout, &proxy, r#"{"cmd":"open_url","which":"feedback"}"#);
                    } else if e.id == update_item.id() {
                        tray_command(&core, &layout, &proxy, r#"{"cmd":"open_url","which":"releases"}"#);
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
            // The menu bar item shows the last notice for ten seconds.
            let now = Instant::now();
            let title = menu_title(last_notice.as_ref().map(|(t, m)| (*t, m.as_str())), now);
            if title != shown_title {
                tray.set_title(title.as_deref());
                shown_title = title;
            }
            if let Some((t, _)) = &last_notice {
                let end = *t + std::time::Duration::from_secs(NOTICE_SECONDS);
                if now < end && *control_flow != ControlFlow::Exit {
                    *control_flow = ControlFlow::WaitUntil(end);
                }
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
