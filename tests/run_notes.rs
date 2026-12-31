//! What the window itself says under a result.
#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::cli_version::{newer_note, pinned_version_for};
use mnemonic_gui::form::channels::RunPlan;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::{run_plan, RunResult};
use mnemonic_gui::schema::FormState;

const CARD: [&str; 2] = [
    "md1ferkvqspqpm66zzqqvp6v623p2sg4z52329g4z52329g4z52329g4z52329g4z52329g4z52329g4ze6y2gmx0r9xpr",
    "md1ferkvqs2329g4z52sqjdfdkdzdssxt9fh54wh8vsp2jdghv74kq2e9prxaxy2xnj2ng8vcrq7u7r9c0yhs2",
];

/// The window after a Run of `md decode` of a public card with an `md` that
/// reports `version` as the whole `$PATH`. (nextest runs each row in its own
/// process.)
fn md_decode(version: &str, show: bool) -> Harness<'static, MnemonicGuiApp> {
    let d = tempfile::tempdir().unwrap();
    let md = d.path().join("md");
    std::fs::write(
        &md,
        format!("#!/bin/sh\nif [ \"$1\" = --version ]; then echo '{version}'; exit 0; fi\necho OUTPUT-OF-md\n"),
    )
    .unwrap();
    std::fs::set_permissions(&md, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("PATH", d.path());
    std::env::set_var("HOME", d.path());

    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let found = AppState {
        mnemonic_detect: f("/nonexistent-v/mnemonic"),
        md_detect: f("/nonexistent-v/md"),
        ms_detect: f("/nonexistent-v/ms"),
        mk_detect: f("/nonexistent-v/mk"),
        mr_detect: f("/nonexistent-v/mr"),
        mt_detect: f("/nonexistent-v/mt"),
        me_detect: f("/nonexistent-v/me"),
        active_tab: CliTab::Md,
    };
    let st = PersistedState {
        show_stdout: show,
        show_stderr: show,
        ..Default::default()
    };
    let mut app = MnemonicGuiApp::new_headless(found, Some(st), None);
    app.app_state.active_tab = CliTab::Md;
    app.active_subcommand.insert(CliTab::Md, "decode".to_string());
    let form = FormState {
        positionals: CARD.iter().map(|c| c.to_string()).collect(),
        ..Default::default()
    };
    app.form_state.insert("md:decode".into(), form);
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h.get_by_label("Run").click();
    h.run();
    h
}

fn notes(h: &Harness<'static, MnemonicGuiApp>) -> Vec<String> {
    let st = h.state();
    assert_eq!(st.last_run_error, None);
    st.last_run.as_ref().expect("a result").notes.clone()
}

#[test]
fn newer_note_names_both_versions() {
    let note = newer_note("md 0.28.0", "md 0.29.1\n").expect("a note");
    assert!(note.contains("version 0.29.1"), "{note}");
    assert!(note.contains("newer than the 0.28.0"), "{note}");
}

#[test]
fn no_note_for_the_pinned_an_older_or_another_program() {
    for said in ["md 0.28.0", "md 0.28.0 (abc1234)", "md 0.27.9", "mk 9.0.0", ""] {
        assert_eq!(newer_note("md 0.28.0", said), None, "{said:?}");
    }
    let alpha = "mr 0.1.0-alpha.7";
    assert!(newer_note(alpha, "mr 0.1.0-alpha.8").is_some());
    assert!(newer_note(alpha, "mr 0.2.0-dev").is_some());
    assert_eq!(newer_note(alpha, "mr 0.1.0-dev (ee692025)"), None, "older, whatever the order says");
}

#[test]
fn a_newer_program_is_named_under_the_result() {
    for show in [true, false] {
        let h = md_decode("md 999.0.0", show);
        assert_eq!(notes(&h).len(), 1, "show {show}");
        assert!(
            h.query_by_label_contains("newer than the").is_some(),
            "the note is on the screen, show {show}"
        );
    }
}

#[test]
fn the_pinned_program_gets_no_note() {
    let h = md_decode(pinned_version_for("md").unwrap(), true);
    assert_eq!(notes(&h), Vec::<String>::new());
}

/// Run `argv` with 1 MiB, far more than a pipe holds, on stdin.
fn fed(argv: &[&str]) -> RunResult {
    let mut plan = RunPlan::plain(argv.iter().map(|a| a.to_string()).collect());
    plan.stdin = Some(zeroize::Zeroizing::new(vec![b'x'; 1024 * 1024]));
    run_plan(&plan).expect("a failed write is not an error")
}

#[test]
fn an_unread_secret_is_said() {
    if !std::path::Path::new("/bin/true").exists() {
        return;
    }
    let r = fed(&["/bin/true"]);
    assert_eq!(r.exit_code, Some(0));
    assert_eq!(r.notes.len(), 1, "{:?}", r.notes);
    let note = &r.notes[0];
    assert!(
        note.starts_with("`/bin/true` stopped reading before this window had sent everything ("),
        "{note}"
    );
    assert!(!note.contains("xxx"), "the note holds the input");
}

#[test]
fn a_secret_that_was_read_gives_no_note() {
    let r = fed(&["/bin/sh", "-c", "/bin/cat >/dev/null"]);
    assert_eq!(r.exit_code, Some(0));
    assert_eq!(r.notes, Vec::<String>::new());
}
