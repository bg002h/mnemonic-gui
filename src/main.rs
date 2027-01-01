//! mnemonic-gui — binary entry. Thin wrapper over `mnemonic_gui` library.
//!
//! Phase 4 wires tracing init + `--debug` flag. v0.1.1 wires the eframe
//! loop + a minimal interactive form (bundle subcommand as the canonical
//! demo). Tab-strip + per-subcommand wiring follows the Phase 6 R1 I-3
//! fold's data-layer foundation.
//!
//! P0 spike of the `gui_example_tutorial` cycle (SPEC §3.1(a)): the whole
//! application shell (`MnemonicGuiApp` — struct + impls + helpers) moved
//! VERBATIM into the gui-gated library module [`mnemonic_gui::app_window`]
//! so the tutorial harness can drive the real window headlessly. This file
//! is now only `fn main()` + the eframe bootstrap + tracing init.

use std::process::ExitCode;

use clap::Parser;
use eframe::egui;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::persistence;

/// The GUI's own exit statuses (`SPEC_constellation_exit_codes.md` rev 5,
/// R12): 0, 64, 32 (cannot start) or 101, plus the deliberate 130 when a
/// clean shutdown after a signal does not finish in time
/// (`app_window.rs`). The codes the CLIs it runs exit with are decoded in the
/// output panel, not here.
const EXIT_LEGEND: &str = "Exit status: 0 = closed normally. 32 = cannot start (no display, \
graphics initialisation failed). 64 = bad command line. 101 = internal error. 130 = \
stopped by a signal and the clean shutdown did not finish.";

/// Cross-platform GUI overlay for the m-format constellation CLIs.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None, after_help = EXIT_LEGEND)]
struct Cli {
    /// Enable debug-level tracing output to stderr (default: WARN).
    /// `RUST_LOG=<filter>` env var overrides this when set.
    #[arg(long)]
    debug: bool,
    /// Open the task chooser. Current forms remain available after ending a job.
    #[arg(long)]
    tasks: bool,
}

fn protect_or_warn(protect: impl FnOnce() -> std::io::Result<()>, mut log: impl std::io::Write) {
    if let Err(e) = protect() {
        let _ = writeln!(log, "mnemonic-gui: could not protect GUI memory from crash dumps: {e}");
    }
}

/// `WAYLAND_DEBUG` makes libwayland write every message to stderr, each key
/// pressed among them, so it is taken away before the window connects.
fn silence_wayland_log() {
    std::env::remove_var("WAYLAND_DEBUG");
}

#[test]
fn wayland_debug_writes_no_typed_key() {
    std::env::set_var("WAYLAND_DEBUG", "1");
    silence_wayland_log();
    assert_eq!(std::env::var_os("WAYLAND_DEBUG"), None);
}

fn main() -> ExitCode {
    // First of all: no thread and no Wayland connection exists yet.
    silence_wayland_log();
    // Exit-code spec R12: a bad command line is 64 (clap's own 2 is a bit
    // under the constellation's scheme); `--help` / `--version` stay 0.
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // R8: `--help`/`--version` whose stdout cannot be written (a full
            // disk, a closed stdout) is an IO failure, 32; EPIPE (the reader
            // went away) keeps the code. A usage error stays 64 whether or
            // not its message reached stderr.
            let printed = e.print();
            let io_failed = printed.is_err_and(|err| err.kind() != std::io::ErrorKind::BrokenPipe);
            return ExitCode::from(if e.exit_code() != 0 {
                mnemonic_gui::exit_code::USAGE
            } else if io_failed {
                mnemonic_gui::exit_code::IO
            } else {
                mnemonic_gui::exit_code::OK
            });
        }
    };
    // Before any thread, window or saved form: it may start the program again.
    mnemonic_gui::no_swap::start_without_swap();
    // Before any saved form or secret input is read. A failure only warns:
    // the GUI is still usable, so it never exits for this (the ruling).
    protect_or_warn(mnemonic_gui::platform::protect_process_memory, std::io::stderr());
    init_tracing(cli.debug);
    tracing::debug!(target: "mnemonic_gui::main", "tracing initialized");

    // v0.35.0 Phase-8 wiring (SPEC Decision 1): resolve the state path
    // ONCE here and load BEFORE run_native — window geometry can only be
    // applied via the ViewportBuilder (post-hoc ViewportCommand resize
    // flickers). The resolved path (not a re-resolution) travels into the
    // app so load and save can never diverge; `None` → never persist.
    // Tasks never load or replace a legacy draft, even if the user later
    // switches to the tab chooser in this window.
    let state_path = if cli.tasks {
        None
    } else {
        persistence::default_state_path()
    };
    let loaded_state = state_path.as_deref().and_then(persistence::load);
    let window_size = loaded_state
        .as_ref()
        .and_then(|s| s.window_size)
        .unwrap_or([920.0, 720.0]);
    let mut viewport = egui::ViewportBuilder::default()
        .with_min_inner_size([680.0, 540.0])
        .with_inner_size(window_size)
        .with_title("mnemonic-gui");
    // Wayland: outer position is compositor-private, so persisted
    // window_position stays None there and with_position is a no-op.
    if let Some(pos) = loaded_state.as_ref().and_then(|s| s.window_position) {
        viewport = viewport.with_position(pos);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let run = eframe::run_native(
        "mnemonic-gui",
        native_options,
        Box::new(move |cc| {
            let mut app = MnemonicGuiApp::new(cc, loaded_state, state_path);
            if cli.tasks {
                app.open_tasks();
            }
            Ok(Box::new(app))
        }),
    );
    match run {
        Ok(()) => ExitCode::SUCCESS,
        // R12: the window could not open (no display, graphics init failed):
        // 32, "cannot start", not Rust's generic 1.
        Err(e) => {
            eprintln!("mnemonic-gui: cannot start: {e}");
            ExitCode::from(mnemonic_gui::exit_code::IO)
        }
    }
}

fn init_tracing(debug_flag: bool) {
    // Default filter suppresses noisy wgpu swap-chain warnings that
    // occur during idle 1 Hz keepalive repaints. RUST_LOG env-var
    // overrides everything.
    let default_filter = if debug_flag {
        "debug"
    } else {
        "warn,wgpu_hal=error,wgpu_core=error,egui_wgpu=error,naga=error"
    };
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(default_filter));
    let _ = log_to(std::io::stderr, filter).try_init();
}

/// The log, never at trace level, whatever `RUST_LOG` says: there `egui_winit`
/// writes every key typed, those of a passphrase too.
fn log_to<W>(out: W, filter: EnvFilter) -> impl SubscriberInitExt + tracing::Subscriber
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(out)
        .finish()
        .with(LevelFilter::DEBUG)
}

#[test]
fn no_setting_writes_the_keys_typed_to_the_log() {
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Default)]
    struct Out(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for Out {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    for setting in ["trace", "egui_winit=trace"] {
        let out = Out::default();
        let to = out.clone();
        tracing::subscriber::with_default(log_to(move || to.clone(), EnvFilter::new(setting)), || {
            tracing::trace!(target: "egui_winit", "logical Character(\"c\")");
            tracing::warn!(target: "egui_winit", "a warning");
        });
        let log = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
        assert!(log.contains("a warning"), "{setting}: {log}");
        assert!(!log.contains("logical"), "{setting}: {log}");
    }
}

#[test]
fn protection_failure_warns_and_returns() {
    let mut log = Vec::new();
    protect_or_warn(|| Ok(()), &mut log);
    assert!(log.is_empty());
    protect_or_warn(|| Err(std::io::ErrorKind::PermissionDenied.into()), &mut log);
    assert!(String::from_utf8(log).unwrap().contains("could not protect GUI memory"));
}

#[test]
fn task_switch_is_explicit() {
    assert!(!Cli::try_parse_from(["mnemonic-gui"]).unwrap().tasks);
    let both = Cli::try_parse_from(["mnemonic-gui", "--debug", "--tasks"]).unwrap();
    assert!(both.tasks && both.debug);
    assert!(Cli::try_parse_from(["mnemonic-gui", "--tasks", "record"]).is_err());
}
