//! Window contract for the first task page. The test process has no display,
//! saved workspace, wallet, node or real device. The seven stand-ins answer
//! identity probes only. This exercises the app, not a second implementation.
#![cfg(all(feature = "gui", target_os = "linux"))]

use egui::accesskit::Role;
use egui_kittest::{
    kittest::{by, Queryable},
    Harness,
};
use mnemonic_gui::{
    app::{AppState, CliTab},
    app_window::MnemonicGuiApp,
    cli_version::pinned_version_for,
    exit_badge::CodeScheme,
    path_detect::Detected,
    persistence::{PersistedState, SCHEMA_VERSION},
    runner::RunResult,
    schema::{FlagValue, FormState},
};
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};
use tempfile::TempDir;

const HOME: &str = "What do you want to do?";
const TOOLS: &str = "Seven tools";
const BACK: &str = "Back to tasks";
const OLD: &str = "Current forms";
const READ: &str = "Read a damaged backup";
const POLICY: &str = "Set up a shared wallet";
const TX: &str = "Check a transaction before storing it";
const FIRST: &str = "Which card is this?";
const WARNING: &str = concat!(
    "Public keys and addresses can reveal wallet activity. ",
    "Keep words, shares, passwords and private keys out of this desk."
);
const END: &str = "End this job? Unsaved results will be lost. Files already kept will remain.";
const MARK: &str = "previous-public-example";
const NAMES: [&str; 7] = ["md", "me", "mk", "mnemonic", "mr", "ms", "mt"];
const TILES: [&str; 10] = [
    READ,
    "Prepare a backup I can test",
    "Find my old wallet",
    POLICY,
    "Create or extend a Refugium",
    "Use the papers someone left me",
    TX,
    "Compare a backup with a device display",
    "Prepare files for a plate maker",
    "Check a specific claim",
];

// Before the switch lands, exercise the actual existing window, so these
// tests build and fail on observable behavior. Rust selects the inherent
// constructor as soon as it exists. The default-window control must still
// show the original forms then.
pub trait BeforeTaskWindow {
    fn new_headless_tasks(
        state: AppState,
        loaded: Option<PersistedState>,
        path: Option<PathBuf>,
    ) -> Self;
}
impl BeforeTaskWindow for MnemonicGuiApp {
    fn new_headless_tasks(
        state: AppState,
        loaded: Option<PersistedState>,
        path: Option<PathBuf>,
    ) -> Self {
        Self::new_headless(state, loaded, path)
    }
}

type Window = Harness<'static, MnemonicGuiApp>;
struct Screen {
    h: Window,
    _tools: TempDir,
}
enum Mt {
    Present,
    Absent,
    TooOld,
}
fn window(tasks: bool, mt: Mt, loaded: Option<PersistedState>) -> Screen {
    let tools = tempfile::tempdir().unwrap();
    let found = |name: &str| {
        if name == "mt" && matches!(mt, Mt::Absent) {
            return Detected::NotFound;
        }
        let p = tools.path().join(name);
        let banner = if name == "mt" && matches!(mt, Mt::TooOld) {
            "mt 0.0.1"
        } else {
            pinned_version_for(name).unwrap()
        };
        let script = format!(
            r#"#!/bin/sh
case "$1" in
    --version) echo '{banner}' ;;
    gui-schema) echo '{{"cli":"{name}"}}' ;;
    --help) echo 'Usage: {name}' ;;
    *) exit 64 ;;
esac
"#
        );
        fs::write(&p, script).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
        Detected::Found(p)
    };
    let state = AppState {
        mnemonic_detect: found("mnemonic"),
        md_detect: found("md"),
        me_detect: found("me"),
        ms_detect: found("ms"),
        mk_detect: found("mk"),
        mr_detect: found("mr"),
        mt_detect: found("mt"),
        active_tab: CliTab::Mnemonic,
    };
    let app = if tasks {
        MnemonicGuiApp::new_headless_tasks(state, loaded, None)
    } else {
        MnemonicGuiApp::new_headless(state, loaded, None)
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(1500., 1550.))
        .with_max_steps(64)
        .build_state(
            |ctx, app: &mut MnemonicGuiApp| {
                app.ui(ctx);
                ctx.output(|o| {
                    for cmd in &o.commands {
                        if let egui::OutputCommand::OpenUrl(url) = cmd {
                            let target = url.url.to_ascii_lowercase();
                            assert!(
                                !(target.starts_with("http:") || target.starts_with("https:")),
                                "the desk opened a remote URL"
                            );
                        }
                    }
                });
            },
            app,
        );
    h.run();
    Screen { h, _tools: tools }
}
fn start() -> Screen {
    window(true, Mt::Present, None)
}
fn words(h: &Window) -> Vec<String> {
    h.query_all(by())
        .flat_map(|n| [n.label(), n.value()])
        .flatten()
        .collect()
}
fn says(h: &Window, text: &str) -> bool {
    words(h).join(" ").contains(text)
}
fn require(h: &Window, text: &str) {
    assert!(says(h, text), "required screen text missing: {text}");
}
fn click(h: &mut Window, what: &str) {
    let node = h
        .query_all_by_label(what)
        .find(|n| n.is_clickable() && !n.is_disabled())
        .unwrap_or_else(|| panic!("no active control: {what}"));
    node.click();
    h.run();
}
fn available(h: &Window, what: &str) -> bool {
    h.query_all_by_label(what)
        .any(|n| n.is_clickable() && !n.is_disabled())
}
fn no_entry(h: &Window) {
    assert!(
        !h.query_all(by()).any(|n| matches!(
            n.role(),
            Role::TextInput | Role::MultilineTextInput | Role::PasswordInput
        )),
        "text entry before desk selection"
    );
}
fn public_task(h: &mut Window, task: &str) {
    if available(h, "Public records") {
        click(h, "Public records");
    }
    click(h, task);
}
fn version(tool: &str) -> &str {
    pinned_version_for(tool)
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
}

#[test]
fn task_switch_is_opt_in_and_documented() {
    // --help always exits before opening the real desktop.
    let out = Command::new(env!("CARGO_BIN_EXE_mnemonic-gui"))
        .args(["--tasks", "--help"])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .unwrap();
    assert!(out.status.success(), "--tasks not accepted");
    assert!(String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .any(|w| w == "--tasks"));
}

#[test]
fn without_the_switch_the_current_forms_still_open() {
    let w = window(false, Mt::Present, None);
    assert!(!says(&w.h, HOME));
    require(&w.h, "Pinned:");
    require(&w.h, "Run");
}

#[test]
fn home_names_both_desks_before_accepting_anything() {
    let mut w = start();
    let h = &mut w.h;
    require(h, HOME);
    require(h, "Public records");
    require(h, WARNING);
    require(h, "Private work on an offline computer");
    no_entry(h);
    h.input_mut().events.push(egui::Event::Paste(MARK.into()));
    h.input_mut().dropped_files.push(egui::DroppedFile {
        name: MARK.into(),
        bytes: Some(MARK.as_bytes().into()),
        ..Default::default()
    });
    h.run();
    require(h, HOME);
    assert!(!says(h, MARK));
    no_entry(h);
    assert!(h.state().last_run.is_none());
}

#[test]
fn home_has_all_ten_jobs_and_starting_points() {
    let w = start();
    for tile in TILES {
        require(&w.h, tile)
    }
    require(&w.h, "I’m starting with…");
    assert!(available(&w.h, TOOLS));
}

#[test]
fn current_forms_are_still_reachable_when_idle() {
    let mut w = start();
    click(&mut w.h, OLD);
    require(&w.h, "Pinned:");
    require(&w.h, "Run");
    assert!(!says(&w.h, HOME));
}

#[test]
fn index_names_all_programs_in_order_with_versions_and_manuals() {
    let mut w = start();
    let h = &mut w.h;
    click(h, TOOLS);
    let text = words(h);
    let mut start = 0;
    let mut rows = Vec::new();
    for bin in NAMES {
        let offset = text[start..]
            .iter()
            .position(|line| {
                line.split_whitespace()
                    .next()
                    .is_some_and(|s| s.trim_end_matches(':') == bin)
            })
            .unwrap_or_else(|| panic!("missing or misplaced program: {bin}"));
        rows.push(start + offset);
        start += offset + 1;
    }
    rows.push(text.len());
    for (bin, bounds) in NAMES.iter().zip(rows.windows(2)) {
        let row = text[bounds[0]..bounds[1]].join(" ");
        assert!(row.contains(version(bin)), "wrong version beside {bin}");
    }
    let all = text.join(" ").to_lowercase();
    assert!(all.contains("installed") && all.contains("required"));
    assert_eq!(
        h.query_all_by_label("Manual")
            .filter(|n| n.is_clickable() && !n.is_disabled())
            .count(),
        NAMES.len()
    );
    click(h, BACK);
    require(h, HOME);
    no_entry(h);
}

#[test]
fn old_command_search_finds_its_task_and_clears_on_back() {
    let mut w = start();
    let h = &mut w.h;
    click(h, TOOLS);
    h.get_by_role(Role::TextInput).type_text("verify-message");
    h.run();
    require(h, "Check a specific claim");
    assert!(!says(h, TX), "an unrelated task survived the search");
    click(h, BACK);
    require(h, HOME);
    click(h, TOOLS);
    assert!(
        h.get_by_role(Role::TextInput)
            .value()
            .unwrap_or_default()
            .is_empty(),
        "search carried into next visit"
    );
}

#[test]
fn a_manual_is_local_and_matches_the_selected_tool_or_says_it_is_missing() {
    let mut w = start();
    let h = &mut w.h;
    click(h, TOOLS);
    h.query_all_by_label("Manual")
        .next()
        .expect("no Manual in the index")
        .click();
    h.run();
    // md is first. No manual at a different version and no online fallback.
    let fallback = format!("Manual unavailable. Required version {}.", version("md"));
    assert!(
        says(h, &fallback) || (says(h, "md encode") && says(h, version("md"))),
        "neither the md manual nor the version-specific absence message appeared"
    );
}

fn mt_unavailable(mt: Mt, found: &str) {
    let mut w = window(true, mt, None);
    let h = &mut w.h;
    click(h, TOOLS);
    require(
        h,
        &format!(
            "mt unavailable. Need {}. Found {found}. Choose installation.",
            version("mt")
        ),
    );
    click(h, BACK);
    require(h, TX);
    if available(h, TX) {
        // A task can explain its own refusal, but cannot accept a transaction.
        public_task(h, TX);
        require(h, "mt unavailable.");
        no_entry(h);
        assert!(!available(h, "Inspect offline"));
        if !says(h, HOME) {
            click(h, BACK);
        }
    }
    // A global "something is missing" stop is wrong. This route uses other tools.
    public_task(h, POLICY);
    require(h, "Whose key is whose?");
}

#[test]
fn missing_mt_stops_only_its_own_work() {
    mt_unavailable(Mt::Absent, "missing");
}

#[test]
fn old_mt_is_not_reported_as_installed_at_the_required_version() {
    mt_unavailable(Mt::TooOld, "0.0.1");
}

#[test]
fn an_active_jobs_index_does_not_switch_desks_or_open_the_old_forms() {
    let mut w = start();
    let h = &mut w.h;
    public_task(h, READ);
    require(h, FIRST);
    click(h, TOOLS);
    require(h, "Manual");
    assert!(!available(h, OLD));
    assert!(!available(h, "Run"));
    let dismiss = ["Close", BACK, "Back", "Close index"]
        .into_iter()
        .find(|label| available(h, label))
        .expect("a way to dismiss the tool index");
    click(h, dismiss);
    require(h, FIRST);
}

fn close_sheet(h: &mut Window) {
    let action = ["Close", "Finish", "End job", BACK]
        .into_iter()
        .find(|name| available(h, name))
        .expect("a way to end the job");
    click(h, action);
    require(h, END);
    assert!(available(h, "End job") && available(h, "Return"));
}

#[test]
fn returning_keeps_the_job_but_ending_it_starts_the_next_one_empty() {
    let mut w = start();
    let h = &mut w.h;
    public_task(h, READ);
    require(h, FIRST);
    close_sheet(h);
    click(h, "Return");
    require(h, FIRST);
    assert!(!says(h, END));

    // Supply a harmless old result through the same hook as the original
    // output pane. No wallet action or actual record is needed for step one.
    h.state_mut().set_last_run(RunResult {
        argv: vec!["md".into(), "inspect".into()],
        mask: vec![false; 2],
        exit_code: Some(0),
        signal: None,
        exit_scheme: CodeScheme::Bits,
        stdout: MARK.as_bytes().to_vec(),
        stderr: vec![],
        notes: vec![],
    });
    assert!(h.state().last_run.is_some());
    close_sheet(h);
    click(h, "End job");
    require(h, HOME);
    assert!(h.state().last_run.is_none());
    assert!(!says(h, MARK));
    public_task(h, POLICY);
    require(h, "Whose key is whose?");
    assert!(!says(h, FIRST) && !says(h, MARK));
    assert!(h.state().last_run.is_none());
}

fn old_draft() -> PersistedState {
    let mut draft = PersistedState {
        schema_version: SCHEMA_VERSION,
        last_cli_tab: "mt".into(),
        ..Default::default()
    };
    draft
        .last_subcommand_per_tab
        .insert("mt".into(), "encode".into());
    draft.form_state_per_subcommand.insert(
        "mt:encode".into(),
        FormState::from_pairs([("--to-label", FlagValue::Text(MARK.into()))]),
    );
    draft
}

#[test]
fn previously_saved_records_do_not_fill_a_new_task() {
    let mut w = window(true, Mt::Present, Some(old_draft()));
    let h = &mut w.h;
    assert!(!says(h, MARK), "draft already shown before choosing a task");
    require(h, HOME);
    public_task(h, TX);
    require(h, "What did I receive?");
    assert!(!says(h, MARK));
    assert!(h.state().last_run.is_none());
}
