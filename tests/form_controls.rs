mod hunt_common;

use egui_kittest::kittest::Queryable;
use hunt_common::{window, with_form};
use mnemonic_gui::app::CliTab;

#[test]
fn result_names_the_command_and_keeps_masking() {
    let mut loaded = with_form("mnemonic:verify-bundle", Default::default());
    loaded.show_cmdline = true;
    let mut h = window("verify-bundle", loaded, [1400., 1200.]);
    h.state_mut().set_last_run(mnemonic_gui::runner::RunResult {
        argv: vec!["md".into(), "inspect".into(), "private-marker".into()],
        mask: vec![false, false, true],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: b"earlier".to_vec(),
        stderr: Vec::new(),
        notes: Vec::new(),
    });
    h.run();
    h.get_by_label_contains("Command: md inspect");
    assert!(h.query_by_label_contains("private-marker").is_none());
}

fn address() -> hunt_common::Window {
    let mut h = window("verify-bundle", Default::default(), [1400., 1200.]);
    h.state_mut().app_state.active_tab = CliTab::Md;
    h.state_mut().active_subcommand.insert(CliTab::Md, "address".into());
    h.run();
    h
}

#[test]
fn field_help_is_available_without_a_browser() {
    let mut h = address();
    h.get_by_label("Field help").click();
    h.run();
    h.get_by_label_contains("Mutually exclusive with --template.");
}

#[test]
fn address_names_the_policy_card() {
    address().get_by_label_contains("md1 policy cards");
}
