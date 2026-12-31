//! The output pane's use of `output_secrecy` (SPEC_gui_mr_mt_me_tabs §4.2, §8):
//! bearer stdout is masked until "reveal" is ticked; the generated passphrase
//! on stderr shows even with "show stderr" off, with the write-it-down note.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::output_secrecy::WRITE_IT_DOWN_NOTE;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    use mnemonic_gui::path_detect::Detected;
    AppState {
        mnemonic_detect: f("/nonexistent-pane/mnemonic"),
        md_detect: f("/nonexistent-pane/md"),
        ms_detect: f("/nonexistent-pane/ms"),
        mk_detect: f("/nonexistent-pane/mk"),
        mr_detect: f("/nonexistent-pane/mr"),
        mt_detect: f("/nonexistent-pane/mt"),
        me_detect: f("/nonexistent-pane/me"),
        active_tab: CliTab::Mt,
    }
}

fn pane(tab: CliTab, sub: &str, argv: &[&str], out: &str, err: &str) -> Harness<'static, MnemonicGuiApp> {
    // show_stdout on, show_stderr OFF (the PersistedState default is all off).
    let st = PersistedState { show_stdout: true, ..PersistedState::default() };
    let mut app = MnemonicGuiApp::new_headless(found(), Some(st), None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    app.last_run = Some(RunResult {
        argv: argv.iter().map(|s| s.to_string()).collect(),
        mask: vec![false; argv.len()],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: out.as_bytes().to_vec(),
        stderr: err.as_bytes().to_vec(),
        notes: Vec::new(),
    });
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

#[test]
fn bearer_stdout_is_masked_until_reveal() {
    let mut h = pane(CliTab::Mt, "decode", &["mt", "decode"], "NEEDLE0123", "");
    h.run();
    assert!(h.query_by_label_contains("NEEDLE0123").is_none(), "plaintext shown");
    assert!(h.query_by_label_contains("••••••••••").is_some(), "mask missing");
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.query_by_label_contains("NEEDLE0123").is_some(), "reveal shows it");
}

#[test]
fn the_generated_passphrase_shows_masked_even_with_show_stderr_off() {
    let mut h = pane(CliTab::Me, "seal", &["me", "seal", "--out", "f.uf2"], "", "PASSPHRASE-NEEDLE");
    h.run();
    assert!(h.query_by_label_contains(WRITE_IT_DOWN_NOTE).is_some(), "note missing: stderr hidden");
    assert!(h.query_by_label_contains("PASSPHRASE-NEEDLE").is_none(), "plaintext shown");
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.query_by_label_contains("PASSPHRASE-NEEDLE").is_some(), "reveal shows it");
}

#[test]
fn a_non_secret_verb_has_no_reveal_box() {
    let mut h = pane(CliTab::Mt, "verify", &["mt", "verify"], "plain-out", "");
    h.run();
    assert!(h.query_by_label_contains("plain-out").is_some());
    assert!(h.query_by_label("reveal").is_none());
}

#[test]
fn b15_output_route_is_not_proof_of_backup() {
    for (path,code,show) in [("private.uf2",0,true), ("-",0,false), ("private.uf2",8,false)] {
        let mut h = pane(CliTab::Me,"seal",&["me","seal","--out",path],"","");
        h.state_mut().last_run.as_mut().unwrap().exit_code=Some(code);
        h.run();
        assert_eq!(h.query_by_label_contains("Check the --out destination").is_some(),show);
    }
}

#[test]
fn b15_explain_restore_before_trusting_a_different_key() {
    let mut h=pane(CliTab::Mnemonic,"restore",&["mnemonic","restore","--md1","card"],"descriptor","");
    h.run();
    h.get_by_label(
        "An md1 card gives back the xpub or tpub that it was made from. If the parent \
         fingerprint of that key was not known, it is zero here and the text looks \
         different. Compare the full policy, key origins and the first two receive \
         addresses with your original wallet (--count 2 shows both). Stop if they disagree.",
    );
}

#[test]
fn b15_shares_are_labelled_only_when_revealed() {
    let mut h=pane(CliTab::Ms,"split",&["ms","split"],"ms1AAA\nms1BBB\n","share 1 of 2:\nshare 2 of 2:\n");
    h.run();
    assert!(h.query_by_label_contains("ms1AAA").is_none());
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.query_by_label_contains("share 1 of 2:").is_some());
    assert!(h.query_by_label_contains("ms1BBB").is_some());
}
