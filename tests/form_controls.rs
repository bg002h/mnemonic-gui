mod hunt_common;

use egui_kittest::kittest::Queryable;
use hunt_common::{window, with_form};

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
