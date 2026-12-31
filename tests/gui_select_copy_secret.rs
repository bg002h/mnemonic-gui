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
        notes: Vec::new(),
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
    drag(h, from, to);
}

fn drag(h: &mut Window, from: egui::Pos2, to: egui::Pos2) {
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
fn cut_of_a_revealed_secret_asks_first() {
    let mut h = revealed_secret();
    h.input_mut().events.push(egui::Event::Cut);
    h.step();
    assert_eq!(copied(&h), None, "the secret went out unasked");
    assert!(h.state().copy_warn_pending(), "no question");
}

/// A focused text field keeps the copy key.
#[test]
fn copy_key_in_a_focused_field_beside_a_revealed_secret_asks_nothing() {
    let mut h = revealed_secret();
    h.query_all_by_role(egui::accesskit::Role::TextInput)
        .next()
        .expect("the form has a text field")
        .focus();
    h.run();
    assert!(h.ctx.wants_keyboard_input(), "the start");
    assert_eq!(ctrl_c(&mut h), None);
    assert!(!h.state().copy_warn_pending());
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
    drag_across(&mut h, "Secret output is visible");
    let got = ctrl_c(&mut h).expect("the selected text is copied");
    assert!("Secret output is visible".contains(got.trim()) && !got.trim().is_empty(), "{got:?}");
    assert!(!h.state().copy_warn_pending());
}

/// The shares of `ms split`, drawn one by one under their labels or as one
/// text, are held the same way.
#[test]
fn select_and_copy_of_a_revealed_share_asks_first() {
    for labels in ["share 1 of 2:\nshare 2 of 2:\n", ""] {
        let mut h = window_with(&["ms", "split"], "ms1AAA\nms1BBB\n", labels);
        h.get_by_label("reveal").click();
        h.run();
        drag_across(&mut h, "ms1BBB");
        assert_eq!(ctrl_c(&mut h), None, "{labels:?}: the share went out unasked");
        assert!(h.state().copy_warn_pending(), "{labels:?}: no question");
        h.run();
        h.get_by_label("Copy anyway").click();
        h.step();
        assert_eq!(copied(&h).as_deref(), Some("ms1AAA\nms1BBB"), "{labels:?}");
    }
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

const BUNDLE: &str = "# ms1 (entropy, BCH-checksummed)\nms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f\n\n# mk1 (xpub + origin)\nmk1pp5nhspqpcqum5dru3eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms3re96gd0lngh4st\nmk1pp5nhspp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02yskjjw7rhm3g2wavsl90q7d\n\n# md1 (wallet policy)\nmd1plupyqsqyq802guyqqcqz6qu79mg9r23gqqqqqqpu3ssr0mjvzcsa5xm8gjq2tchs87\nmd1plupyqsydxjxm2ytrwzdxytgd9qudmekcgxw9ra3sr33q8wywp7lr7vhefz8spwg6du\nmd1plupyqstyvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysksgugylvwz6clrl\n";

/// (left end, right end) of the middle of line `n` of the bundle on the screen,
/// whether the bundle is drawn as one text or line by line.
fn line(h: &Window, n: usize) -> (egui::Pos2, egui::Pos2) {
    let text = BUNDLE.lines().nth(n).unwrap();
    let node = h.query_all_by_label_contains(text).next().expect("the line is shown");
    let r = node.raw_bounds().expect("the text has a place");
    let whole = h.query_by_label(text).is_none();
    let rows = if whole { BUNDLE.lines().count() as f64 } else { 1.0 };
    let row = if whole { n as f64 } else { 0.0 };
    let y = (r.y0 + (r.y1 - r.y0) * (row + 0.5) / rows) as f32;
    (egui::pos2(r.x0 as f32 + 0.5, y), egui::pos2(r.x1 as f32 - 0.5, y))
}

/// Drag from the start of line `from` of a revealed bundle to the end of line
/// `to`, then Ctrl+C: what was copied, and whether the question stands.
fn drag_copy(from: usize, to: usize) -> (Option<String>, bool) {
    let mut h = window(&["mnemonic", "bundle"], BUNDLE);
    h.get_by_label("reveal").click();
    h.run();
    let (start, end) = (line(&h, from).0, line(&h, to).1);
    drag(&mut h, start, end);
    let got = ctrl_c(&mut h);
    (got, h.state().copy_warn_pending())
}

/// The public cards of a bundle can be taken without the seed card.
#[test]
fn public_cards_of_a_bundle_are_copied_alone() {
    let (got, warn) = drag_copy(8, 10);
    let got = got.expect("the public cards are copied");
    assert_eq!(got.matches("md1").count(), 3, "{got}");
    assert!(!got.contains("ms1") && !warn);
    let (all, _) = drag_copy(0, 10);
    assert!(!all.unwrap_or_default().contains("ms10"), "the seed card went out unasked");
}
