//! The real application shell, lifted out of the binary (P0 spike of the
//! `gui_example_tutorial` cycle — SPEC §3.1(a), recon A §5).
//!
//! PURE RELOCATION of `MnemonicGuiApp` (struct, impls, `render_exit_badge`,
//! `spawn_and_capture`, `AUTOSAVE_INTERVAL`) from `src/main.rs` into this
//! `#[cfg(feature = "gui")]` library module so integration tests can drive
//! the REAL window (panels, subcommand combo, output pane) under
//! `egui_kittest`. Three seams, zero behavior change:
//!
//! 1. **Constructor split** — [`MnemonicGuiApp::new_headless`] is the pure
//!    field-init half (injectable [`AppState`]; no OS side-effects). The
//!    production [`MnemonicGuiApp::new`] is now a thin wrapper: the three
//!    `cc`-dependent OS effects (window-capture protection, keepalive
//!    thread, signal handlers) + `AppState::detect_all()` — in today's
//!    execution order — then `new_headless`.
//! 2. **`ui()` extraction** — [`MnemonicGuiApp::ui`] is the former
//!    `update()` body VERBATIM (it was already `eframe::Frame`-free, the
//!    `_frame` param unused); `impl eframe::App::update` reduces to
//!    `self.ui(ctx)`.
//! 3. **Field visibility** — the handful of fields the tutorial harness
//!    reads/seeds are `pub`; the rest stay private. Visibility is not
//!    behavior; the shipped binary is byte-identical in behavior.

use eframe::egui;

use crate::app::{AppState, CliTab};
use crate::form::invocation::{
    assemble_argv_with_secret_mask, render_copy_command_masked, ShellFlavor,
};
use crate::form::slot_editor::{SlotState, SlotSubkey};
use crate::form::widget;
use crate::help::url as help_url;
use crate::one_click_view::{self, OneClick};
use crate::path_detect::Detected;
use crate::persistence::{self, PersistedState};
use crate::runner::{self, PendingConfirm};
use crate::schema::{self, FlagValue, FormState};
use crate::secrets;
use std::collections::BTreeMap;
use std::path::PathBuf;

// cycle-15 Lane G: `PendingConfirm` was promoted from a bare tuple here to a
// `Zeroize + Drop` struct in the `runner` lib module (so the app-level holder
// scrubs whole on drop). Imported below.

/// Under the exit line when "show stderr" is off and the program wrote there.
const HIDDEN_STDERR_NOTE: &str =
    "The program also wrote warnings or errors: tick \"show stderr\" to read them.";

/// Top-level egui app. Holds AppState (per-CLI detect results + active
/// tab), per-(cli, subcommand) FormState, and the captured last-run
/// stdout/stderr/argv. Output panel toggles per SPEC §B.10.
pub struct MnemonicGuiApp {
    tasks: Option<crate::tasks::Desk>,
    pub app_state: AppState,
    /// Active subcommand per tab. Keys are CliTab; values are subcommand
    /// names from the per-tab schema.
    pub active_subcommand: BTreeMap<CliTab, String>,
    /// FormState per "cli:subcommand" key. Phase 8 persists this.
    pub form_state: BTreeMap<String, FormState>,
    /// The one network choice of the mr tab (`PersistedState::mr_network`).
    mr_network: String,
    pub last_run: Option<runner::RunResult>,
    pub last_run_error: Option<String>,
    /// The form's plan when the shown result was made. It holds the form's
    /// secrets, so that another passphrase is seen as a change, and goes with
    /// the result (promise hunt 2026-12-24 F3).
    result_of: Option<PendingConfirm>,
    /// A result was removed because the form changed or a run was cancelled.
    result_removed: bool,
    show_cmdline: bool,
    show_stdout: bool,
    show_stderr: bool,
    /// Reveal the masked secret output of the last run (spec §4.2). Never
    /// persisted; cleared by every new run.
    reveal_output: bool,
    /// A Copy of masked output waiting on its bearer warning: the text
    /// (zeroized on drop) of the pane it would copy.
    copy_warn: Option<zeroize::Zeroizing<String>>,
    /// How the window was divided last frame.
    heights: Heights,
    /// The result area's height once the holder dragged its divider.
    result_height: Option<f32>,
    /// Counts results, so that each one starts at its top.
    result_no: u64,
    /// Run-confirm modal state. `None` = no modal; `Some(PendingConfirm {
    /// plan })` = pending: the planned invocation (DESIGN secret channels
    /// §A4.2 — argv, env, stdin, pipe payloads, per-binding provenance),
    /// including the tree-mode `--spec -` stdin. cycle-15 Lane G: the payload
    /// is the `Zeroize + Drop` `runner::PendingConfirm` struct so the held
    /// secrets scrub on drop.
    pending_confirm_argv: Option<PendingConfirm>,
    /// The form the pending confirm was taken on, and that form's load
    /// activity then. The confirm is dropped when a load starts or applies
    /// there, or when the form's plan changes (whole-diff review I1).
    pending_confirm_origin: Option<ConfirmOrigin>,
    /// The "Replace?" questions of the Run in flight (Brian 2026-11-23 Q4):
    /// asked before the secret-bearing confirm, then the run. The plan rides
    /// in a `PendingConfirm` so its secrets scrub on drop.
    pending_replace: Option<PendingReplace>,
    /// A Run stopped because its program never replaces the file.
    stopped_run: Option<StoppedRun>,
    /// The Run that Replace gave `--replace`.
    replace_grant: Option<ReplaceGrant>,
    /// The form whose confirm a load closed: it shows
    /// `secret_file::CONFIRM_CLOSED_NOTE` until Run is pressed again or the
    /// form is left.
    confirm_closed_by_load: Option<(&'static str, &'static str)>,
    /// v0.40.0 (Item 3) — set when a secret widget reported an over-threshold
    /// paste this frame (via the `secret_widget::paste_warn_id()` ctx-data
    /// bus); drives the informational paste-warn modal. Cleared on Dismiss.
    pending_paste_warn: bool,
    pending_clear: Option<String>,
    /// v0.35.0 Phase-8 wiring: the state.json path resolved ONCE in
    /// `main()` (SPEC Decision 1 — `on_exit` saves to THIS stored path;
    /// re-resolving could diverge if the env mutated mid-run). `None` →
    /// never save.
    state_path: Option<PathBuf>,
    draft_warning: Option<String>,
    backup_warning: Option<(PathBuf, String, std::time::Instant)>,
    /// What loading state.json did that the holder must read (a saved seed was
    /// removed, journey c1); shown at the top until closed.
    load_notice: Option<String>,
    /// v0.36.0 — autosave timer (seeded `now` at construction: first
    /// autosave only after a full interval) + the content-compare cache
    /// for `save_if_changed` (debounce-by-content; cache updates only
    /// after a successful write).
    last_autosave: std::time::Instant,
    last_saved_snapshot: Option<String>,
    /// v0.35.0: last-known window geometry, snapshotted per frame in
    /// `update()` (`on_exit` has no egui::Context). Some-GUARDED — while
    /// minimized egui-winit reports both viewport rects as `None`, so the
    /// snapshot only overwrites these on `Some`. Seeded from the loaded
    /// state so a session that never yields a `Some` (e.g. position on
    /// Wayland) re-persists the prior values instead of dropping them.
    window_size: Option<[f32; 2]>,
    window_position: Option<[f32; 2]>,
    /// SPEC_gui_secret_from_file §3.1: every pending "Load from file…",
    /// shared through the ctx each frame; `on_exit` drains it.
    load_registry: crate::form::secret_file::LoadRegistry,
    /// The cards that each tick on the wallet was given for (never saved).
    wallet_ticks: crate::form::wallet_tick::WalletTicks,
    /// The one-click wallet and its result (never saved).
    pub one_click: OneClick,
}

impl MnemonicGuiApp {
    /// Production constructor — the three `cc`-dependent OS side-effects
    /// (window-capture protection, keepalive thread, signal handlers) +
    /// `AppState::detect_all()`, in the pre-extraction execution order,
    /// then the pure [`Self::new_headless`] field init.
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        loaded: Option<PersistedState>,
        state_path: Option<PathBuf>,
    ) -> Self {
        // v0.2 Phase B.2: OS-snapshot occlusion. macOS:
        // NSWindowSharingType::None; Windows: WDA_EXCLUDEFROMCAPTURE;
        // Linux: no-op (no compositor API at v0.2 — documented at
        // FOLLOWUPS `gui-os-snapshot-secret-occlusion`). Applied
        // here in `new()` so the protection is active for the entire
        // session, including the secret-bearing paste-warn modal.
        {
            use raw_window_handle::HasWindowHandle;
            if let Ok(handle) = cc.window_handle() {
                crate::platform::apply_window_capture_protection(handle);
            } else {
                tracing::warn!(
                    "OS-snapshot occlusion: cc.window_handle() failed; \
                     protection NOT applied (snapshots may leak)"
                );
            }
        }

        // Wayland compositor liveness keepalive. egui's reactive paint loop
        // only wakes `update()` on input events, so an idle window can go
        // many seconds between Wayland surface commits — long enough that
        // KDE/KWin flags the client "Not Responding" in the title bar.
        // The egui-documented pattern is to call `request_repaint()` from
        // ANOTHER THREAD (inline calls within `update()` are no-ops because
        // update is itself the response to an existing repaint request).
        // 1 Hz is plenty to satisfy KWin's multi-second threshold; idle
        // CPU stays near zero because each woken frame does no real GPU
        // work when state is unchanged.
        // Wayland compositor keepalive. egui's reactive paint loop
        // doesn't tick when idle, so KDE/KWin marks idle clients
        // "Not Responding" in the title bar. A 1 Hz request_repaint() from
        // a background thread keeps the surface healthy; egui's
        // reactive mode skips actual GPU work on unchanged frames, so
        // idle CPU stays at ~0%. Note: this only works with the wgpu
        // renderer; egui_glow on Wayland silently drops cross-thread
        // wake events (see FOLLOWUPS `gui-glow-wayland-loop-broken`).
        let ctx_keepalive = cc.egui_ctx.clone();
        std::thread::Builder::new()
            .name("wayland-keepalive".into())
            .spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                ctx_keepalive.request_repaint();
            })
            .expect("spawn wayland-keepalive thread");

        // Graceful Ctrl-C / SIGTERM handler. Routes through
        // ViewportCommand::Close so the eframe shutdown path runs
        // (on_exit zeroize sweep, window-close confirmation if any).
        // If the event loop is unresponsive, escalates to process::exit
        // after a 3 s grace.
        //
        // Unix (signal-hook): SIGINT + SIGTERM via the iterator API.
        // signal-hook's iterator is gated on cfg(not(windows)).
        //
        // Windows (ctrlc, v0.2 Phase A.2 / SPEC §5): Console CtrlC
        // handler. SIGTERM has no Windows equivalent — Ctrl-C only.
        // Both blocks share the same shape: clone egui::Context, send
        // ViewportCommand::Close, then process::exit(130) fallback.
        #[cfg(unix)]
        {
            let ctx_sig = cc.egui_ctx.clone();
            std::thread::Builder::new()
                .name("signal-handler".into())
                .spawn(move || {
                    let mut signals = signal_hook::iterator::Signals::new([
                        signal_hook::consts::SIGINT,
                        signal_hook::consts::SIGTERM,
                    ])
                    .expect("install signal-hook handlers");
                    // Single-shot: handler body always exits the process,
                    // so the `for ... forever()` loop never iterates more
                    // than once. `if let Some` is semantically identical
                    // and satisfies `clippy::never_loop`. v0.2 Phase B.1
                    // pickup of the v0.1.x pre-existing finding (CI for
                    // v0.1 did not run clippy --all-targets; v0.2 does).
                    if let Some(sig) = signals.forever().next() {
                        tracing::info!("received signal {sig}; requesting clean shutdown");
                        ctx_sig.send_viewport_cmd(egui::ViewportCommand::Close);
                        std::thread::sleep(std::time::Duration::from_secs(3));
                        tracing::warn!("clean shutdown timed out; exiting via process::exit");
                        std::process::exit(130);
                    }
                })
                .expect("spawn signal-handler thread");
        }

        #[cfg(windows)]
        {
            let ctx_ctrlc = cc.egui_ctx.clone();
            ctrlc::set_handler(move || {
                tracing::info!("Ctrl-C received (Windows); requesting clean shutdown");
                ctx_ctrlc.send_viewport_cmd(egui::ViewportCommand::Close);
                std::thread::sleep(std::time::Duration::from_secs(3));
                tracing::warn!("clean shutdown timed out (Windows); exiting via process::exit");
                std::process::exit(130);
            })
            .expect("install ctrlc handler (Windows)");
        }

        install_signs(&cc.egui_ctx);
        let app_state = AppState::detect_all();
        let mut app = Self::new_headless(app_state, loaded, state_path);
        app.one_click.check_swap = true;
        app
    }

    /// Select the task desk on a newly constructed window. It never reads
    /// the current forms or their saved values.
    pub fn open_tasks(&mut self) {
        self.tasks = Some(crate::tasks::Desk::new(&self.app_state));
    }

    #[cfg(feature = "test-hooks")]
    pub fn set_node_program_for_test(&mut self, path: PathBuf) {
        self.tasks.as_mut().expect("task window").node_stub = Some(path);
    }
    #[cfg(feature = "test-hooks")]
    pub fn pause_after_first_staged_file_for_test(&mut self) {
        self.tasks.as_mut().expect("task window").keys.pause = true;
    }
    #[cfg(feature = "test-hooks")]
    pub fn fail_after_publish_for_test(&mut self) {
        self.tasks.as_mut().expect("task window").keys.interrupt = true;
    }
    pub fn new_headless_tasks(
        app_state: AppState,
        _loaded: Option<PersistedState>,
        _state_path: Option<PathBuf>,
    ) -> Self {
        // Match the opt-in launcher, which never reads the old draft.
        let mut app = Self::new_headless(app_state, None, None);
        app.open_tasks();
        app
    }

    /// Headless constructor. A supplied draft path is checked once (the pre-extraction
    /// `new()` body minus the three OS side-effects and minus
    /// `detect_all()`, which the caller injects). This is the harness
    /// entry point (SPEC §3.1(b)): tests pass a fixed [`AppState`] (no
    /// `$PATH`-dependent tab grey-out) and `state_path = None` (no
    /// persistence I/O).
    pub fn new_headless(
        app_state: AppState,
        loaded: Option<PersistedState>,
        state_path: Option<PathBuf>,
    ) -> Self {
        // Only a confirmed missing file is safe to treat as a fresh draft.
        // Neither autosave nor on_exit may overwrite a failed load.
        let mut backup_warning = None;
        let mut draft_warning: Option<String> = None;
        let state_path = state_path.filter(|path| {
            let missing = |p: &std::path::Path| {
                matches!(std::fs::symlink_metadata(p), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
            };
            let mut lines: Vec<String> = Vec::new();
            let mut keep = true;
            if loaded.is_none() && !missing(path) {
                lines.push(format!(
                    "Draft saving is off: this version of mnemonic-gui cannot read {}, and it never overwrites that file. Earlier versions saved some secret values in drafts, so it may hold a seed: keep the file private. To save drafts again, delete it or move it out of that folder, then restart mnemonic-gui.",
                    path.display()
                ));
                keep = false;
            }
            let bak = path.with_extension("json.bak");
            if !missing(&bak) {
                let warning = format!(
                    "{} was left by an earlier version of mnemonic-gui. Earlier versions saved some secret values in drafts, so it may hold a seed: keep it private, and delete it once you no longer need it. This line goes away when the file is gone.",
                    bak.display()
                );
                backup_warning = Some((bak, warning, std::time::Instant::now()));
            }
            if !lines.is_empty() {
                draft_warning = Some(lines.join("\n"));
            }
            keep
        });
        // v0.35.0 Phase-8 wiring (SPEC Decision 2): restore the persisted
        // selections / form state / toggles / geometry. The default (no
        // state file) path is unchanged: restore_selections on a default
        // PersistedState reproduces exactly the pre-wiring hardcoded
        // selections, and the demo seed below fires for the absent key.
        let mut app_state = app_state;
        // The 3 output-pane toggles default to `true` on a fresh start;
        // `PersistedState::default()` has them `false` (derive(Default) —
        // the serde default_show_true only covers MISSING fields at
        // deserialize), so they are taken from `loaded` BEFORE the
        // unwrap_or_default below.
        let (show_cmdline, show_stdout, show_stderr) = match &loaded {
            Some(s) => (s.show_cmdline, s.show_stdout, s.show_stderr),
            None => (true, true, true),
        };
        let loaded = loaded.unwrap_or_default();
        let (active_tab, active_subcommand) =
            persistence::restore_selections(&loaded, |t| app_state.tab_available(t));
        app_state.active_tab = active_tab;
        // Direct field move — FormState is not Clone; the loaded state is
        // owned. Stale flag names in restored values stay INERT (render +
        // argv are schema-driven; no prune-on-load).
        let mut form_state = loaded.form_state_per_subcommand;

        // Seed the bundle form with the account and one slot row. No network
        // and no scheme: the holder chooses them (journey 2026-12-24).
        //
        // v0.35.0 demo-seed merge rule (SPEC R0-r1 M2): the restored map
        // wins for keys it contains — the seed applies ONLY when the
        // "mnemonic:bundle" key is absent (never re-seed over a
        // user-emptied form).
        //
        // v0.16.0 P5: REMOVED the unconditional `--multisig-path-family =
        // bip87` seed: it emitted into argv and triggered the CLI's
        // PATH_FAMILY_WITHOUT_MULTISIG rejection.
        if !form_state.contains_key("mnemonic:bundle") {
            form_state.insert(
                "mnemonic:bundle".into(),
                FormState::from_pairs(vec![
                    ("--account", FlagValue::Number(0)),
                ])
                .with_slots(SlotState {
                    rows: vec![crate::form::slot_editor::SlotRow {
                        index: 0,
                        subkey: SlotSubkey::Xpub,
                        value: "".into(),
                    }],
                }),
            );
        }

        Self {
            tasks: None,
            app_state,
            active_subcommand,
            form_state,
            mr_network: loaded.mr_network,
            last_run: None,
            last_run_error: None,
            result_of: None,
            result_removed: false,
            show_cmdline,
            show_stdout,
            show_stderr,
            reveal_output: false,
            copy_warn: None,
            heights: Heights::default(),
            result_height: None,
            result_no: 0,
            pending_confirm_argv: None,
            pending_confirm_origin: None,
            pending_replace: None,
            stopped_run: None,
            replace_grant: None,
            confirm_closed_by_load: None,
            pending_paste_warn: false,
            pending_clear: None,
            state_path,
            draft_warning,
            backup_warning,
            load_notice: loaded.load_notice,
            last_autosave: std::time::Instant::now(),
            last_saved_snapshot: None,
            window_size: loaded.window_size,
            window_position: loaded.window_position,
            load_registry: crate::form::secret_file::LoadRegistry::new(),
            wallet_ticks: Default::default(),
            one_click: OneClick::new(),
        }
    }

    /// The step after the "Replace?" questions: the secret-bearing confirm
    /// when one is due, else the run.
    fn proceed_run(
        &mut self,
        plan: crate::form::channels::RunPlan,
        needs_confirm: bool,
        origin: ConfirmOrigin,
    ) {
        if needs_confirm {
            self.pending_confirm_argv = Some(PendingConfirm { plan });
            self.pending_confirm_origin = Some(origin);
        } else {
            spawn_and_capture(self, plan);
        }
    }

    fn schema_for(&self, tab: CliTab) -> &'static schema::Schema {
        match tab {
            CliTab::Mnemonic => &schema::mnemonic::SCHEMA,
            CliTab::Md => &schema::md::SCHEMA,
            CliTab::Ms => &schema::ms::SCHEMA,
            CliTab::Mk => &schema::mk::SCHEMA,
            CliTab::Mr => &schema::mr::SCHEMA,
            CliTab::Mt => &schema::mt::SCHEMA,
            CliTab::Me => &schema::me::SCHEMA,
        }
    }

    /// v0.36.0 — the single save-side `PersistedState` construction, used
    /// by BOTH the autosave timer and `on_exit`. BORROW-SIDE by signature
    /// (v0.35.0 R0-r1 I2): never `mem::take` the form map — the exit
    /// zeroize sweep iterates `self.form_state` after this runs.
    fn build_persisted_state(&self) -> PersistedState {
        PersistedState {
            schema_version: persistence::SCHEMA_VERSION,
            last_cli_tab: self.app_state.active_tab.bin_name().to_string(),
            last_subcommand_per_tab: self
                .active_subcommand
                .iter()
                .map(|(tab, sub)| (tab.bin_name().to_string(), sub.clone()))
                .collect(),
            window_size: self.window_size,
            window_position: self.window_position,
            show_cmdline: self.show_cmdline,
            show_stdout: self.show_stdout,
            show_stderr: self.show_stderr,
            form_state_per_subcommand: self
                .form_state
                .iter()
                .map(|(k, v)| (k.clone(), persistence::redact_form(k, v)))
                .collect(),
            mr_network: self.mr_network.clone(),
            presets_are_choices: true,
            slots_are_kept: true,
            load_notice: None,
        }
    }

    fn form_key(tab: CliTab, sub: &str) -> String {
        format!("{}:{}", tab.bin_name(), sub)
    }
}

/// Draw the arrows the program's texts use (→, ←): egui's text font lacks them
/// and drew an empty square (journey 2026-12-23 m4). Its fixed-width font,
/// already in the program, has them and is asked last.
pub fn install_signs(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.families.entry(egui::FontFamily::Proportional).or_default().push("Hack".into());
    ctx.set_fonts(fonts);
}

/// The accessible name of the strip between the form and the result.
pub const RESULT_DIVIDER: &str = "Drag to resize the result";

/// Heights the last frame measured, from which this frame divides the window
/// (journey 2026-12-23 i1, i12). The bar with Run is never given up: the form
/// scrolls in what is left, and the result area ends below the bar.
#[derive(Clone, Copy, Default, PartialEq)]
struct Heights {
    /// From the top of the form's panel to the first field.
    header: f32,
    /// The fields, all of them.
    form: f32,
    /// The buttons alone, and the whole bar with the preview and the messages.
    buttons: f32,
    bar: f32,
    /// The result area without a result: its switches and one line.
    result_empty: f32,
    /// The least the divider leaves it: the switches and a line.
    result_least: f32,
}

impl Heights {
    /// What the form keeps when there is little room.
    const FORM_MIN: f32 = 24.0;
    /// What a result gets even below a long form, as a part of the window.
    const RESULT_PART: f32 = 0.4;

    /// The result area's height in `room` (the window below the tabs).
    fn result(&self, room: f32, has_result: bool, dragged: Option<f32>) -> f32 {
        let fixed = self.header + self.buttons;
        // Never over the buttons and a line of the preview.
        let most = (room - fixed - Self::FORM_MIN - 48.0).max(0.0);
        let least = self.result_least.min(most);
        let wanted = match (dragged, has_result) {
            (Some(h), _) => h,
            (None, false) => self.result_empty,
            (None, true) => (room - self.header - self.form - self.bar).max(room * Self::RESULT_PART),
        };
        wanted.clamp(least, most)
    }

    /// The preview and message area's greatest height. It follows from the
    /// window and what the result area takes at least, never from the bar:
    /// the two would chase each other.
    fn details_most(&self, room: f32, has_result: bool, dragged: Option<f32>) -> f32 {
        let result = match (dragged, has_result) {
            (Some(_), _) => self.result(room, has_result, dragged),
            (None, false) => self.result_empty,
            (None, true) => room * Self::RESULT_PART,
        };
        // 28: the panel's margins and the gaps between its parts.
        let below = room - result - self.header;
        (below - self.buttons - Self::FORM_MIN - 28.0).min(below * 0.45).max(0.0)
    }
}

/// Copied output without its last line break (journey i4): pasted into a
/// one-line field, that break would be part of the value.
fn without_final_break(s: &str) -> &str {
    s.strip_suffix("\r\n").or_else(|| s.strip_suffix('\n')).unwrap_or(s)
}

/// One captured stream. A secret one cannot be selected (a selection would
/// copy it with no question), but for its public card lines (mk1, md1): the
/// holder must be able to take those without the seed beside them.
fn output_text(ui: &mut egui::Ui, text: &str, secret: bool) {
    let label = |t: &str| egui::Label::new(egui::RichText::new(t).monospace());
    if !secret {
        ui.add(label(text));
        return;
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for line in without_final_break(text).split('\n') {
            let public = line.starts_with("mk1") || line.starts_with("md1");
            ui.add(label(line).selectable(public));
        }
    });
}

/// The first words of the window (Brian 2026-12-23).
const EXPERTS_NOTICE: &str = "For experts. This program is a set of forms for the mnemonic command-line tools. To make, use or restore a wallet, use Refugium Wallet instead.";

/// In the place of a result that no longer belongs to the form.
const RESULT_REMOVED: &str = "The last result was removed: it belonged to an earlier run. Press Run for a new one.";

/// Closes the notice about what loading the settings file did.
const CLOSE_NOTICE: &str = "Close this message";

/// v0.36.0 — autosave cadence (matches eframe's own auto_save default;
/// the 1 Hz keepalive guarantees the timer is evaluated at least once
/// per second even when idle).
const AUTOSAVE_INTERVAL: std::time::Duration = std::time::Duration::from_secs(30);

impl MnemonicGuiApp {
    /// The whole-window per-frame render — the former `eframe::App::update`
    /// body VERBATIM (verified `eframe::Frame`-free pre-extraction; the
    /// `_frame` param was unused). `update()` delegates here; the tutorial
    /// harness drives this directly via
    /// `Harness::builder().build_state(|ctx, app| app.ui(ctx), app)`.
    pub fn ui(&mut self, ctx: &egui::Context) {
        crate::form::secret_file::install_load_registry(ctx, self.load_registry.clone());
        // The form's plan in this frame, kept only while a run can start; a
        // run that ends in this frame was made from it.
        let mut form_now: Option<PendingConfirm> = None;
        let result_before = self.result_no;
        // ── Per-frame geometry snapshot (v0.35.0 Phase-8 wiring) ────────
        // on_exit has no egui::Context, so window geometry is snapshotted
        // here every frame (cheap). Some-GUARDED (SPEC R0-r1 I3): while
        // the window is MINIMIZED egui-winit sets both viewport rects to
        // None, and the 1 Hz keepalive thread keeps frames firing — an
        // unconditional snapshot would overwrite the last good geometry
        // with None (minimize → quit would lose it). Only overwrite on
        // Some. Wayland: outer position is compositor-private →
        // outer_rect stays None there and window_position keeps its
        // seeded/prior value.
        ctx.input(|i| {
            let viewport = i.viewport();
            if let Some(inner) = viewport.inner_rect {
                self.window_size = Some([inner.size().x, inner.size().y]);
            }
            if let Some(outer) = viewport.outer_rect {
                self.window_position = Some([outer.min.x, outer.min.y]);
            }
        });

        if let Some(desk) = self.tasks.as_mut() {
            let open_forms = desk.show(ctx, EXPERTS_NOTICE);
            if !desk.in_job() {
                self.clear_result();
                self.drop_questions();
            }
            if open_forms {
                self.tasks = None;
                ctx.request_repaint();
            }
            return;
        }

        // ── v0.36.0 autosave (after the geometry snapshot so the write
        // carries current-frame geometry). Change-gated: save_if_changed
        // serializes once and skips when the redacted content is
        // byte-identical to the last successful write. Timer resets
        // REGARDLESS of write-vs-skip (bounds serialization to once per
        // interval). The final save stays unconditional in on_exit.
        if self.last_autosave.elapsed() >= AUTOSAVE_INTERVAL {
            if let Some(path) = &self.state_path {
                let persisted = self.build_persisted_state();
                match persistence::save_if_changed(&persisted, path, &mut self.last_saved_snapshot) {
                    // With saving on, the one warning is that of a failed "Clear form".
                    Ok(_) => self.draft_warning = None,
                    Err(e) => tracing::warn!("autosave to {} failed: {e}", path.display()),
                }
            }
            self.last_autosave = std::time::Instant::now();
        }

        // ── Top tab strip ────────────────────────────────────────────────
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            // Brian 2026-12-23: first, on every form, outside every scroll area.
            ui.label(EXPERTS_NOTICE);
            if let Some(notice) = &self.load_notice {
                ui.colored_label(ui.visuals().warn_fg_color, notice.as_str());
                if ui.button(CLOSE_NOTICE).clicked() {
                    self.load_notice = None;
                }
            }
            if let Some((path, _, last)) = &mut self.backup_warning {
                if last.elapsed() >= std::time::Duration::from_secs(1) {
                    *last = std::time::Instant::now();
                    if matches!(std::fs::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound) {
                        self.backup_warning = None;
                    }
                }
            }
            if let Some((_, warning, _)) = &self.backup_warning {
                ui.colored_label(ui.visuals().warn_fg_color, warning.as_str());
            }
            if let Some(warning) = &self.draft_warning {
                ui.colored_label(ui.visuals().warn_fg_color, warning.as_str());
            }
            ui.horizontal_wrapped(|ui| {
                ui.heading("mnemonic-gui");
                ui.separator();
                for tab in CliTab::ALL {
                    let available = self.app_state.tab_available(*tab);
                    let label = if available {
                        tab.bin_name().to_string()
                    } else {
                        format!("{} (not installed)", tab.bin_name())
                    };
                    let mut btn = egui::Button::new(label.as_str());
                    if !available {
                        btn = btn.fill(egui::Color32::from_gray(64));
                    }
                    let resp = ui.add_enabled(available, btn);
                    if !available {
                        // Journey i3: a disabled widget shows only this kind
                        // of tip; a screen reader gets the same words.
                        let why = crate::app::tab_unavailable_tooltip(
                            self.app_state.detect_for(*tab),
                            *tab,
                        );
                        resp.widget_info(|| {
                            let name = format!("{label}. {why}");
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, false, name)
                        });
                        resp.clone().on_disabled_hover_text(why);
                    }
                    if resp.clicked() {
                        self.choose_tab(*tab);
                    }
                    if *tab == self.app_state.active_tab {
                        ui.label("◀");
                    }
                }
            });
        });

        // ── Output panel (bottom) ────────────────────────────────────────
        let heights_before = self.heights;
        let room = ctx.available_rect().height();
        let has_result = self.last_run.is_some()
            || self.last_run_error.is_some()
            || self.one_click.outcome.is_some();
        let result_height = self.heights.result(room, has_result, self.result_height);
        egui::TopBottomPanel::bottom("output").exact_height(result_height).show(ctx, |ui| {
            // The divider: drag it, or double-click to give the height back
            // to the program.
            let (_, strip) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), 6.0),
                egui::Sense::click_and_drag(),
            );
            let strip = strip.on_hover_and_drag_cursor(egui::CursorIcon::ResizeVertical);
            strip.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Other, true, RESULT_DIVIDER)
            });
            let line = ui.style().interact(&strip).fg_stroke.color.gamma_multiply(0.5);
            ui.painter().rect_filled(
                egui::Rect::from_center_size(strip.rect.center(), egui::vec2(40.0, 3.0)),
                1.5,
                line,
            );
            if strip.dragged() {
                self.result_height = Some(result_height - strip.drag_delta().y);
            } else if strip.drag_stopped() {
                self.result_height = Some(result_height);
            } else if strip.double_clicked() {
                self.result_height = None;
            }
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.show_cmdline, "show command-line");
                let out = ui.checkbox(&mut self.show_stdout, "show stdout").changed();
                let err = ui.checkbox(&mut self.show_stderr, "show stderr").changed();
                if out || err {
                    // A copy question stands only beside the text it is about.
                    self.copy_warn = None;
                }
                // codex-gui-output-private: drop the captured result on
                // demand (RunResult's Drop zeroizes both streams); the reveal
                // box and any pending Copy buffer reset with it.
                if (self.last_run.is_some() || self.one_click.outcome.is_some())
                    && ui.button("Clear result").clicked()
                {
                    self.clear_result();
                }
                // v0.10.0 B.3 (D33): the v0.9.0 R7 action-bar
                // `--no-auto-repair` checkbox has been DROPPED in lockstep
                // with toolkit v5 schema emission. `--no-auto-repair` is
                // now a first-class per-subcommand FlagSchema entry
                // (`global: true`) declared in `src/schema/mnemonic.rs`;
                // users wire it via the standard form widget per
                // subcommand. See `runner::prepend_no_auto_repair` (also
                // deleted) and the related v0.10.0 cycle close.
            });
            // The bearer warning stays above the scrolling result.
            if self.copy_warn.is_some()
                && (self.last_run.is_some() || self.one_click.outcome.is_some())
            {
                let mut copy_now = false;
                let mut cancel_copy = false;
                ui.colored_label(
                    egui::Color32::from_rgb(220, 165, 0),
                    crate::output_secrecy::COPY_BEARER_WARNING,
                );
                ui.horizontal(|ui| {
                    copy_now = ui.button("Copy anyway").clicked();
                    cancel_copy = ui.button("Cancel").clicked();
                });
                if copy_now {
                    if let Some(t) = self.copy_warn.take() {
                        ctx.copy_text(t.to_string());
                    }
                } else if cancel_copy {
                    self.copy_warn = None;
                }
            }
            let above = ui.cursor().top() - ui.max_rect().top();
            // One scroll area for the whole result; its id counts the results,
            // so each one starts at its top.
            let shown = egui::ScrollArea::vertical()
                .id_salt(("result", self.result_no))
                .auto_shrink([false, true])
                .show(ui, |ui| {
            if let Some(refused) = &self.one_click.refused {
                one_click_view::show_refused(ui, refused);
            }
            if let Some(outcome) = &self.one_click.outcome {
                let copy = one_click_view::show_outcome(ui, outcome, &mut self.reveal_output);
                if copy.is_some() {
                    self.copy_warn = copy;
                    ctx.request_repaint();
                }
            }
            if let Some(ref err) = self.last_run_error {
                ui.colored_label(egui::Color32::from_rgb(220, 60, 60), format!("subprocess error: {}", err));
            }
            if let Some(ref result) = self.last_run {
                // Keep the outcome above a possibly very long command preview.
                let on_ties = crate::tie_note::read(
                    &result.argv,
                    result.exit_code,
                    &result.stdout,
                    &result.stderr,
                );
                render_exit_badge(ui, result, &on_ties);
                for note in &result.notes {
                    ui.colored_label(egui::Color32::from_rgb(220, 165, 0), note);
                }
                render_tie_lines(ui, result, &on_ties, self.show_stdout, self.show_stderr);
                let args = &result.argv;
                let verb = |bin, sub| args.first().map(String::as_str) == Some(bin)
                    && args.get(1).map(String::as_str) == Some(sub);
                if result.exit_code == Some(0) {
                    if args.windows(2).any(|w| w[0] == "--out" && w[1] != "-" && !w[1].is_empty()) {
                        ui.label("Check the --out destination for the saved data. Verify the backup before relying on it.");
                    }
                    if verb("mnemonic", "restore") && args.iter().any(|a| a == "--md1" || a == "--md1-file") {
                        ui.label("An md1 card gives back the xpub or tpub that it was made from. If the parent fingerprint of that key was not known, it is zero here and the text looks different. Compare the full policy, key origins and the first two receive addresses with your original wallet (--count 2 shows both). Stop if they disagree.");
                    }
                }
                if self.show_cmdline {
                    // v0.39.0 (Item 1, D3): the last-run command-line is masked
                    // too — `result.mask` is the assembly-time mask carried
                    // through `spawn_and_capture`.
                    ui.label(format!(
                        "argv: {}",
                        render_copy_command_masked(
                            &result.argv,
                            &result.mask,
                            ShellFlavor::Posix
                        )
                    ));
                }
                let secrecy = crate::output_secrecy::classify(&result.argv);
                // The revealed secret text on the screen, if any.
                let mut secret_shown = None;
                if secrecy.mask_stdout || secrecy.mask_stderr {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.reveal_output, "reveal")
                            .on_hover_text("Show the masked output below. It is never saved.");
                        ui.weak(if self.reveal_output {
                            "Secret output is visible"
                        } else {
                            "Secret output is masked"
                        });
                    });
                }
                if secrecy.mask_stdout && !result.stdout.is_empty() {
                    ui.label("Keep this result private. Verify your backup, then choose Clear result. If you need a file, use --out where offered and keep the file private.");
                }
                // A warning on the key cards asks for the first two addresses: the
                // one in stdout is shown with it, whatever the toggle says.
                if (self.show_stdout || on_ties.asks_for_addresses()) && !result.stdout.is_empty() {
                    let text = String::from_utf8_lossy(&result.stdout);
                    let masked = secrecy.mask_stdout && !self.reveal_output;
                    ui.horizontal(|ui| {
                        ui.label("stdout:");
                        if ui.button("Copy stdout").clicked() {
                            let t = zeroize::Zeroizing::new(without_final_break(&text).to_string());
                            if secrecy.mask_stdout {
                                self.copy_warn = Some(t);
                            } else {
                                ctx.copy_text(t.to_string());
                            }
                        }
                    });
                    if masked {
                        if verb("ms", "repair") {
                            ui.label("Reveal privately to review any changed positions before replacing a backup.");
                        }
                        ui.monospace(crate::output_secrecy::mask_text(&text));
                    } else {
                        // Keep the clipboard and raw streams unchanged. Only
                        // pair labels when the CLI panel confirms every row.
                        let count = text.lines().count();
                        let label = |i| format!("share {i} of {count}:");
                        let notes = String::from_utf8_lossy(&result.stderr);
                        let mut labels = notes.lines().filter(|line| line.starts_with("share "));
                        let labelled = verb("ms", "split")
                            && result.exit_code == Some(0)
                            && text.lines().all(|line| line.starts_with("ms1"))
                            && (1..=count).all(|i| labels.next() == Some(label(i).as_str()))
                            && labels.next().is_none();
                        if labelled {
                            for (i, line) in text.lines().enumerate() {
                                ui.label(label(i + 1));
                                output_text(ui, line, secrecy.mask_stdout);
                            }
                        } else {
                            output_text(ui, &text, secrecy.mask_stdout);
                        }
                        if secrecy.mask_stdout {
                            secret_shown = Some(zeroize::Zeroizing::new(
                                without_final_break(&text).to_string(),
                            ));
                        }
                    }
                }
                // md's invalid-miniscript warning shows even with the toggle off;
                // a generated passphrase (me seal, sysw-pack) shows once whatever
                // the toggle says (spec §4.2). The exit line that points at an
                // UNVERIFIED line shows stderr too.
                let unverified = crate::exit_badge::unverified_pass(
                    result.exit_code,
                    &result.exit_scheme,
                    &result.stderr,
                );
                let override_run = result
                    .argv
                    .iter()
                    .any(|t| crate::form::invocation::is_confirm_gated_flag(t));
                let stderr_shown =
                    self.show_stderr || unverified || override_run || secrecy.force_stderr;
                if !stderr_shown && !result.stderr.is_empty() {
                    ui.label(HIDDEN_STDERR_NOTE);
                }
                if stderr_shown && !result.stderr.is_empty()
                {
                    if secrecy.force_stderr {
                        ui.colored_label(
                            egui::Color32::from_rgb(220, 165, 0),
                            if verb("ms", "hashlock") {
                                crate::output_secrecy::WRITE_PHRASE_DOWN_NOTE
                            } else {
                                crate::output_secrecy::WRITE_IT_DOWN_NOTE
                            },
                        );
                    }
                    let text = String::from_utf8_lossy(&result.stderr);
                    let masked = secrecy.mask_stderr && !self.reveal_output;
                    ui.horizontal(|ui| {
                        ui.label("stderr:");
                        if secrecy.mask_stderr && ui.button("Copy stderr").clicked() {
                            self.copy_warn = Some(zeroize::Zeroizing::new(
                                without_final_break(&text).to_string(),
                            ));
                        }
                    });
                    if masked {
                        ui.monospace(crate::output_secrecy::mask_text(&text));
                    } else {
                        output_text(ui, &text, secrecy.mask_stderr);
                        if secrecy.mask_stderr && secret_shown.is_none() {
                            secret_shown = Some(zeroize::Zeroizing::new(
                                without_final_break(&text).to_string(),
                            ));
                        }
                    }
                }
                // gui-select-copy-secret-no-warning: a revealed secret cannot
                // be selected, so the copy key asks what the Copy button asks.
                // A selection elsewhere, or a focused field, keeps the key.
                if secret_shown.is_some()
                    && ui.input(|i| {
                        i.events
                            .iter()
                            .any(|e| matches!(e, egui::Event::Copy | egui::Event::Cut))
                    })
                    && !egui::text_selection::LabelSelectionState::load(ctx).has_selection()
                    && !ctx.wants_keyboard_input()
                {
                    self.copy_warn = secret_shown.take();
                    ctx.request_repaint();
                }
            } else if self.result_removed {
                ui.colored_label(ui.visuals().warn_fg_color, RESULT_REMOVED);
            } else if self.one_click.outcome.is_none() {
                ui.label("(no run yet)");
            }
                });
            let line = ui.text_style_height(&egui::TextStyle::Body);
            self.heights.result_least = above + line + 6.0;
            self.heights.result_empty =
                above + if has_result { line } else { shown.content_size.y } + 6.0;
        });

        // A click on the one-click wallet's button in this frame.
        let mut asked = None;

        // ── Central form ────────────────────────────────────────────────
        egui::CentralPanel::default().show(ctx, |ui| {
            let active_tab = self.app_state.active_tab;
            let sch = self.schema_for(active_tab);
            let panel = ui.max_rect();

            ui.horizontal(|ui| {
                ui.label("Pinned:");
                ui.monospace(sch.pinned_version);
                ui.separator();
                let active_sub = self
                    .active_subcommand
                    .get(&active_tab)
                    .cloned()
                    .unwrap_or_default();
                egui::ComboBox::from_label("subcommand")
                    .selected_text(&active_sub)
                    .show_ui(ui, |ui| {
                        for sub in sch.subcommands {
                            if ui
                                .selectable_label(active_sub == sub.name, sub.human_name)
                                .clicked()
                            {
                                self.choose_form(active_tab, sub.name);
                            }
                        }
                    });
                // manual-gui v1.0 (G-P2.2 / §2.4): per-subcommand `?`
                // help-icon — one of the three §1.6 Option C affordance
                // classes. Per §2.4 paragraph 2 + render-site contract,
                // this button lives at the subcommand-selector site
                // (NOT inside widget::render — that scope is per-flag
                // only). Click opens manual_url_for_subcommand in a new
                // tab.
                if !active_sub.is_empty() {
                    let help_btn = egui::Button::new("?")
                        .small()
                        .fill(egui::Color32::from_gray(96));
                    if ui.add(help_btn).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(
                            help_url::manual_url_for_subcommand(active_tab, &active_sub),
                        ));
                    }
                }
            });
            ui.separator();

            let active_sub_name = self
                .active_subcommand
                .get(&active_tab)
                .cloned()
                .unwrap_or_default();
            // The one-click wallet stands on `mnemonic bundle` only, and its
            // help window goes with it.
            let one_click_here = active_tab == CliTab::Mnemonic && active_sub_name == "bundle";
            if !one_click_here {
                self.one_click.help_open = false;
            }
            let sub = match sch
                .subcommands
                .iter()
                .find(|s| s.name == active_sub_name)
            {
                Some(s) => s,
                None => return,
            };

            if !crate::form::secret_file::secrets_enabled(ctx) {
                ui.label("Use public inputs only. Running with typed seeds or private keys requires Linux.");
            }
            // Compute conditional visibility once per frame.
            let key = Self::form_key(active_tab, &active_sub_name);
            // v0.57.0 reveal auto-hide §4.5-4: a tab / subcommand switch abandons
            // the field context — force-mask any latched secret reveal on the
            // form we just left (before the new form's widgets render).
            crate::form::secret_widget::clear_reveal_on_form_change(ctx, &key);
            // SPEC_gui_secret_from_file §3.8: a post-load note ends when the
            // form is left.
            crate::form::secret_file::note_form(ctx, &key);
            let state = self
                .form_state
                .entry(key.clone())
                .or_default();
            // One network for every mr form (journey i11): each form shows the
            // tab's choice, and a choice in any of them is the tab's.
            if active_tab == CliTab::Mr {
                let held = state.dropdown_value("--network").unwrap_or("");
                if self.mr_network.is_empty() && !held.is_empty() {
                    self.mr_network = held.to_string();
                } else if held != self.mr_network {
                    state.values.retain(|(k, _)| k != "--network");
                    let choice = FlagValue::Dropdown(self.mr_network.clone());
                    state.values.push(("--network".to_string(), choice));
                }
            }
            let vis = sub
                .conditional
                .map(|f| f(state))
                .unwrap_or_default();
            let visibility_of = |name: &str| -> crate::schema::Visibility {
                vis.iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| v.clone())
                    .unwrap_or(crate::schema::Visibility::Visible)
            };

            self.heights.header = ui.cursor().top() - panel.top();
            let below_header = panel.bottom() - ui.cursor().top();
            let spacing = ui.spacing().item_spacing.y;
            // The form scrolls in what the bar leaves (journey i1); the wheel
            // works over its whole width (m14).
            let form_most = (below_header - self.heights.bar - spacing).max(0.0);
            let fields = egui::ScrollArea::vertical()
                .auto_shrink([false, true])
                .min_scrolled_height(0.0)
                .max_height(form_most)
                .show(ui, |ui| {
                if one_click_here {
                    asked = one_click_view::show(ui, &mut self.one_click);
                }
                // v0.32.0 (node-tree SPEC §2.2): the three-way mode
                // selector at the top of the build-descriptor form
                // (Generic / spec file · Archetype · Tree builder). The
                // selector mutates state THIS frame, so the mode bits are
                // computed after it (the conditional `vis` above lags one
                // frame on a mode click; argv assembly below re-runs the
                // conditional post-click, so emission is always correct).
                if sub.name == "build-descriptor" {
                    crate::form::tree_form::render_mode_selector(ui, state);
                }
                let tree_mode = sub.name == "build-descriptor"
                    && crate::form::tree_form::tree_enabled(state);

                // v0.31.0 (archetype forms SPEC §3): when build-descriptor's
                // --scheme holds a non-empty ARCHETYPE_SPECS id, the 9 param
                // flags + --spec are skipped in the generic loop by NAME-SET (a
                // `continue` — NOT Visibility::Hidden, which suppresses argv;
                // declared params must emit) and the schema-driven archetype
                // param form renders directly under the --scheme dropdown
                // (the SlotEditor bespoke-surface precedent below). The
                // mode-independent flags keep their generic widgets.
                // v0.32.0: tree mode trumps — the archetype form never
                // renders in tree mode (the §0 mode-aware render dispatch).
                let archetype_spec = if sub.name == "build-descriptor" && !tree_mode {
                    crate::form::archetype_form::active_archetype(state)
                } else {
                    None
                };

                let positional_label = |name| {
                    crate::form::widget::positional_label(sch.cli_name, sub.name, name)
                };
                egui::CollapsingHeader::new("Field help")
                    .id_salt(("field-help", &key))
                    .show(ui, |ui| {
                        for pos in sub.positional_args {
                            if !pos.help.is_empty() {
                                ui.label(format!("{} — {}", positional_label(pos.name), pos.help));
                            }
                        }
                        for flag in sub.flags {
                            if !flag.help.is_empty()
                                && !crate::form::invocation::is_gui_managed_flag(flag.name)
                                && !matches!(visibility_of(flag.name), crate::schema::Visibility::Hidden)
                                && !(tree_mode && crate::form::tree_form::suppressed_in_tree_mode(flag.name))
                                && !(archetype_spec.is_some()
                                    && crate::form::archetype_form::suppressed_in_archetype_mode(flag.name))
                            {
                                ui.label(format!("{} — {}", flag.name, flag.help));
                            }
                        }
                    });

                // Flag widgets.
                for flag in sub.flags {
                    if flag.name == "--slot" && sub.allows_slots {
                        continue; // SlotEditor handles below.
                    }
                    // F-679: GUI-managed (`--allow-argv-secret`) — the GUI
                    // never adds it; there is no widget for it.
                    if crate::form::invocation::is_gui_managed_flag(flag.name) {
                        continue;
                    }
                    // v0.32.0 (node-tree SPEC §0): in tree mode neither
                    // the --spec row nor --scheme (nor the 10
                    // requires=archetype flags) renders — the tree form
                    // replaces them. Argv suppression is the conditional's
                    // (Disabled/Hidden); this name-set continue is the
                    // RENDER half of the mode mutex.
                    if tree_mode
                        && crate::form::tree_form::suppressed_in_tree_mode(
                            flag.name,
                        )
                    {
                        continue;
                    }
                    if archetype_spec.is_some()
                        && crate::form::archetype_form::suppressed_in_archetype_mode(
                            flag.name,
                        )
                    {
                        continue; // archetype param form renders these.
                    }
                    let v = visibility_of(flag.name);
                    if matches!(v, crate::schema::Visibility::Hidden) {
                        continue;
                    }
                    // v0.7.0: extract disabled_options orthogonally from the
                    // primary first-rule-wins visibility, so a flag can
                    // simultaneously be (e.g.) Required AND have invalid
                    // Dropdown options greyed out. The Dropdown widget
                    // consumes `disabled_options` directly; the primary
                    // Visibility decorates the label + gates add_enabled_ui.
                    let disabled_options: Vec<String> = vis
                        .iter()
                        .filter(|(k, _)| *k == flag.name)
                        .filter_map(|(_, v)| match v {
                            crate::schema::Visibility::DisableOptions {
                                values,
                            } => Some(values.clone()),
                            _ => None,
                        })
                        .flatten()
                        .collect();
                    // v0.2 Phase B.1: render_with_dispatch handles both
                    // secret (SecretLineEdit via state.secret_widgets) and
                    // non-secret (FlagValue via state.values) paths,
                    // centralizing the get-or-default + write-back dance
                    // and the secret/non-secret dispatch in one place.
                    ui.add_enabled_ui(
                        !matches!(v, crate::schema::Visibility::Disabled),
                        |ui| {
                            widget::render_with_dispatch(
                                ui,
                                active_tab,
                                &active_sub_name,
                                flag,
                                state,
                                &disabled_options,
                            );
                        },
                    );
                    // What a tick on the wallet that key cards name costs.
                    if let Some(line) = crate::form::conditional::tie_box_line(
                        sch.cli_name,
                        sub.name,
                        flag.name,
                    ) {
                        ui.weak(line);
                    }
                    if let Some(line) = crate::form::conditional::offline_box_line(
                        sch.cli_name,
                        sub.name,
                        flag.name,
                        state,
                    ) {
                        ui.weak(line);
                    }
                    if let Some(line) = self.wallet_ticks.line(&key, flag.name) {
                        ui.colored_label(egui::Color32::from_rgb(220, 165, 0), line);
                    }
                    // v0.31.0: the archetype param form (summary line +
                    // schema-ordered params) renders directly under the
                    // --scheme dropdown's generic widget (SPEC §3).
                    if flag.name == "--scheme" {
                        if let Some(spec) = archetype_spec {
                            crate::form::archetype_form::render(
                                ui,
                                active_tab,
                                &active_sub_name,
                                spec,
                                state,
                            );
                            // v0.32.0 P3 (node-tree SPEC §3): the
                            // archetype-mode "Edit as tree…" button —
                            // lowers the current params via --emit-spec
                            // and switches to tree mode; failure stays
                            // here with the error label. Lib seam:
                            // main.rs only dispatches.
                            crate::form::tree_form::render_edit_as_tree(
                                ui, state, "mnemonic",
                            );
                        }
                    }
                }
                // SlotEditor + per-`--slot` `?` help-icon (G-P2.2 /
                // §2.4): `--slot` is a repeating-field flag that bypasses
                // widget::render via the early `continue` above, so its
                // `?` button lives here next to the "Slot rows:" label.
                // URL composes via `manual_url_for_flag(tab, sub,
                // "--slot")` — same anchor scheme as other repeating
                // flags, just hosted at the SlotEditor surface.
                if sub.allows_slots {
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Slot rows:");
                        let help_btn = egui::Button::new("?")
                            .small()
                            .fill(egui::Color32::from_gray(96));
                        if ui.add(help_btn).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(
                                help_url::manual_url_for_flag(
                                    active_tab,
                                    &active_sub_name,
                                    "--slot",
                                ),
                            ));
                        }
                    });
                    // v0.8.1 F3 — non-canonical-descriptor default-path
                    // hint threading. Snapshot --descriptor / --network /
                    // --account as owned values so the subsequent
                    // mutable borrow of state.slots in slot_editor::render
                    // doesn't conflict (FormState's accessors return
                    // borrows tied to &state).
                    //
                    // v0.20.0 plan R0 I5 + Phase 3 R0 I2 fold: --account is
                    // a u32 in the toolkit. If the FormState carries a
                    // negative or out-of-u32-range i64 (a stale value, or
                    // a future schema drift), SUPPRESS the banner + hint
                    // entirely rather than silently coercing to 0 (which
                    // would make the banner declare an account-0 path
                    // while the form widget shows the user's typed value;
                    // confusing + dishonest). Suppression is the more
                    // truthful semantic — the CLI will reject the negative
                    // value at run time anyway.
                    let descriptor: String =
                        state.text_value("--descriptor").unwrap_or("").to_string();
                    let network: String =
                        state.dropdown_value("--network").unwrap_or("").to_string();
                    // Treat absence of --account as the implicit default
                    // 0 (matches toolkit's BundleArgs::account default).
                    // Out-of-u32-range values → None → banner/hint
                    // suppressed.
                    // With no network chosen there is no coin type, so no
                    // hint and no notice. `export-wallet` refuses a
                    // descriptor with an `@N`, so neither there.
                    let account_opt: Option<u32> = match state.number_value("--account") {
                        _ if network.is_empty() || sub.name == "export-wallet" => None,
                        None => Some(0),
                        Some(n) => u32::try_from(n).ok(),
                    };
                    let path_hint_string = match account_opt {
                        Some(account)
                            if !descriptor.is_empty()
                                && crate::form::conditional::classify_descriptor_canonicity(
                                    &descriptor,
                                ) == crate::form::conditional::Canonicity::NonCanonical =>
                        {
                            crate::form::conditional::default_origin_of(
                                &descriptor,
                                &network,
                                account,
                            )
                            .map(|(path, _)| path)
                        }
                        _ => None,
                    };
                    let path_hint = path_hint_string.as_deref();
                    let render_slots = if state.restored {
                        crate::form::slot_editor::render_restored
                    } else {
                        crate::form::slot_editor::render_keyed
                    };
                    render_slots(
                        ui,
                        &mut state.slots,
                        path_hint,
                        sch.cli_name,
                        sub.name,
                    );
                    // v0.8.1 F3 — non-canonical descriptor banner. Closes
                    // the v0.19.0 I2 perceptibility gap; mirrors toolkit's
                    // bundle.rs::emit_default_path_notice with literal
                    // "@N" paraphrase (defaulted_indices computation
                    // deferred per v0.20.0 plan R1 I1 fold).
                    if let Some(banner) = account_opt.and_then(|account| {
                        crate::form::conditional::descriptor_non_canonical_default_path_notice(
                            &descriptor,
                            &network,
                            account,
                        )
                    }) {
                        ui.colored_label(
                            egui::Color32::from_rgb(96, 160, 220), // info-blue
                            banner,
                        );
                    }
                    // v0.7.2 SPEC §6.6 rows 10/11 — GUI-internal
                    // template/slot_count mismatch warning (Option A
                    // pattern, mirrors row-8 contiguity warning inside
                    // the slot grid). Renders inline orange banner when
                    // the chosen --scheme is incompatible with the
                    // current slot_count; suggests both directions of
                    // fix. CLI rows 10/11 remain the authoritative gate.
                    let template = state.dropdown_value("--scheme");
                    let slot_count = state.slot_count();
                    if let Some(warning) =
                        crate::form::conditional::template_slot_count_warning(
                            template,
                            slot_count,
                        )
                    {
                        ui.colored_label(
                            egui::Color32::from_rgb(220, 165, 0),
                            warning,
                        );
                    }
                }
                // SPEC_gui_positional_intake: the "Cards (any kind)" intake
                // on inspect / repair / verify-bundle (the toolkit's
                // positional, sorted into the flag fields; never on argv).
                crate::form::card_intake_widget::render(ui, sch.cli_name, sub, state);
                // A `stdin_secret` verb's one multi-line secret field (§4.1).
                crate::form::stdin_field::render(ui, sch.cli_name, sub, state);
                // Positional args. v0.34.0 (audit I5): SECRET positionals
                // render as per-row SecretLineEdits stored under the
                // "positional:<name>" reserved key (type-level
                // never-persist; the assembler reads the same key —
                // state.positionals is a dead path for them). Direct
                // SecretLineEdit::show — do NOT route through the
                // FlagSchema-coupled render_with_dispatch.
                for pos in sub.positional_args {
                    // F-679 fold 1: conditional Required on `positional:<name>`.
                    let pos_required =
                        crate::form::render_emit::positional_required(pos, &visibility_of);
                    if pos.secret {
                        let label = format!(
                            "{} {}{}",
                            pos.name,
                            if pos_required { "*" } else { "" },
                            if pos.repeating { "..." } else { "" }
                        );
                        crate::form::widget::render_secret_positional(
                            ui,
                            sch.cli_name,
                            sub.name,
                            pos,
                            &label,
                            state,
                        );
                        continue;
                    }
                    let label = format!(
                        "{} {}{}",
                        positional_label(pos.name),
                        if pos_required { "*" } else { "" },
                        if pos.repeating { "..." } else { "" }
                    );
                    crate::form::widget::render_public_positional(
                        ui,
                        sch.cli_name,
                        sub.name,
                        pos,
                        &label,
                        &mut state.positionals,
                    );
                }
                // v0.32.0 (node-tree SPEC §2.2): the tree form renders
                // INSTEAD of the archetype form + the --spec row in tree
                // mode, after the mode-independent flag widgets. main.rs
                // is dispatch-only — the form logic lives in the library
                // (`form::tree_form`, the archetype_form lib seam).
                if tree_mode {
                    crate::form::tree_form::render(ui, state, "mnemonic");
                }
            });
            if active_tab == CliTab::Mr {
                self.mr_network = state.dropdown_value("--network").unwrap_or("").to_string();
            }
            // Before the command is read from the fields: a tick on the wallet
            // that was given for other cards goes off.
            if self.wallet_ticks.check(&key, sch, sub, state) {
                ctx.request_repaint();
            }
            let bar_top = ui.cursor().top();

            ui.separator();

            // Snapshot the PLANNED invocation BEFORE the action bar so we can
            // drop the `state` mutable borrow ahead of any `self`-touching
            // callback (Run / pending_confirm_argv).
            //
            // DESIGN (secret channels) Part A: every secret source goes over a
            // private channel (`form::channels::plan`) on an OS in
            // `private_channels_on`; elsewhere a secret source has no Run path
            // (policy P3, `secret-field-linux-only`). The
            // plan also resolves C1 (`-` / `@env:VAR` in a secret field) and
            // applies every refusal — a refused plan disables Run, and the
            // GUI never falls back to argv.
            let user_env = crate::form::channels::process_env;
            let os = crate::form::channels::current_os();
            let mut run_plan = crate::form::channels::plan(sch, sub, state, &user_env, os);
            let (copy_posix_state, copy_windows_state) =
                crate::form::channels::copy::copy_commands(sch, sub, state, &user_env);
            let (masked_argv, masked_mask) = assemble_argv_with_secret_mask(sch, sub, state);
            // While the run that Replace gave `--replace` waits for its secret
            // confirm, or its result is shown, the command shown and copied is
            // that run's. `run_plan` stays the form's own: the next Run asks
            // again.
            let granted = self.replace_grant.as_ref().is_some_and(|g| {
                let confirming = self
                    .pending_confirm_origin
                    .as_ref()
                    .is_some_and(|o| o.bin == g.bin && o.sub == g.sub)
                    && g.result_no == self.result_no + 1;
                let shown = self.last_run.is_some() && g.result_no == self.result_no;
                g.bin == sch.cli_name
                    && g.sub == sub.name
                    && (confirming || shown)
                    && matches!(&run_plan, Ok(p) if command_line(p) == g.form_line)
            });
            let replace_shown = granted.then(|| {
                crate::form::replace_question::with_replace(state, |s| {
                    (
                        crate::form::channels::plan(sch, sub, s, &user_env, os),
                        crate::form::channels::copy::copy_commands(sch, sub, s, &user_env),
                    )
                })
            });
            let (shown_plan, copy_posix_state, copy_windows_state) = match replace_shown {
                Some((p, (posix, windows))) => (Some(p), posix, windows),
                None => (None, copy_posix_state, copy_windows_state),
            };
            // v0.32.0 (node-tree SPEC §2.2 Run leg): in tree mode the host
            // appends `--spec -` (the conditional suppressed any stale
            // --spec/--scheme/param emission) and pipes the generated
            // spec JSON via stdin. Copy-spec + Run are completeness-gated
            // (spec_stdin/spec_copy are None while the tree is incomplete
            // — R0-r1 M4). `--spec -` is a PRE-BOUND stdin (DESIGN §A4.5):
            // a plan that also needs stdin is refused.
            let tree_mode = sub.name == "build-descriptor"
                && crate::form::tree_form::tree_enabled(state);
            let spec_stdin = if tree_mode {
                crate::form::tree_form::spec_stdin_bytes(state)
            } else {
                None
            };
            let mut tree_argv = masked_argv.clone();
            if tree_mode {
                tree_argv.push("--spec".to_string());
                tree_argv.push("-".to_string());
                run_plan = match run_plan {
                    Ok(p) if p.stdin.is_some() => Err(crate::form::channels::Refusal {
                        code: "two-stdin",
                        source: "--spec -".into(),
                        why: "the spec already uses stdin".into(),
                    }),
                    Ok(mut p) => {
                        p.argv.push("--spec".to_string());
                        p.mask.push(false);
                        p.argv.push("-".to_string());
                        p.mask.push(false); // both tree-mode tokens are non-secret
                        p.stdin = spec_stdin.clone().map(zeroize::Zeroizing::new);
                        Ok(p)
                    }
                    Err(e) => Err(e),
                };
            }
            // v0.32.0 P3 (SPEC §3): in tree mode the POSIX copy emits a
            // paste-runnable printf pipeline (the spec JSON piped to
            // `--spec -`) instead of the bare argv (which would hang on
            // terminal stdin). Completeness-gated like Copy spec JSON;
            // the Windows copy stays argv + the separate JSON copy.
            let (posix_pipeline, tree_windows_copy, spec_copy) = if tree_mode {
                crate::form::tree_form::tree_copy_texts(state, &tree_argv)
            } else {
                (None, None, None)
            };
            // G3: the tree holds a private key, so every tree-mode copy says why it is off.
            let tree_copy_tip = if tree_mode {
                crate::form::tree_form::tree_copy_blocker(state).map(str::to_string)
            } else {
                None
            };
            // The tree-mode command copies are gated as Run is, like the others
            // (`copy_commands`). The spec JSON carries no network and stays.
            let tree_command_block = tree_mode
                .then(|| crate::form::conditional::run_block_text(sch.cli_name, sub.name, state))
                .flatten()
                .map(|b| format!("Copy disabled — {b}"));
            let needs_confirm = secrets::should_confirm_run(sub, state)
                || run_plan
                    .as_ref()
                    .is_ok_and(|p| p.has_secrets() || p.mask.iter().any(|&m| m));
            // The on-screen Preview is the PLANNED argv: on the private path
            // it carries no secret byte (channel references only). A refused
            // plan previews the masked form argv beside the refusal.
            let (preview, binding_lines, refusal) = match shown_plan.as_ref().unwrap_or(&run_plan) {
                Ok(p) => (
                    render_copy_command_masked(&p.argv, &p.mask, ShellFlavor::Posix),
                    p.bindings.iter().map(|b| b.line()).collect::<Vec<_>>(),
                    None,
                ),
                Err(r) if r.code == "invalid-public-input" => (
                    "Hidden until the public field is valid".to_string(),
                    Vec::new(),
                    Some(r.line("Run")),
                ),
                Err(r) => (
                    render_copy_command_masked(&masked_argv, &masked_mask, ShellFlavor::Posix),
                    Vec::new(),
                    Some(r.line("Run")),
                ),
            };
            let (copy_posix_text, copy_posix_tip) = if tree_mode {
                (posix_pipeline.clone(), tree_copy_tip.clone())
            } else {
                match &copy_posix_state {
                    crate::form::channels::copy::CopyState::Ready(t) => (Some(t.clone()), None),
                    crate::form::channels::copy::CopyState::Disabled(w) => (None, Some(w.clone())),
                }
            };
            let (copy_windows_text, copy_windows_tip) = if tree_mode {
                // #56: a tree that holds a private key blocks every tree-mode copy
                // (tree_windows_copy is None, tree_copy_tip says why). G2: otherwise
                // the tree-mode Windows copy is gated like the others.
                if tree_windows_copy.is_none() {
                    (None, tree_copy_tip.clone())
                } else {
                    match crate::form::invocation::windows_cmd_copy_blocker(
                        tree_argv.iter().map(String::as_str),
                    ) {
                        Some(t) => (None, Some(t.to_string())),
                        None => (tree_windows_copy.clone(), tree_copy_tip.clone()),
                    }
                }
            } else {
                match &copy_windows_state {
                    crate::form::channels::copy::CopyState::Ready(t) => (Some(t.clone()), None),
                    crate::form::channels::copy::CopyState::Disabled(w) => (None, Some(w.clone())),
                }
            };
            let ((copy_posix_text, copy_posix_tip), (copy_windows_text, copy_windows_tip)) =
                match tree_command_block {
                    Some(t) => ((None, Some(t.clone())), (None, Some(t))),
                    None => (
                        (copy_posix_text, copy_posix_tip),
                        (copy_windows_text, copy_windows_tip),
                    ),
                };
            // DESIGN §B5: a form may block Run until a choice is made (ms
            // hashlock's --kind), and carry notices beside its result.
            // SPEC_gui_secret_from_file §3.6: a pending load blocks Run and
            // both Copy buttons (the run would use the field's OLD value).
            let load_block =
                crate::form::secret_file::pending_load_block(ctx, sch.cli_name, sub.name);
            // Promise hunt 2026-12-24 F2: the keys the form states are compared
            // with the keys in the command.
            let form_block = crate::form::conditional::run_block_text(sch.cli_name, sub.name, state)
                .or_else(|| {
                    let argv = &run_plan.as_ref().ok()?.argv;
                    crate::form::conditional::keys_not_sent(sub, state, argv)
                });
            let run_block = load_block.map(str::to_string).or_else(|| form_block.clone());
            let notices = crate::form::conditional::form_notices(sch.cli_name, sub.name, state);
            let left_out = crate::form::conditional::not_in_command(sub, state);
            let unsorted_cards =
                crate::form::card_intake::unsorted_count(sch.cli_name, sub.name, state);
            let _ = state; // explicit end-of-life for clarity
            let mut copy_posix = false;
            let mut copy_windows = false;
            let mut copy_spec = false;
            let mut run_clicked = false;
            self.heights.form = fields.content_size.y;
            ui.horizontal_wrapped(|ui| {
                // DESIGN §A7: Copy never contains a secret value, so the
                // buttons no longer warn that they reveal one. A disabled
                // button's tooltip says why (a refusal, a multi-line typed
                // value, or a Windows copy that would need a pipe).
                let posix = ui.add_enabled(
                    copy_posix_text.is_some() && load_block.is_none(),
                    egui::Button::new("Copy command (POSIX)"),
                );
                let posix = match (load_block, &copy_posix_tip) {
                    (Some(b), _) => posix.on_disabled_hover_text(b),
                    (None, Some(t)) => posix.on_disabled_hover_text(t),
                    (None, None) => posix,
                };
                if posix.clicked() {
                    copy_posix = true;
                }
                let windows = ui.add_enabled(
                    copy_windows_text.is_some() && load_block.is_none(),
                    egui::Button::new("Copy command (Windows)"),
                );
                let windows = match (load_block, &copy_windows_tip) {
                    (Some(b), _) => windows.on_disabled_hover_text(b),
                    (None, Some(t)) => windows.on_disabled_hover_text(t),
                    (None, None) => windows,
                };
                if windows.clicked() {
                    copy_windows = true;
                }
                // v0.32.0 (node-tree SPEC §2.2 / brainstorm R0-r1 M4 +
                // P3): the WINDOWS argv-Copy output ends in `--spec -`,
                // which pasted bare into a shell hangs on terminal stdin —
                // annotate, and offer the spec JSON as its own
                // completeness-gated copy. (The POSIX copy is the
                // self-contained printf pipeline since P3.)
                if tree_mode {
                    ui.weak("(Windows copy: spec via stdin — use Copy spec JSON)");
                    let spec_btn = ui.add_enabled(
                        spec_copy.is_some(),
                        egui::Button::new("Copy spec JSON"),
                    );
                    let spec_btn = match &tree_copy_tip {
                        Some(t) => spec_btn.on_disabled_hover_text(t),
                        None => spec_btn,
                    };
                    if spec_btn.clicked() {
                        copy_spec = true;
                    }
                }
                // Run is completeness-gated in tree mode (the same gate as
                // Validate/Copy-spec — SPEC §1.2), and disabled while the
                // plan is refused (DESIGN §A8: never fall back to argv).
                let run_enabled = (!tree_mode || spec_stdin.is_some())
                    && run_plan.is_ok()
                    && run_block.is_none();
                let run = ui.add_enabled(run_enabled, egui::Button::new("Run"));
                let run = match (&refusal, &run_block) {
                    (Some(r), _) => run.on_disabled_hover_text(r),
                    (None, Some(b)) => run.on_disabled_hover_text(b),
                    (None, None) => run,
                };
                if run.clicked() {
                    run_clicked = true;
                }
                if ui.add_enabled(load_block.is_none(), egui::Button::new("Clear form")).clicked() {
                    self.pending_clear = Some(key.clone());
                }
                // SPEC_gui_mr_mt_me_tabs §7: runs block the window.
                if let Ok(p) = &run_plan {
                    if crate::run_note::waits_while_running(&p.argv) {
                        ui.weak(crate::run_note::WAIT_NOTE);
                    }
                }
            });
            self.heights.buttons = ui.cursor().top() - bar_top;
            // The preview and the messages: limited in height, they scroll.
            let details_most = self.heights.details_most(room, has_result, self.result_height);
            let details = egui::ScrollArea::vertical()
                .id_salt(("run details", &key))
                .auto_shrink([false, true])
                .min_scrolled_height(0.0)
                .max_height(details_most)
                .show(ui, |ui| {
            ui.label(format!("Preview: {preview}"));
            if unsorted_cards > 0 {
                ui.weak(format!(
                    "{unsorted_cards} unsorted card{} not part of this command",
                    if unsorted_cards == 1 { " is" } else { "s are" }
                ));
            }
            for line in &binding_lines {
                ui.monospace(format!("  {line}"));
            }
            if let Some(r) = &refusal {
                ui.colored_label(egui::Color32::from_rgb(200, 60, 60), r);
            }
            if let Some(b) = &run_block {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        egui::Color32::from_rgb(220, 165, 0),
                        format!("Run disabled — {b}"),
                    );
                    // Whole-diff review M6: a load block offers its way out.
                    if load_block.is_some()
                        && ui
                            .button(crate::form::secret_file::CANCEL_ALL_LABEL)
                            .clicked()
                    {
                        crate::form::secret_file::cancel_on_form(ctx, sch.cli_name, sub.name);
                    }
                });
            }
            for n in notices.iter().copied().chain(left_out.as_deref()) {
                ui.colored_label(egui::Color32::from_rgb(220, 165, 0), format!("Note: {n}"));
            }
                });

            if copy_posix {
                if let Some(t) = copy_posix_text {
                    ctx.copy_text(t);
                }
            }
            if copy_windows {
                if let Some(t) = copy_windows_text {
                    ctx.copy_text(t);
                }
            }
            if copy_spec {
                if let Some(spec) = &spec_copy {
                    ctx.copy_text(spec.clone());
                }
            }
            // Whole-diff review I1: a confirm taken on this form is stale once
            // a load starts or applies here, or the plan it shows changed
            // (an edit typed while the window is open).
            if self
                .pending_confirm_origin
                .as_ref()
                .is_some_and(|o| o.bin == sch.cli_name && o.sub == sub.name)
            {
                let activity =
                    crate::form::secret_file::registry(ctx).activity(sch.cli_name, sub.name);
                let shown = shown_plan.as_ref().unwrap_or(&run_plan);
                let same = match (&self.pending_confirm_argv, shown) {
                    (Some(p), Ok(now)) => p.plan == *now,
                    _ => false,
                };
                let origin_activity = self.pending_confirm_origin.as_ref().map(|o| o.activity);
                let by_load = load_block.is_some() || origin_activity != Some(activity);
                if by_load || !same {
                    self.pending_confirm_argv = None; // old struct drops → scrub
                    self.pending_confirm_origin = None;
                }
                if by_load {
                    self.confirm_closed_by_load = Some((sch.cli_name, sub.name));
                }
            }
            match self.confirm_closed_by_load {
                Some((b, s)) if b == sch.cli_name && s == sub.name && !run_clicked => {
                    ui.colored_label(
                        egui::Color32::from_rgb(220, 165, 0),
                        crate::form::secret_file::CONFIRM_CLOSED_NOTE,
                    );
                }
                // Run pressed again, or another form is shown.
                Some(_) => self.confirm_closed_by_load = None,
                None => {}
            }
            // A "Replace?" question is stale once the plan it was taken on
            // changed (an edit typed while the window is open).
            if let Some(p) = &self.pending_replace {
                if p.origin.bin == sch.cli_name
                    && p.origin.sub == sub.name
                    && !matches!(&run_plan, Ok(now) if {
                        // Run clears a confirm-gated flag, so compare without it.
                        let ungated = |a: &[String]| -> Vec<String> {
                            a.iter()
                                .filter(|t| !crate::form::invocation::is_confirm_gated_flag(t))
                                .cloned()
                                .collect()
                        };
                        ungated(&p.plan.plan.argv) == ungated(&now.argv)
                    })
                {
                    self.pending_replace = None;
                }
            }
            // The same for a stopped run's message.
            if self.stopped_run.as_ref().is_some_and(|s| {
                s.bin != sch.cli_name
                    || s.sub != sub.name
                    || !matches!(&run_plan, Ok(now) if command_line(now) == s.form_line)
            }) {
                self.stopped_run = None;
            }
            // What the messages need, not what this frame had left for them:
            // else the bar creeps to its height, or never gets there.
            let needed = details.content_size.y;
            let missing = needed.min(details_most) - needed.min(details.inner_rect.height());
            self.heights.bar = ui.cursor().top() - bar_top + missing;
            // Promise hunt 2026-12-24 F3: a result stays only under the form
            // that made it. The plan holds the secrets, so another passphrase
            // counts; an empty key row changes no plan, but Run names it.
            if self.result_of.as_ref().is_some_and(|of| {
                form_block.is_some()
                    || !matches!(&run_plan, Ok(now) if same_command(&of.plan, now))
            }) {
                self.remove_result();
                ctx.request_repaint();
            }
            if run_clicked || self.pending_confirm_argv.is_some() || self.pending_replace.is_some() {
                form_now = run_plan.as_ref().ok().map(|p| PendingConfirm { plan: p.clone() });
            }
            if run_clicked {
                // v0.57.0 reveal auto-hide §4.5-1: a secret is about to be passed
                // to the child (the confirm modal opens masked) — force-mask any
                // latched reveal on Run dispatch so nothing stays revealed
                // behind/around the modal.
                crate::form::secret_widget::clear_revealed_field(ctx);
                // Brian 2026-11-30: a confirm-gated override lasts one Run.
                if run_plan.as_ref().is_ok_and(|p| {
                    p.argv
                        .iter()
                        .any(|t| crate::form::invocation::is_confirm_gated_flag(t))
                }) {
                    if let Some(st) = self.form_state.get_mut(&key) {
                        for (k, v) in st.values.iter_mut() {
                            if crate::form::invocation::is_confirm_gated_flag(k) {
                                *v = crate::schema::FlagValue::Boolean(false);
                            }
                        }
                    }
                }
                if let Ok(plan) = run_plan {
                    let origin = ConfirmOrigin {
                        bin: sch.cli_name,
                        sub: sub.name,
                        activity: crate::form::secret_file::registry(ctx)
                            .activity(sch.cli_name, sub.name),
                    };
                    use crate::form::replace_question::{before_run, BeforeRun};
                    self.stopped_run = None;
                    self.replace_grant = None;
                    match before_run(sch.cli_name, sub.name, sub.flags, &plan.argv) {
                        BeforeRun::Stop(path) => {
                            self.pending_replace = None;
                            // A stopped run shows no earlier run's result.
                            self.clear_result();
                            self.stopped_run = Some(StoppedRun {
                                bin: sch.cli_name,
                                sub: sub.name,
                                form_line: command_line(&plan),
                                path,
                            });
                        }
                        BeforeRun::Ask { paths, .. } if paths.is_empty() => {
                            self.pending_replace = None;
                            self.proceed_run(plan, needs_confirm, origin);
                        }
                        BeforeRun::Ask {
                            paths,
                            pass_replace,
                        } => {
                            let with_replace = self
                                .form_state
                                .get_mut(&key)
                                .filter(|_| pass_replace)
                                .and_then(|st| {
                                    crate::form::replace_question::with_replace(st, |s| {
                                        crate::form::channels::plan(sch, sub, s, &user_env, os).ok()
                                    })
                                });
                            // No plan with `--replace`: no question whose
                            // Replace would run without it.
                            if !pass_replace || with_replace.is_some() {
                                self.pending_replace = Some(PendingReplace {
                                    plan: PendingConfirm { plan },
                                    with_replace: with_replace.map(|plan| PendingConfirm { plan }),
                                    questions:
                                        crate::form::replace_question::ReplaceQuestions::new(paths),
                                    needs_confirm,
                                    origin,
                                });
                            }
                        }
                    }
                }
            }
            if self.pending_clear.as_deref() != Some(&key) || load_block.is_some() {
                self.pending_clear = None;
            } else {
                let modal = egui::Modal::new(egui::Id::new("clear-form")).show(ctx, |ui| {
                    ui.set_max_width(380.0);
                    ui.heading("Clear this form?");
                    ui.label(if self.state_path.is_some() {
                        "Remove this form’s entries and result, including its entries in the saved draft. Files and the shared mr network choice stay unchanged."
                    } else {
                        "Remove this form’s entries and result. Draft saving is off: a draft file from before stays as it is. Files and the shared mr network choice stay unchanged."
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Keep entries").clicked() {
                            return Some(false);
                        }
                        ui.button("Clear entries").clicked().then_some(true)
                    }).inner
                });
                if modal.should_close() || modal.inner.is_some() {
                    self.pending_clear = None;
                }
                if modal.inner == Some(true) {
                    self.clear_form(ctx, sch.cli_name, sub, &key);
                }
            }
        });

        // Another form, another message or another window size: divide the
        // window again at once.
        if self.heights != heights_before {
            ctx.request_repaint();
        }

        // ── v0.40.0 (Item 3): paste-warn read-once ───────────────────────
        // The CentralPanel form rendered above; any secret widget that took an
        // over-threshold paste raised the ctx-data bus flag. `remove_temp`
        // reads AND clears it (so a stale flag can't leak into next frame).
        if ctx.data_mut(|d| {
            d.remove_temp::<bool>(crate::form::secret_widget::paste_warn_id())
                .unwrap_or(false)
        }) {
            self.pending_paste_warn = true;
        }

        // ── The one-click wallet ─────────────────────────────────────────
        // One click runs, with no confirm window, on this thread.
        if let Some(one_click_view::Asked::Run(job)) = asked {
            crate::form::secret_widget::clear_revealed_field(ctx);
            self.drop_questions();
            self.stopped_run = None;
            // A result with cards outlives a press that makes none. It is
            // moved out before the clear, so the ms1 is not copied.
            let earlier = self.one_click.outcome.take().filter(|o| o.cards.is_some());
            self.clear_result();
            form_now = None; // the result belongs to no form
            let program = match crate::path_detect::detect("mnemonic") {
                Detected::Found(path) => Ok(path),
                Detected::NotFound | Detected::Rejected(_) => Err(
                    "`mnemonic` was not found on the search path. Nothing was run.".to_string(),
                ),
            };
            let new = crate::one_click::run(&job, program);
            self.one_click.take_result(earlier, new);
            self.one_click.run_ended();
            self.result_no += 1;
            ctx.request_repaint();
        }
        one_click_view::show_help(ctx, &mut self.one_click);

        // ── "Replace?" questions (Brian 2026-11-23 Q4) ───────────────────
        // One window per question, in form order. Replace goes on to the next
        // question, then to the Run; Go back drops the Run.
        if let Some(path) = self
            .pending_replace
            .as_ref()
            .and_then(|p| p.questions.current().map(str::to_string))
        {
            let mut replace = false;
            let mut go_back = false;
            egui::Window::new("Replace file?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(crate::form::replace_question::question(&path));
                    ui.horizontal(|ui| {
                        replace = ui.button(crate::form::replace_question::REPLACE).clicked();
                        go_back = ui.button(crate::form::replace_question::GO_BACK).clicked();
                    });
                });
            if go_back {
                self.pending_replace = None;
                self.remove_result();
            } else if replace {
                let done = self
                    .pending_replace
                    .as_mut()
                    .is_some_and(|p| p.questions.replace());
                if done {
                    if let Some(p) = self.pending_replace.take() {
                        let plan = match &p.with_replace {
                            Some(r) => {
                                self.replace_grant = Some(ReplaceGrant {
                                    bin: p.origin.bin,
                                    sub: p.origin.sub,
                                    form_line: command_line(&p.plan.plan),
                                    result_no: self.result_no + 1,
                                });
                                r.plan.clone()
                            }
                            None => p.plan.plan.clone(),
                        };
                        self.proceed_run(plan, p.needs_confirm, p.origin.clone());
                    }
                }
            }
        }

        // ── A run stopped on an existing file ────────────────────────────
        if let Some(stopped) = &self.stopped_run {
            let text = crate::form::replace_question::never_replaces(&stopped.path);
            let mut go_back = false;
            egui::Window::new("stopped run")
                .title_bar(false)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(text);
                    go_back = ui.button(crate::form::replace_question::GO_BACK).clicked();
                });
            if go_back {
                self.stopped_run = None;
            }
        }

        // ── Run-confirm modal ────────────────────────────────────────────
        // cycle-15 Lane G (§3.2 E0509-safe consume): `PendingConfirm` now impls
        // `Drop`, so we CANNOT field-destructure the cloned value (E0509 —
        // "cannot move out of type which implements the Drop trait"). Bind the
        // WHOLE struct by a single name (legal for a `Drop` type); the modal
        // reads `pending.argv`/`pending.mask` BY-REF (unchanged below); the Run
        // path passes owned `.clone()`s into the owned `spawn_and_capture`. The
        // cloned `pending` drops at the end of THIS scope on every path (Run /
        // Cancel / modal-still-open) → its `Drop` scrubs the per-frame transient
        // — the residue this cycle closes. DO NOT delete the `Drop` impl to
        // "fix" a borrow error: that silently reverts to the un-scrubbed shape.
        if let Some(pending) = self.pending_confirm_argv.clone() {
            egui::Window::new("Confirm secret-bearing run")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    // Promise hunt 2026-12-24 F5: the command scrolls in what
                    // the window leaves, and the buttons stay below it.
                    let screen = ctx.screen_rect();
                    ui.set_max_width((screen.width() - 48.0).max(0.0));
                    let line = ui.text_style_height(&egui::TextStyle::Body);
                    let command_most = (screen.height() - 7.0 * line - 60.0).max(line);
                    let plan = &pending.plan;
                    egui::ScrollArea::vertical().max_height(command_most).show(ui, |ui| {
                    // DESIGN §A7 (Q1): the dialog stays; when the plan sends a
                    // secret over a private channel its first sentence says
                    // so. No plan carries a secret on argv (policy P1: the
                    // runner refuses a masked token), so a confirm with no
                    // channel-bound secret keeps SPEC §9's plain wording.
                    let prefix = if plan.has_secrets() {
                        secrets::RUN_CONFIRM_PRIVATE_PREFIX
                    } else {
                        secrets::RUN_CONFIRM_MODAL_PREFIX
                    };
                    ui.label(format!(
                        "{prefix}{}:",
                        plan.argv.first().map(String::as_str).unwrap_or("")
                    ));
                    ui.separator();
                    ui.label("Argv:");
                    // No plan's argv carries a secret (policy P1); the mask
                    // is all false and any set bit shows as masked.
                    // A mask shorter than argv fails CLOSED (masked), in
                    // release as in debug (gui-mask-failopen-release).
                    for (i, tok) in plan.argv.iter().enumerate() {
                        let shown = if plan.mask.get(i).copied().unwrap_or(true) {
                            crate::form::invocation::SECRET_MASK
                        } else {
                            tok.as_str()
                        };
                        ui.monospace(format!("  {}", shown));
                    }
                    if plan.has_secrets() {
                        ui.separator();
                        ui.label("Secrets:");
                        for b in &plan.bindings {
                            ui.monospace(format!("  {}", b.line()));
                        }
                    }
                    });
                    ui.separator();
                    // Whole-diff review I1: a load pending on the confirm's
                    // form would change the value after this plan was taken.
                    let origin = self.pending_confirm_origin.clone();
                    let loading = origin.as_ref().is_some_and(|o| {
                        crate::form::secret_file::pending_on_form(ctx, o.bin, o.sub)
                    });
                    if loading {
                        ui.colored_label(
                            egui::Color32::from_rgb(220, 165, 0),
                            format!("Run disabled — {}", crate::form::secret_file::PENDING_BLOCK),
                        );
                    }
                    ui.horizontal(|ui| {
                        let run = ui.add_enabled(!loading, egui::Button::new("Run"));
                        let run = run
                            .on_disabled_hover_text(crate::form::secret_file::PENDING_BLOCK);
                        if run.clicked() {
                            self.pending_confirm_argv = None; // old struct drops → scrub
                            self.pending_confirm_origin = None;
                            spawn_and_capture(self, pending.plan.clone());
                        }
                        if ui.button("Cancel").clicked() {
                            self.pending_confirm_argv = None; // old struct drops → scrub
                            self.pending_confirm_origin = None;
                            self.remove_result();
                        }
                        if let Some(o) = origin.as_ref().filter(|_| loading) {
                            if ui.button(crate::form::secret_file::CANCEL_ALL_LABEL).clicked() {
                                crate::form::secret_file::cancel_on_form(ctx, o.bin, o.sub);
                            }
                        }
                    });
                });
            // `pending` (a full PendingConfirm) drops here on every path → its
            // Drop scrubs the per-frame transient clone.
        }
        if self.result_no != result_before {
            self.result_of = form_now;
        }

        // ── v0.40.0 (Item 3): paste-warn modal ───────────────────────────
        // Informational + non-blocking (the value is already in the field);
        // warns about clipboard managers / paste history. One-shot per
        // trigger — re-fires on the next over-threshold paste.
        if self.pending_paste_warn {
            egui::Window::new("Secret paste warning")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    // G4: the text matches the channel path this OS's Run uses.
                    ui.label(secrets::paste_warn_modal_text(
                        crate::form::channels::current_os(),
                    ));
                    ui.separator();
                    if ui.button("Dismiss").clicked() {
                        self.pending_paste_warn = false;
                    }
                });
        }
    }
}

impl eframe::App for MnemonicGuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }

    fn on_exit(&mut self) {
        if self.tasks.is_some() {
            // A tasks-only session must never write the old draft.
            self.state_path = None;
        }
        tracing::info!("on_exit() called — clean shutdown via wayland close event");
        // ── v0.35.0 Phase-8 wiring: save state.json ──────────────────────
        // ORDER IS LOAD-BEARING (SPEC Decision 4 / R0-r1 I1): save FIRST,
        // then the zeroize sweep below — `zeroize_form_state` blanks every
        // STRING-BEARING value (Text/Dropdown/Path/composite + all slot
        // rows + positionals; Number/Bool/Unset untouched), not just
        // secrets, so sweeping first would persist a gutted form.
        //
        // Construction is BORROW-SIDE (R0-r1 I2 — do NOT mem::take):
        // `redact_for_persistence` returns owned without Clone and
        // `save()`'s internal re-redaction is idempotent, so
        // `self.form_state` stays intact for the sweep. A mem::take would
        // silently turn the sweep into a no-op (secrets never zeroized at
        // exit).
        if let Some(path) = &self.state_path {
            let persisted = self.build_persisted_state();
            if let Err(e) = persistence::save(&persisted, path) {
                tracing::warn!("failed to save state.json to {}: {e}", path.display());
            }
        }
        // SPEC §9: best-effort zeroize sweep on close. Runs AFTER the save
        // above — see the load-bearing order comment there.
        for state in self.form_state.values_mut() {
            secrets::zeroize_form_state(state);
        }
        // cycle-15 Lane G: app-level run holders sit OUTSIDE form_state, so the
        // sweep above never reaches them. Scrub them here for early RAM
        // overwrite at shutdown (matching SecretBuffer's drop-ahead rationale).
        // These holders are NOT serialized (no Serialize on RunResult/
        // PendingConfirm) → order vs the state.json save is moot.
        self.clear_result();
        self.pending_confirm_argv = None;
        drop(self.pending_replace.take()); // its PendingConfirm scrubs on drop
        // SPEC_gui_secret_from_file §4.7: cancel every pending load and
        // zeroize every answer not yet applied.
        self.load_registry.drain();
    }
}

impl MnemonicGuiApp {
    /// Install a finished run's result in place of the old one.
    pub fn set_last_run(&mut self, result: runner::RunResult) {
        self.clear_result();
        self.last_run = Some(result);
        self.result_no += 1;
    }

    fn clear_form(
        &mut self,
        ctx: &egui::Context,
        bin: &str,
        sub: &crate::schema::SubcommandSchema,
        key: &str,
    ) {
        use crate::form::{card_paste, path_picker, secret_file, secret_widget, widget};
        use zeroize::Zeroize;

        self.drop_questions();
        self.stopped_run = None;
        self.clear_result();
        if bin == "mnemonic" && sub.name == "bundle" {
            self.one_click.folder = None;
        }
        secret_file::cancel_on_form(ctx, bin, sub.name);
        secret_widget::clear_revealed_field(ctx);
        if let Some(mut form) = self.form_state.remove(key) {
            let discard = |id: egui::Id| {
                secret_widget::discard_editor_state(ctx, id);
                card_paste::forget(ctx, id);
            };
            let forget = |field: &str, row: usize| {
                let load = secret_file::LoadKey::new(bin, sub.name, field, row);
                secret_file::forget(ctx, &load);
                discard(load.field_id());
            };
            for (field, rows) in &form.secret_widgets {
                if field == crate::form::card_intake::INTAKE_KEY {
                    crate::form::card_intake_widget::forget(ctx, bin, sub.name, rows.len());
                }
                for row in 0..rows.len() {
                    forget(field, row);
                }
            }
            for row in 0..form.slots.rows.len() {
                forget("slot", row);
            }
            for pos in sub.positional_args {
                for row in 0..form.positionals.len() {
                    discard(widget::text_box_id(bin, sub.name, pos.name, Some(row)));
                }
            }
            for flag in sub.flags {
                let count = form.values.iter().filter(|(k, _)| k == flag.name).count();
                for row in 0..count.max(1) {
                    forget(flag.name, row);
                    let index = flag.repeating.then_some(row);
                    let id = widget::text_box_id(bin, sub.name, flag.name, index);
                    discard(id);
                    discard(id.with("seat"));
                    path_picker::forget(ctx, path_picker::field_id(bin, sub.name, flag.name, index));
                }
            }
            if form.tree.is_some() {
                // A new tree uses the node ids again, also those of branches
                // removed before: drop every editor's undo history.
                ctx.data_mut(|d| d.remove_by_type::<egui::text_edit::TextEditState>());
            }
            for (_, value) in &mut form.values {
                widget::zeroize_flag_value(value);
            }
            crate::secrets::zeroize_form_state(&mut form);
        }
        // Do not leave the old draft available until the next autosave tick.
        self.last_saved_snapshot.zeroize();
        if let Some(path) = &self.state_path {
            let draft = self.build_persisted_state();
            self.draft_warning = persistence::save_if_changed(&draft, path, &mut self.last_saved_snapshot)
                .is_err()
                .then(|| "Form cleared in memory. The saved draft could not be updated and may still contain previous entries.".into());
        }
        ctx.request_repaint();
    }

    /// The one way a result goes (a new or refused run, another form or tab,
    /// "Clear result", closing): the captured streams (zeroized by
    /// `RunResult`'s `Drop`), the staged copy, the reveal state and the
    /// message of a failed run go together.
    pub fn clear_result(&mut self) {
        self.last_run = None;
        self.last_run_error = None;
        self.result_of = None; // drops → scrub
        self.one_click.outcome = None; // the ms1 is wiped on drop
        self.one_click.refused = None;
        self.result_removed = false;
        self.reveal_output = false;
        self.copy_warn = None;
    }

    /// Take away a result that no longer belongs to the form, and say so.
    fn remove_result(&mut self) {
        if self.last_run.is_some() {
            self.clear_result();
            self.result_removed = true;
        }
    }

    /// Drop the open questions: what they would run belongs to the form that
    /// asked, and its result would stand under the one now shown.
    fn drop_questions(&mut self) {
        self.pending_confirm_argv = None; // drops → scrub
        self.pending_confirm_origin = None;
        self.pending_replace = None;
    }

    /// Show `tab`; a result and a question belong to the form that made them.
    fn choose_tab(&mut self, tab: CliTab) {
        if self.app_state.active_tab != tab {
            self.clear_result();
            self.drop_questions();
            self.app_state.active_tab = tab;
        }
    }

    /// Show the form `sub` of `tab`; see [`Self::choose_tab`].
    fn choose_form(&mut self, tab: CliTab, sub: &str) {
        if self.active_subcommand.get(&tab).map(String::as_str) != Some(sub) {
            self.clear_result();
            self.drop_questions();
            self.active_subcommand.insert(tab, sub.to_string());
        }
    }

    /// Whether the output pane's "reveal" box is ticked (tests).
    pub fn output_revealed(&self) -> bool {
        self.reveal_output
    }

    /// Whether a Copy-bearer-text buffer is pending (tests).
    pub fn copy_warn_pending(&self) -> bool {
        self.copy_warn.is_some()
    }

    /// The app's pending-load registry (test 24 checks `on_exit` drains it).
    pub fn load_registry(&self) -> &crate::form::secret_file::LoadRegistry {
        &self.load_registry
    }
}

/// Render the subprocess exit-code line in the output panel.
///
/// Text and colour come from [`crate::exit_badge::classify_run`], which decodes
/// the constellation's exit codes bit by bit (`SPEC_constellation_exit_codes.md`
/// rev 5, R12) for a binary whose `--help` ends with the R11 legend, reads an
/// older binary by the old per-command codes, and shows the number undecoded
/// when the binary could not be asked (§7j). It says nothing about whether
/// output exists. Amber also marks 130 (stopped).
///
/// Amber (220, 165, 0) is the warning colour of archetype_form.rs /
/// slot_editor.rs; red (220, 60, 60) the error red of the subprocess-error
/// line; green (60, 180, 75) sits in the same chroma band.
///
/// A run that ended with 0 and said something against a key card is amber too
/// ([`crate::tie_note`]); a line `UNVERIFIED:` comes first.
fn render_exit_badge(ui: &mut egui::Ui, result: &runner::RunResult, on_ties: &crate::tie_note::TieNote) {
    use crate::exit_badge::{classify_run, unverified_pass, BadgeKind};
    let unverified = unverified_pass(result.exit_code, &result.exit_scheme, &result.stderr);
    if let Some(line) = on_ties.exit_line().filter(|_| result.exit_code == Some(0) && !unverified) {
        ui.colored_label(egui::Color32::from_rgb(220, 165, 0), line);
        return;
    }
    let badge = classify_run(
        &result.argv,
        result.exit_code,
        result.signal,
        &result.exit_scheme,
        &result.stderr,
    );
    match badge.kind {
        BadgeKind::Plain => {
            ui.label(badge.text);
        }
        BadgeKind::VerifyMe | BadgeKind::Stopped | BadgeKind::Corrected => {
            ui.colored_label(egui::Color32::from_rgb(220, 165, 0), badge.text);
        }
        BadgeKind::Repaired => {
            ui.colored_label(egui::Color32::from_rgb(60, 180, 75), badge.text);
        }
        BadgeKind::Failed => {
            ui.colored_label(egui::Color32::from_rgb(220, 60, 60), badge.text);
        }
    }
}

/// What the run says of key cards and the wallet they name, above the output:
/// whole, whatever is switched off, and never below a long list of addresses.
/// Left out only where the same lines are the first of the output anyway.
fn render_tie_lines(
    ui: &mut egui::Ui,
    result: &runner::RunResult,
    on_ties: &crate::tie_note::TieNote,
    show_stdout: bool,
    show_stderr: bool,
) {
    let secrecy = crate::output_secrecy::classify(&result.argv);
    let stderr_first = show_stderr
        && !secrecy.mask_stderr
        && (result.stdout.is_empty() || !show_stdout)
        && result.exit_code != Some(0);
    if on_ties.lines.is_empty() || stderr_first {
        return;
    }
    let text = on_ties.lines.join("\n");
    let label = egui::RichText::new(text).monospace();
    if on_ties.warns || on_ties.not_compared || result.exit_code != Some(0) {
        ui.label(label.color(egui::Color32::from_rgb(220, 165, 0)));
    } else {
        ui.label(label);
    }
}

/// A Run waiting on its "Replace?" questions (`form::replace_question`).
struct PendingReplace {
    plan: PendingConfirm,
    /// The plan that Replace runs, for a program that needs `--replace`.
    with_replace: Option<PendingConfirm>,
    questions: crate::form::replace_question::ReplaceQuestions,
    needs_confirm: bool,
    origin: ConfirmOrigin,
}

/// A Run stopped before it started: the file at `path` is never replaced.
struct StoppedRun {
    bin: &'static str,
    sub: &'static str,
    /// [`command_line`] of the form at the click.
    form_line: String,
    path: String,
}

/// The one Run that Replace gave `--replace`.
struct ReplaceGrant {
    bin: &'static str,
    sub: &'static str,
    /// [`command_line`] of the form at the click, without `--replace`.
    form_line: String,
    /// `result_no` of that run's result.
    result_no: u64,
}

/// A plan's command line with its secrets masked: tells whether the form still
/// names the same command, and holds no secret.
fn command_line(p: &crate::form::channels::RunPlan) -> String {
    render_copy_command_masked(&p.argv, &p.mask, ShellFlavor::Posix)
}

/// Do two plans run the same command with the same secrets? A Run clears a
/// confirm-gated flag, so that one does not count.
fn same_command(a: &crate::form::channels::RunPlan, b: &crate::form::channels::RunPlan) -> bool {
    let gated = |t: &&String| !crate::form::invocation::is_confirm_gated_flag(t);
    a.argv.iter().filter(gated).eq(b.argv.iter().filter(gated))
        && a.stdin == b.stdin
        && a.env == b.env
        && a.fds == b.fds
}

/// Where a pending Run confirm was taken (whole-diff review I1).
#[derive(Clone, Debug)]
struct ConfirmOrigin {
    bin: &'static str,
    sub: &'static str,
    /// [`crate::form::secret_file::LoadRegistry::activity`] at the click.
    activity: u64,
}

/// Run a planned invocation (DESIGN secret channels §A4.2): the plan's argv,
/// env, stdin (a secret, or the tree-mode spec JSON for `--spec -`) and pipe
/// payloads, through `runner::run_plan`.
///
/// **SYNCHRONOUS-COMPLETION / populated-pane contract (SPEC §6.5,
/// `gui_example_tutorial`).** This fn runs the subprocess to completion
/// INSIDE the Run-click frame (`runner::run_plan` blocks), so
/// `app.last_run` / `app.last_run_error` is populated the same frame the
/// click lands. The GUI tutorial book's snapshot corpus depends on this:
/// its harness pins a per-step `SAME-FRAME-COMPLETION` assertion
/// (`last_run.is_some()` right after the single Run-click `step()`,
/// before any further frames). If you are making this runner ASYNC
/// (spinner / cancel-button UX), STOP — weakening the populated-pane
/// contract is a reserved USER decision, not an implementation choice
/// (SPEC §4 STOP menu; the seeded-`last_run` "fix" in the harness is
/// exactly the downgrade the user reserved). See
/// `mnemonic-toolkit/docs/manual-gui/design/SPEC_gui_example_tutorial.md`.
fn spawn_and_capture(app: &mut MnemonicGuiApp, plan: crate::form::channels::RunPlan) {
    // Whatever becomes of this run, the old result goes first.
    app.clear_result();
    if plan.argv.is_empty() {
        return;
    }
    // SPEC §B.8 class 1: detect-missing-binary path — surface a friendly
    // error rather than crashing.
    // Final review M12: resolve the binary ONCE; the G1 `--version` probe,
    // the exit-code scheme probe and the run all use this one file, so no
    // platform lookup rule (e.g. Windows' application directory first) can
    // make them read different binaries.
    let bin = &plan.argv[0];
    let program = match crate::path_detect::detect(bin) {
        Detected::Found(path) => path,
        Detected::NotFound | Detected::Rejected(_) => {
            app.last_run_error = Some(format!("`{}` not found on $PATH", bin));
            return;
        }
    };
    let program_str = program.to_string_lossy().into_owned();
    // G1 (bug hunt 2026-11-25): a run goes only to a binary that reports the
    // pinned version or newer — an older CLI can take
    // `@env:MNEMONIC_GUI_S<i>` (or `-`) literally as the secret itself, and
    // makes cards the current releases do not read. The gate never alters the
    // plan; a refusal spawns nothing.
    let mut reported = String::new();
    let gate = crate::cli_version::gate_run(&plan, |_| {
        let said = crate::cli_version::probe(&program_str)?;
        reported.clone_from(&said);
        Ok(said)
    });
    if let Err(why) = gate {
        app.last_run_error = Some(format!("Run refused — {why}"));
        return;
    }
    // DESIGN (secret channels) §A4.4/§A6: the runner scrubs inherited
    // MNEMONIC_GUI_* variables, sets the plan's, writes stdin and the pipe
    // payloads (write ends closed before spawn). The result carries the
    // plan's display mask.
    // Exit-code spec §7j: the result carries the exit-code scheme the binary
    // speaks (its `--help` ends with the R11 legend, or not), probed once per
    // binary, so the badge never reads an old code as a new sum.
    match runner::run_plan_decoded(&plan, &program) {
        Ok(mut result) => {
            let pinned = crate::cli_version::pinned_version_for(bin);
            result.notes.extend(pinned.and_then(|p| crate::cli_version::newer_note(p, &reported)));
            app.set_last_run(result);
        }
        Err(e) => app.last_run_error = Some(e.to_string()),
    }
}

// `default_value_for_flag` migrated to `widget::default_flag_value_for`
// in v0.2 Phase B.1 (centralized for use by `render_with_dispatch`).
