use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use mapper_cli::{config_dir, export_reaper_for, load_all, pause_file, validate_file};
use mapper_core::actions::ActionVocab;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "mapper-cli", about = "One personal shortcut set across every DAW")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check a preset, user map or action vocabulary file against its schema.
    Validate { file: PathBuf },
    /// Print every action id.
    ListActions,
    /// Run the key remapper (needs Accessibility and Input Monitoring on macOS).
    Run {
        /// User map JSON (default: <config dir>/usermap.json).
        #[arg(long)]
        usermap: Option<PathBuf>,
        /// Directory of preset overrides: <dir>/<name>/<platform>.json.
        #[arg(long)]
        presets: Option<PathBuf>,
    },
    /// Show which physical key types each printable key on the active keyboard layout.
    Layout,
    /// Write a DAW's native keymap file for your shortcuts, so the DAW works without the remapper.
    Export {
        #[command(subcommand)]
        daw: ExportTarget,
    },
    /// Pause a running remapper.
    Pause,
    /// Resume a paused remapper.
    Resume,
}

#[derive(Subcommand)]
enum ExportTarget {
    /// REAPER: writes a .ReaperKeyMap you import via Actions > Show action list > Key map > Import.
    Reaper {
        /// User map JSON (default: <config dir>/usermap.json).
        #[arg(long)]
        usermap: Option<PathBuf>,
        /// Directory of preset overrides: <dir>/<name>/<platform>.json.
        #[arg(long)]
        presets: Option<PathBuf>,
        /// Where to write the keymap file.
        #[arg(long)]
        out: PathBuf,
        /// List every action that was left out of the file.
        #[arg(long)]
        verbose: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Validate { file } => {
            println!("{}", validate_file(&file)?);
            Ok(())
        }
        Command::ListActions => {
            for a in ActionVocab::bundled().all() {
                println!("{}", a.id);
            }
            Ok(())
        }
        Command::Pause => {
            std::fs::create_dir_all(config_dir())?;
            std::fs::write(pause_file(), b"").context("cannot write pause file")?;
            println!("paused");
            Ok(())
        }
        Command::Resume => {
            match std::fs::remove_file(pause_file()) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e).context("cannot remove pause file"),
            }
            println!("resumed");
            Ok(())
        }
        Command::Export { daw: ExportTarget::Reaper { usermap, presets, out, verbose } } => {
            let usermap = usermap.unwrap_or_else(|| config_dir().join("usermap.json"));
            let export = export_reaper_for(&usermap, presets.as_deref())?;
            std::fs::write(&out, &export.text).with_context(|| format!("cannot write {}", out.display()))?;
            println!("wrote {} ({} lines)", out.display(), export.text.lines().count());
            if verbose {
                for (action, why) in &export.skipped {
                    eprintln!("skipped {action}: {why}");
                }
            } else if !export.skipped.is_empty() {
                eprintln!(
                    "skipped {} action(s) with no REAPER equivalent or only a view-scoped key (use --verbose to list them)",
                    export.skipped.len()
                );
            }
            Ok(())
        }
        Command::Layout => print_layout(),
        Command::Run { usermap, presets } => run_remapper(usermap, presets),
    }
}

#[cfg(target_os = "macos")]
fn run_remapper(usermap: Option<PathBuf>, presets: Option<PathBuf>) -> Result<()> {
    use mapper_macos::hook::MacHook;
    use mapper_macos::platform::MacPlatform;
    use mapper_platform::engine::Engine;
    use mapper_platform::traits::InputHook;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let usermap = usermap.unwrap_or_else(|| config_dir().join("usermap.json"));
    let loaded = load_all(&usermap, presets.as_deref())?;
    let paused = Arc::new(AtomicBool::new(pause_file().exists()));
    {
        // The pause/resume commands communicate through a file; poll it.
        let paused = paused.clone();
        std::thread::spawn(move || loop {
            paused.store(pause_file().exists(), Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(250));
        });
    }
    eprintln!("shortcut-mapper running with `{}`. Press Ctrl-C to quit.", loaded.name);
    // TIS (keyboard layout) calls are main-thread only; this is the main thread.
    let layout = mapper_macos::layout_provider::install_layout_tracking();
    let mut engine = Engine::new(loaded.resolver, MacPlatform::new(layout.clone()), loaded.app_to_daw, paused)
        .with_no_shift_fallback(loaded.no_shift_fallback);
    MacHook::new(layout).run(&mut |event| engine.handle_event(event))?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn run_remapper(_usermap: Option<PathBuf>, _presets: Option<PathBuf>) -> Result<()> {
    anyhow::bail!("this platform is not supported yet (macOS only for the prototype)")
}

#[cfg(target_os = "macos")]
fn print_layout() -> Result<()> {
    use mapper_core::key::Key;
    let layout = mapper_macos::layout_provider::current_layout();
    for &key in Key::ALL {
        if mapper_macos::keymap::physical_keycode(key).is_some() {
            continue; // non-printing keys do not depend on the layout
        }
        match layout.keycode_for(key) {
            Some((code, false)) => println!("{:<14} 0x{code:02x}", key.name()),
            Some((code, true)) => println!("{:<14} 0x{code:02x}  +shift", key.name()),
            None => println!("{:<14} unavailable", key.name()),
        }
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn print_layout() -> Result<()> {
    anyhow::bail!("this platform is not supported yet (macOS only for the prototype)")
}
