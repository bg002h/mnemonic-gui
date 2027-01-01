//! Secret output (SPEC_gui_mr_mt_me_tabs §4.2): which stdout/stderr the output
//! pane masks (with a reveal), which stderr it forces visible, and the bearer
//! warning before Copy. The pane's text is never persisted.

use mnemonic_gui::output_secrecy::{
    classify, mask_text, COPY_BEARER_WARNING, WRITE_IT_DOWN_NOTE, OutputSecrecy,
};

fn argv(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

#[test]
fn mt_encode_and_decode_mask_stdout() {
    for v in ["mt encode", "mt decode", "mt encode --qr", "mt decode --json"] {
        let o = classify(&argv(v));
        assert!(o.mask_stdout, "{v}");
        assert!(!o.force_stderr, "{v}");
    }
}

#[test]
fn mt_verify_and_inspect_do_not_mask() {
    for v in ["mt verify", "mt inspect"] {
        assert_eq!(classify(&argv(v)), OutputSecrecy::default(), "{v}");
    }
}

#[test]
fn me_ndef_masks_stdout_only_with_an_encoding_flag() {
    assert!(classify(&argv("me ndef --hex")).mask_stdout);
    assert!(classify(&argv("me ndef --base64")).mask_stdout);
    assert!(!classify(&argv("me ndef --out f.ndef")).mask_stdout);
}

#[test]
fn me_sysw_show_masks_stdout() {
    assert!(classify(&argv("me sysw show")).mask_stdout);
    assert!(!classify(&argv("me sysw wipe")).mask_stdout);
}

#[test]
fn me_seal_and_sysw_pack_force_and_mask_stderr() {
    for v in ["me seal --out f.uf2", "me sysw pack --out f.bin"] {
        let o = classify(&argv(v));
        assert!(o.force_stderr && o.mask_stderr, "{v}");
        assert!(!o.mask_stdout, "{v}");
    }
}

#[test]
fn public_tab_verbs_are_not_masked() {
    // codex-gui-output-private: `ms decode` moved out of this list (its entropy
    // and phrase are private; tests/all/codex_gui_output_private.rs).
    for v in ["mnemonic inspect", "mr decode", "ms verify", "md decode", "mk decode"] {
        assert_eq!(classify(&argv(v)), OutputSecrecy::default(), "{v}");
    }
}

#[test]
fn mask_text_hides_length_and_whitespace() {
    assert_eq!(mask_text("ab c\nde"), "••••••••••••");
    assert_eq!(mask_text("a"), mask_text("two words\nmore"));
    assert_eq!(mask_text(""), "");
}

#[test]
fn warnings_say_what_the_holder_needs() {
    assert!(COPY_BEARER_WARNING.contains("clipboard"));
    assert!(WRITE_IT_DOWN_NOTE.contains("write it down now"));
}
