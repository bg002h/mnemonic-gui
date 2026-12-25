//! Promise hunt 2026-12-24, F3: a result goes once the fields it was made from
//! change, or the next run is cancelled, and a line says so.
#![cfg(target_os = "linux")]

mod hunt_common;

use std::os::unix::fs::PermissionsExt;

use egui_kittest::kittest::Queryable;
use hunt_common::{pick, slots, text, window, with_form, Window, A, ABANDON};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::form::slot_editor::{SlotRow, SlotSubkey};
use mnemonic_gui::schema::FormState;

const MADE: &str = "tb1q-of-this-run";
const GONE: &str = "The last result was removed: it belonged to an earlier run. Press Run for a new one.";

/// A `mnemonic` that prints one line, alone on `$PATH`. (nextest runs each row
/// in its own process.)
fn program() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("mnemonic");
    let text = format!(
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo mnemonic 99.0.0; else echo {MADE}; fi\n"
    );
    std::fs::write(&p, text).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("PATH", d.path());
    std::env::set_var("HOME", d.path());
    d
}

fn passphrase(st: &mut FormState, v: &str) {
    st.secret_widgets.insert("--passphrase".into(), vec![SecretLineEdit::from_text(v)]);
}

fn press(h: &mut Window, label: &str) {
    h.query_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).click();
    h.run();
}

/// The addresses form after a run with the passphrase `one`.
fn ran() -> (tempfile::TempDir, Window) {
    let d = program();
    let mut st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--address-type", text("p2wpkh")),
        ("--from", text(&format!("phrase={ABANDON}"))),
    ]);
    passphrase(&mut st, "one");
    let mut h = window("addresses", with_form("mnemonic:addresses", st), [1400.0, 1600.0]);
    press(&mut h, "Run");
    press(&mut h, "Run");
    assert!(h.state().last_run.is_some(), "{:?}", h.state().last_run_error);
    h.run_steps(10);
    assert!(h.query_by_label_contains(MADE).is_some(), "an unchanged form keeps its result");
    assert!(h.query_by_label_contains(GONE).is_none());
    (d, h)
}

fn form<'a>(h: &'a mut Window, key: &str) -> &'a mut FormState {
    h.state_mut().form_state.get_mut(key).unwrap()
}

fn gone(h: &mut Window) {
    h.run();
    assert!(h.state().last_run.is_none(), "the old result is kept");
    assert!(h.query_by_label_contains(MADE).is_none(), "the old result is shown");
    assert!(h.query_by_label("Copy stdout").is_none(), "the old result can be copied");
    assert!(h.query_by_label_contains(GONE).is_some(), "nothing says why");
}

/// Neither the preview nor the result's own command shows a passphrase.
#[test]
fn hunt_f3_another_passphrase_takes_the_result_away() {
    let (_d, mut h) = ran();
    passphrase(form(&mut h, "mnemonic:addresses"), "two");
    gone(&mut h);
}

#[test]
fn hunt_f3_another_network_takes_the_result_away() {
    let (_d, mut h) = ran();
    form(&mut h, "mnemonic:addresses").values[0].1 = pick("mainnet");
    gone(&mut h);
}

#[test]
fn hunt_f3_a_cancelled_run_takes_the_result_away() {
    let (_d, mut h) = ran();
    press(&mut h, "Run");
    assert!(h.query_by_label_contains(MADE).is_some(), "the question alone changes nothing");
    press(&mut h, "Cancel");
    gone(&mut h);
}

/// The next run has its own result, and the line goes.
#[test]
fn hunt_f3_the_next_run_shows_its_own_result() {
    let (_d, mut h) = ran();
    passphrase(form(&mut h, "mnemonic:addresses"), "two");
    gone(&mut h);
    press(&mut h, "Run");
    press(&mut h, "Run");
    h.run_steps(5);
    assert!(h.query_by_label_contains(MADE).is_some());
    assert!(h.query_by_label_contains(GONE).is_none());
}

/// A slot added to a bundle and still empty changes no word of the command:
/// the result is still not that of the form.
#[test]
fn hunt_f3_a_new_empty_slot_takes_the_result_away() {
    let _d = program();
    let st = FormState::from_pairs(vec![("--network", pick("signet")), ("--scheme", pick("bip84"))])
        .with_slots(slots(&[(0, SlotSubkey::Xpub, A)]));
    let mut h = window("bundle", with_form("mnemonic:bundle", st), [1400.0, 1600.0]);
    press(&mut h, "Run");
    assert!(h.state().last_run.is_some(), "{:?}", h.state().last_run_error);
    h.run_steps(5);
    assert!(h.state().last_run.is_some());
    let row = SlotRow { index: 1, subkey: SlotSubkey::Xpub, value: String::new() };
    form(&mut h, "mnemonic:bundle").slots.rows.push(row);
    gone(&mut h);
}
