//! gui-select-copy-secret-no-warning: a revealed secret result cannot be
//! selected, and Ctrl+C on it asks the question the Copy button asks.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;

const SEED: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const PUBLIC: &str = "a public line that anyone may copy";

type Window = Harness<'static, MnemonicGuiApp>;

/// The window with the result of `argv` on the screen, stdout shown.
fn window(argv: &[&str], stdout: &str) -> Window {
    window_with(argv, stdout, "")
}

fn window_with(argv: &[&str], stdout: &str, stderr: &str) -> Window {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let found = AppState {
        mnemonic_detect: f("/nonexistent-s/mnemonic"),
        md_detect: f("/nonexistent-s/md"),
        ms_detect: f("/nonexistent-s/ms"),
        mk_detect: f("/nonexistent-s/mk"),
        mr_detect: f("/nonexistent-s/mr"),
        mt_detect: f("/nonexistent-s/mt"),
        me_detect: f("/nonexistent-s/me"),
        active_tab: CliTab::Ms,
    };
    let st = PersistedState { show_stdout: true, ..Default::default() };
    let mut app = MnemonicGuiApp::new_headless(found, Some(st), None);
    app.app_state.active_tab = CliTab::Ms;
    app.active_subcommand.insert(CliTab::Ms, "decode".to_string());
    app.set_last_run(RunResult {
        argv: argv.iter().map(|a| a.to_string()).collect(),
        mask: vec![false; argv.len()],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    });
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1600.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

fn revealed_secret() -> Window {
    let mut h = window(&["ms", "decode"], SEED);
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.state().output_revealed(), "the start");
    h
}

fn copied(h: &Window) -> Option<String> {
    h.output().platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(t) => Some(t.clone()),
        _ => None,
    })
}

/// Drag across the text labelled `label`.
fn drag_across(h: &mut Window, label: &str) {
    let r = h.get_by_label(label).raw_bounds().expect("the text has a place");
    let y = ((r.y0 + r.y1) / 2.0) as f32;
    let from = egui::pos2(r.x0 as f32 + 0.5, y);
    let to = egui::pos2(r.x1 as f32 - 0.5, y);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    h.input_mut().events.push(egui::Event::PointerMoved(from));
    h.input_mut().events.push(button(from, true));
    h.step();
    h.input_mut().events.push(egui::Event::PointerMoved(to));
    h.step();
    h.input_mut().events.push(button(to, false));
    h.step();
}

fn ctrl_c(h: &mut Window) -> Option<String> {
    h.input_mut().events.push(egui::Event::Copy);
    h.step();
    copied(h)
}

#[test]
fn select_and_copy_of_a_revealed_secret_asks_first() {
    let mut h = revealed_secret();
    drag_across(&mut h, SEED);
    assert_eq!(ctrl_c(&mut h), None, "the secret went out unasked");
    assert!(h.state().copy_warn_pending(), "no question");
    h.run();
    h.get_by_label("Copy anyway").click();
    h.step();
    assert_eq!(copied(&h).as_deref(), Some(SEED));
}

#[test]
fn copy_key_on_a_masked_secret_asks_nothing() {
    let mut h = window(&["ms", "decode"], SEED);
    assert_eq!(ctrl_c(&mut h), None);
    assert!(!h.state().copy_warn_pending());
}

/// Ctrl+C on other selected text copies that text and asks nothing.
#[test]
fn copy_of_other_selected_text_beside_a_revealed_secret_is_untouched() {
    let mut h = revealed_secret();
    drag_across(&mut h, "secret output is masked");
    let got = ctrl_c(&mut h).expect("the selected text is copied");
    assert!("secret output is masked".contains(got.trim()) && !got.trim().is_empty(), "{got:?}");
    assert!(!h.state().copy_warn_pending());
}

/// A secret on stderr (`me seal`'s generated passphrase) is held the same way.
#[test]
fn select_and_copy_of_a_revealed_stderr_secret_asks_first() {
    let mut h = window_with(&["me", "seal"], PUBLIC, SEED);
    h.get_by_label("reveal").click();
    h.run();
    drag_across(&mut h, SEED);
    assert_eq!(ctrl_c(&mut h), None, "the secret went out unasked");
    assert!(h.state().copy_warn_pending(), "no question");
    h.run();
    h.get_by_label("Copy anyway").click();
    h.step();
    assert_eq!(copied(&h).as_deref(), Some(SEED));
}

#[test]
fn public_output_is_still_selected_and_copied() {
    let mut h = window(&["md", "decode"], PUBLIC);
    drag_across(&mut h, PUBLIC);
    let got = ctrl_c(&mut h).expect("public text is copied");
    assert!(PUBLIC.contains(got.trim()) && got.len() > PUBLIC.len() / 2, "{got:?}");
    assert!(!h.state().copy_warn_pending());
}
