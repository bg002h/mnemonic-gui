//! Journey 2026-12-23 i6: a secret result does not outlive its place on the
//! screen. Whatever drops or replaces it (a new run, a refused run, another
//! form or tab, "Clear result", closing) also drops the staged copy and turns
//! "reveal" off, so no button can copy a result that is no longer shown.
#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::{self, FormState};

const NEEDLE: &str = "NEEDLE-ENTROPY-0123";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

type Window = Harness<'static, MnemonicGuiApp>;

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/nonexistent-i6/mnemonic"),
        md_detect: f("/nonexistent-i6/md"),
        ms_detect: f("/nonexistent-i6/ms"),
        mk_detect: f("/nonexistent-i6/mk"),
        mr_detect: f("/nonexistent-i6/mr"),
        mt_detect: f("/nonexistent-i6/mt"),
        me_detect: f("/nonexistent-i6/me"),
        active_tab: CliTab::Ms,
    }
}

/// A folder that is the whole `$PATH`, with `ms` in it when a text is given.
/// (nextest runs each row in its own process.)
fn only_program(ms: Option<&str>) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    if let Some(text) = ms {
        let p = d.path().join("ms");
        std::fs::write(&p, text).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::env::set_var("PATH", d.path());
    std::env::set_var("HOME", d.path());
    d
}

/// The `ms <sub>` form with a secret result on the screen, revealed, and the
/// question of "Copy stdout" standing.
fn staged(sub: &str) -> Window {
    let st = PersistedState { show_stdout: true, show_stderr: true, ..Default::default() };
    let mut app = MnemonicGuiApp::new_headless(found(), Some(st), None);
    app.app_state.active_tab = CliTab::Ms;
    app.active_subcommand.insert(CliTab::Ms, sub.to_string());
    if sub == "decode" {
        let mut form = FormState::default();
        form.secret_widgets.insert("positional:ms1".into(), vec![SecretLineEdit::from_text(MS1)]);
        app.form_state.insert("ms:decode".into(), form);
    }
    app.set_last_run(RunResult {
        argv: vec!["ms".into(), "decode".into()],
        mask: vec![false; 2],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: NEEDLE.as_bytes().to_vec(),
        stderr: Vec::new(),
        notes: Vec::new(),
    });
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h.get_by_label("reveal").click();
    h.run();
    h.get_by_label("Copy stdout").click();
    h.run();
    assert!(h.state().copy_warn_pending() && h.state().output_revealed(), "the staged start");
    assert!(h.query_by_label("Copy anyway").is_some(), "the question stands");
    h
}

/// Nothing of the old result is left, and no button can still copy it.
fn gone(h: &mut Window) {
    if let Some(b) = h.query_by_label("Copy anyway") {
        b.click();
        h.step();
        let copied = h.output().platform_output.commands.iter().any(|c| {
            matches!(c, egui::OutputCommand::CopyText(t) if t.contains(NEEDLE))
        });
        panic!("the copy question still stands; the old result copied: {copied}");
    }
    assert!(!h.state().copy_warn_pending(), "a copy is still staged");
    assert!(!h.state().output_revealed(), "reveal is still on");
    assert!(h.query_by_label_contains(NEEDLE).is_none(), "the old result is still shown");
}

fn press_run(h: &mut Window) {
    h.get_by_label("Run").click();
    h.run();
}

fn error(h: &Window) -> String {
    h.state().last_run_error.clone().unwrap_or_default()
}

#[test]
fn i6_a_run_without_its_program_drops_the_old_result() {
    let _d = only_program(None);
    let mut h = staged("encode");
    press_run(&mut h);
    assert!(error(&h).contains("not found"), "{:?}", error(&h));
    gone(&mut h);
}

#[test]
fn i6_a_run_refused_for_its_version_drops_the_old_result() {
    let _d = only_program(Some("#!/bin/sh\necho ms 0.0.1\n"));
    let mut h = staged("decode");
    press_run(&mut h);
    // The confirm window's own Run.
    h.query_all_by_label("Run").last().unwrap().click();
    h.run();
    assert!(error(&h).contains("Run refused"), "{:?}", error(&h));
    gone(&mut h);
}

#[test]
fn i6_a_run_that_cannot_start_drops_the_old_result() {
    let _d = only_program(Some("#!/nonexistent-i6/sh\n"));
    let mut h = staged("encode");
    press_run(&mut h);
    assert!(!error(&h).is_empty() && h.state().last_run.is_none());
    gone(&mut h);
}

#[test]
fn i6_a_new_run_drops_the_old_result() {
    // Every Run asks for the version first.
    let _d = only_program(Some("#!/bin/sh\necho ms 99.0.0\n"));
    let mut h = staged("encode");
    press_run(&mut h);
    assert!(h.state().last_run.is_some(), "{:?}", error(&h));
    gone(&mut h);
}

#[test]
fn i6_another_tab_drops_the_result() {
    let mut h = staged("encode");
    h.get_by_label("md").click();
    h.run();
    assert!(h.state().app_state.active_tab == CliTab::Md);
    gone(&mut h);
}

#[test]
fn i6_another_form_drops_the_result() {
    let mut h = staged("encode");
    let verify = schema::ms::SCHEMA.subcommands.iter().find(|s| s.name == "verify").unwrap();
    h.query_all_by_role(Role::ComboBox).next().unwrap().click();
    h.run();
    h.query_all_by_label(verify.human_name).last().unwrap().click();
    h.run();
    assert_eq!(h.state().active_subcommand[&CliTab::Ms], "verify");
    gone(&mut h);
}

/// The same tab or form chosen again is no change.
#[test]
fn i6_the_same_tab_keeps_the_result() {
    let mut h = staged("encode");
    h.get_by_label("ms").click();
    h.run();
    assert!(h.state().last_run.is_some() && h.state().copy_warn_pending());
}

#[test]
fn i6_clear_result_drops_the_result() {
    let mut h = staged("encode");
    h.get_by_label("Clear result").click();
    h.run();
    gone(&mut h);
}

#[test]
fn i6_closing_drops_the_result() {
    let mut h = staged("encode");
    eframe::App::on_exit(h.state_mut());
    h.run();
    gone(&mut h);
}

/// The question stands only beside the text it is about.
#[test]
fn i6_a_hidden_stream_takes_its_question_along() {
    let mut h = staged("encode");
    h.get_by_label("show stdout").click();
    h.run();
    assert!(h.query_by_label("Copy anyway").is_none());
    h.get_by_label("show stdout").click();
    h.run();
    assert!(h.query_by_label("Copy anyway").is_none(), "the question came back by itself");
}

/// One place installs a result and one drops it.
#[test]
fn i6_only_one_function_drops_a_result() {
    let src = include_str!("../src/app_window.rs");
    let writes: Vec<&str> = src
        .lines()
        .map(str::trim)
        .filter(|l| l.contains("last_run = ") || l.contains("last_run.take()") || l.contains("&mut self.last_run"))
        .collect();
    assert_eq!(writes, ["self.last_run = Some(result);", "self.last_run = None;"]);
}
