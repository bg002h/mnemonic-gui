//! gui-version-check-secretless-runs: an old CLI first on `$PATH` is refused on
//! EVERY Run, not only on one that carries a secret.
#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::schema::FormState;

const CARD: [&str; 2] = [
    "md1ferkvqspqpm66zzqqvp6v623p2sg4z52329g4z52329g4z52329g4z52329g4z52329g4z52329g4ze6y2gmx0r9xpr",
    "md1ferkvqs2329g4z52sqjdfdkdzdssxt9fh54wh8vsp2jdghv74kq2e9prxaxy2xnj2ng8vcrq7u7r9c0yhs2",
];

/// `md decode` of a public card with an `md` that reports `version` as the whole
/// `$PATH`. (nextest runs each row in its own process.)
fn md_decode(version: &str) -> (Option<String>, String) {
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
    let st = PersistedState { show_stdout: true, ..Default::default() };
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
    let st = h.state();
    let out = st
        .last_run
        .as_ref()
        .map(|r| String::from_utf8_lossy(&r.stdout).into_owned())
        .unwrap_or_default();
    (st.last_run_error.clone(), out)
}

#[test]
fn a_public_run_with_an_old_cli_is_refused() {
    let (err, out) = md_decode("md 0.1.0");
    let err = err.expect("refused");
    assert!(err.starts_with("Run refused") && err.contains("older than the pinned md "), "{err}");
    assert!(!err.contains("secret"), "a public run's refusal talks of no secret: {err}");
    assert!(out.is_empty(), "the old program ran: {out}");
}

#[test]
fn a_public_run_with_the_pinned_cli_runs() {
    let pinned = mnemonic_gui::cli_version::pinned_version_for("md").unwrap();
    let (err, out) = md_decode(pinned);
    assert_eq!(err, None);
    assert_eq!(out, "OUTPUT-OF-md\n");
}
