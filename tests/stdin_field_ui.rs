//! The `stdin_secret` verbs' field is drawn by the form (SPEC_gui_mr_mt_me_tabs
//! §4.1, §8) and is a masked (password) input.

use std::path::PathBuf;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::conditional::STDIN_FIELD_KEY;
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::form::stdin_field::LABEL;
use mnemonic_gui::path_detect::Detected;

fn form(tab: CliTab, sub: &str) -> Harness<'static, MnemonicGuiApp> {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let st = AppState {
        mnemonic_detect: f("/nonexistent-sf/mnemonic"),
        md_detect: f("/nonexistent-sf/md"),
        ms_detect: f("/nonexistent-sf/ms"),
        mk_detect: f("/nonexistent-sf/mk"),
        mr_detect: f("/nonexistent-sf/mr"),
        mt_detect: f("/nonexistent-sf/mt"),
        me_detect: f("/nonexistent-sf/me"),
        active_tab: tab,
    };
    let mut app = MnemonicGuiApp::new_headless(st, None, None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

#[test]
fn every_stdin_secret_verb_draws_its_field() {
    for (tab, sub) in [
        (CliTab::Mt, "encode"),
        (CliTab::Mt, "decode"),
        (CliTab::Mt, "verify"),
        (CliTab::Mt, "inspect"),
        (CliTab::Me, "ndef"),
        (CliTab::Me, "seal"),
        (CliTab::Me, "sysw-pack"),
    ] {
        let mut h = form(tab, sub);
        h.run();
        assert!(h.query_by_label_contains(LABEL).is_some(), "{tab:?} {sub}: no stdin field");
    }
}

#[test]
fn a_verb_without_stdin_secret_draws_no_field() {
    let mut h = form(CliTab::Me, "sysw-show");
    h.run();
    assert!(h.query_by_label_contains(LABEL).is_none());
}

#[test]
fn the_stdin_field_is_a_masked_password_input() {
    let mut h = form(CliTab::Mt, "decode");
    h.state_mut()
        .form_state
        .entry("mt:decode".to_string())
        .or_default()
        .secret_widgets
        .insert(STDIN_FIELD_KEY.to_string(), vec![SecretLineEdit::from_text("NEEDLE-STDIN")]);
    h.run();
    let field = h
        .query_by_role(Role::PasswordInput)
        .expect("the stdin field is not a password input");
    // The prefilled 12-character secret reaches the field (so the key is right)
    // and is exposed to the tree only as bullets, never as the text.
    assert_eq!(field.value().as_deref(), Some("\u{2022}".repeat(12).as_str()), "stdin field value");
    assert!(h.query_by_label_contains("NEEDLE-STDIN").is_none(), "typed secret shown in clear");
}
