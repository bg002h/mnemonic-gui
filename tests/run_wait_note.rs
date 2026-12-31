//! "The window waits while this runs" (SPEC_gui_mr_mt_me_tabs §7): the note
//! shows on forms whose run waits on a node or on `me-preview`.

use mnemonic_gui::run_note::{waits_while_running, WAIT_NOTE};

fn argv(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

#[test]
fn node_asking_mt_verbs_wait_unless_offline() {
    for v in ["mt encode", "mt decode", "mt inspect", "mt verify", "mt decode --bitcoin-cli bitcoin-cli"] {
        assert!(waits_while_running(&argv(v)), "{v}");
    }
    for v in ["mt encode --offline", "mt decode --offline", "mt inspect --offline", "mt verify --offline"] {
        assert!(!waits_while_running(&argv(v)), "{v}");
    }
}

#[test]
fn me_bundle_waits_only_with_a_preview() {
    assert!(waits_while_running(&argv("me bundle --preview out")));
    assert!(!waits_while_running(&argv("me bundle")));
}

#[test]
fn other_forms_have_no_note() {
    for v in ["mnemonic inspect", "mr decode", "me ndef", "me seal", "ms decode"] {
        assert!(!waits_while_running(&argv(v)), "{v}");
    }
    assert!(WAIT_NOTE.contains("waits while this runs"));
}
