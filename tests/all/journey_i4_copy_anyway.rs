//! Journey 2026-12-23 i4, the masked output: "Copy anyway" writes it without
//! its last line break, as the public Copy does.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::FormState;

const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/nonexistent-i4/mnemonic"),
        md_detect: f("/nonexistent-i4/md"),
        ms_detect: f("/nonexistent-i4/ms"),
        mk_detect: f("/nonexistent-i4/mk"),
        mr_detect: f("/nonexistent-i4/mr"),
        mt_detect: f("/nonexistent-i4/mt"),
        me_detect: f("/nonexistent-i4/me"),
        active_tab: CliTab::Ms,
    }
}

/// The `ms decode` form with a secret input.
fn window() -> Harness<'static, MnemonicGuiApp> {
    let st = PersistedState { show_stdout: true, show_stderr: true, ..Default::default() };
    let mut app = MnemonicGuiApp::new_headless(found(), Some(st), None);
    app.app_state.active_tab = CliTab::Ms;
    app.active_subcommand.insert(CliTab::Ms, "decode".to_string());
    let mut form = FormState::default();
    form.secret_widgets.insert("positional:ms1".into(), vec![SecretLineEdit::from_text(MS1)]);
    app.form_state.insert("ms:decode".into(), form);
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

#[test]
fn i4_copy_anyway_drops_the_final_line_break() {
    // Nothing is run: an empty `$PATH` and home. (nextest runs each row in its
    // own process.)
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("PATH", dir.path());
    std::env::set_var("HOME", dir.path());
    for (button, want) in [("Copy stdout", "out"), ("Copy stderr", "err")] {
        let mut h = window();
        h.state_mut().set_last_run(RunResult {
            // `ms hashlock` prints secret text on both streams.
            argv: vec!["ms".into(), "hashlock".into()],
            mask: vec![false; 2],
            exit_code: Some(0),
            signal: None,
            exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
            stdout: b"out\n".to_vec(),
            stderr: b"err\n".to_vec(),
            notes: Vec::new(),
        });
        h.run();
        h.get_by_label("reveal").click();
        h.run();
        h.get_by_label(button).click();
        h.run();
        h.get_by_label("Copy anyway").click();
        h.step();
        let copied: Vec<String> = h
            .output()
            .platform_output
            .commands
            .iter()
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(copied, [want], "{button}");
    }
}
