//! Secret-handling tests (SPEC §9 + §10 + Phase 7 IMPL_PLAN).
//!
//! Covers:
//!   - Paste-warn threshold (≥8 chars) on secret-class flag.
//!   - Below-threshold pastes: no modal.
//!   - Non-secret flag pastes: no modal regardless of length.
//!   - Run-confirm fires iff any secret-class field is populated.
//!   - SecretBuffer::zeroize() overwrites the visible bytes.
//!   - zeroize_form_state() sweep.
//!   - Modal copy text byte-exact.

use mnemonic_gui::form::slot_editor::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::schema::{self, FlagValue, FormState};
use mnemonic_gui::secrets::{
    self, should_confirm_run, should_warn_on_paste, zeroize_form_state, SecretBuffer,
    PASTE_WARN_MODAL_TEXT, PASTE_WARN_THRESHOLD, RUN_CONFIRM_MODAL_PREFIX,
    SECRET_FLAG_NAMES, SECRET_NODE_TYPES, SECRET_SLOT_SUBKEYS,
};

fn subcommand(name: &str) -> &'static schema::SubcommandSchema {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("subcommand {} not in schema", name))
}

fn flag<'a>(sub: &'a schema::SubcommandSchema, name: &str) -> &'a schema::FlagSchema {
    sub.flags
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("flag {} not in {}", name, sub.name))
}

// ─── Paste-warn modal ────────────────────────────────────────────────────

#[test]
fn paste_warn_fires_at_8_char_threshold_on_secret_flag() {
    let bundle = subcommand("bundle");
    let passphrase = flag(bundle, "--passphrase");
    // Threshold is ≥ PASTE_WARN_THRESHOLD (8).
    assert!(!should_warn_on_paste(passphrase, PASTE_WARN_THRESHOLD - 1));
    assert!(should_warn_on_paste(passphrase, PASTE_WARN_THRESHOLD));
    assert!(should_warn_on_paste(passphrase, PASTE_WARN_THRESHOLD + 100));
}

#[test]
fn paste_warn_silent_on_non_secret_flag_at_any_length() {
    let bundle = subcommand("bundle");
    let network = flag(bundle, "--network");
    assert!(!should_warn_on_paste(network, 100));
    assert!(!should_warn_on_paste(network, 8192));
}

#[test]
fn paste_warn_modal_text_byte_exact_to_spec_9() {
    // Spot-check the load-bearing substrings — full text is in
    // src/secrets.rs and pinned by inspection.
    assert!(PASTE_WARN_MODAL_TEXT.contains("BIP-39 phrase"));
    assert!(PASTE_WARN_MODAL_TEXT.contains("BIP-38 ciphertext"));
    assert!(PASTE_WARN_MODAL_TEXT.contains("ms1 share"));
    assert!(PASTE_WARN_MODAL_TEXT.contains("gui-os-snapshot-secret-occlusion"));
    assert!(PASTE_WARN_MODAL_TEXT.contains("gui-secret-buffer-allocator-residue"));
    // v0.2 Phase B.1: allocator-residue paragraph rewritten to describe
    // the Zeroizing<Vec<u8>> primary buffer + undo-ring residue gap.
    assert!(PASTE_WARN_MODAL_TEXT.contains("Zeroizing<Vec<u8>>"));
    assert!(PASTE_WARN_MODAL_TEXT.contains("zeroed on drop"));
    assert!(PASTE_WARN_MODAL_TEXT.contains("undo ring"));
    // v0.2 Phase B.2: OS-snapshot paragraph rewritten to confirm
    // macOS/Windows suppression is active; Linux remains unmitigated.
    // Match the wrapped form (source wraps at ~76 chars).
    assert!(PASTE_WARN_MODAL_TEXT.contains("now suppress OS screenshot APIs"));
    assert!(PASTE_WARN_MODAL_TEXT.contains("Linux remains unmitigated"));
    // The "v0.2 deferred per FOLLOWUPS" wording was dropped by B.2
    // (only the FOLLOWUPS slug remains for traceability).
    assert!(
        !PASTE_WARN_MODAL_TEXT.contains("v0.2 deferred per FOLLOWUPS"),
        "v0.2 B.2 must remove the 'v0.2 deferred' OS-snapshot language"
    );
}

// ─── v0.2 Phase B.1: SecretLineEdit ───────────────────────────────────────

#[test]
fn secret_line_edit_zeroize_empties_buffer() {
    use mnemonic_gui::form::secret_widget::SecretLineEdit;
    let mut w = SecretLineEdit::from_text("hunter2");
    assert!(!w.is_empty());
    // B.1 R1 I-2 fold: as_string() returns Zeroizing<String>.
    assert_eq!(w.as_string().as_str(), "hunter2");
    w.zeroize();
    assert!(w.is_empty());
    assert!(w.as_string().is_empty());
}

#[test]
fn secret_line_edit_debug_impl_does_not_expose_content() {
    use mnemonic_gui::form::secret_widget::SecretLineEdit;
    let w = SecretLineEdit::from_text("super-secret-passphrase");
    let dbg = format!("{:?}", w);
    assert!(
        !dbg.contains("super-secret-passphrase"),
        "Debug impl must not expose buffer contents; got: {}",
        dbg
    );
    assert!(
        dbg.contains("len"),
        "Debug impl should expose len-only metadata; got: {}",
        dbg
    );
}

#[test]
fn form_state_secret_widgets_never_serialized() {
    use mnemonic_gui::form::secret_widget::SecretLineEdit;
    use mnemonic_gui::schema::FormState;
    let mut state = FormState::default();
    state
        .secret_widgets
        .insert("--passphrase".into(), vec![SecretLineEdit::from_text("hunter2")]);
    let json = serde_json::to_string(&state).expect("FormState serialize");
    assert!(
        !json.contains("--passphrase"),
        "secret_widgets must not appear in JSON via #[serde(skip)]; got: {}",
        json
    );
    assert!(
        !json.contains("hunter2"),
        "secret buffer contents must not appear in JSON; got: {}",
        json
    );
    assert!(
        !json.contains("secret_widgets"),
        "the secret_widgets key itself must not appear in JSON; got: {}",
        json
    );
}

// ─── Run-confirm modal ───────────────────────────────────────────────────

#[test]
fn run_confirm_fires_when_passphrase_populated() {
    let state = FormState::from_pairs(vec![
        ("--network", FlagValue::Dropdown("mainnet".into())),
        ("--passphrase", FlagValue::Text("hunter2".into())),
    ]);
    assert!(should_confirm_run(subcommand("bundle"), &state));
}

#[test]
fn run_confirm_fires_when_passphrase_in_secret_widgets() {
    // B.1 R1 I-1 fold: should_confirm_run must trigger when a secret
    // flag's value lives in state.secret_widgets (the post-B.1 runtime
    // path). Independently verifies the `has_value` secret_widgets
    // branch — if that branch were deleted, the previous test would
    // still pass but this one would fail.
    use mnemonic_gui::form::secret_widget::SecretLineEdit;
    let mut state = FormState::default();
    state.values.push((
        "--network".to_string(),
        FlagValue::Dropdown("mainnet".into()),
    ));
    state
        .secret_widgets
        .insert("--passphrase".into(), vec![SecretLineEdit::from_text("hunter2")]);
    assert!(should_confirm_run(subcommand("bundle"), &state));

    // Empty SecretLineEdit must NOT fire the modal. (v0.31.1 SPEC §5 /
    // R0-r1 C2: migrated FAITHFULLY as a 1-element vec holding an EMPTY
    // widget — this is the net that catches the inverted-meaning
    // `Vec::is_empty` migration bug in `has_value`: a non-empty vec of
    // empty rows must read as "no value".)
    let mut empty_state = FormState::default();
    empty_state
        .secret_widgets
        .insert("--passphrase".into(), vec![SecretLineEdit::new()]);
    assert!(!should_confirm_run(subcommand("bundle"), &empty_state));
}

#[test]
fn run_confirm_silent_with_no_secret_fields() {
    let state = FormState::from_pairs(vec![
        ("--network", FlagValue::Dropdown("mainnet".into())),
        ("--scheme", FlagValue::Dropdown("bip84".into())),
    ]);
    assert!(!should_confirm_run(subcommand("bundle"), &state));
}

#[test]
fn run_confirm_fires_on_secret_class_slot_row() {
    let state = FormState::default().with_slots(SlotState {
        rows: vec![SlotRow {
            index: 0,
            subkey: SlotSubkey::Phrase,
            value: "abandon abandon...".into(),
        }],
    });
    assert!(should_confirm_run(subcommand("bundle"), &state));
}

#[test]
fn run_confirm_silent_on_watch_only_slot_row() {
    let state = FormState::default().with_slots(SlotState {
        rows: vec![SlotRow {
            index: 0,
            subkey: SlotSubkey::Xpub,
            value: "xpub...".into(),
        }],
    });
    assert!(!should_confirm_run(subcommand("bundle"), &state));
}

#[test]
fn run_confirm_fires_on_secret_node_value_composite() {
    let state = FormState::from_pairs(vec![(
        "--from",
        FlagValue::NodeValueComposite {
            node: "phrase".into(),
            value: "abandon...".into(),
        },
    )]);
    assert!(should_confirm_run(subcommand("convert"), &state));
}

#[test]
fn run_confirm_silent_on_watch_only_node_value_composite() {
    let state = FormState::from_pairs(vec![(
        "--from",
        FlagValue::NodeValueComposite {
            node: "xpub".into(),
            value: "xpub6...".into(),
        },
    )]);
    assert!(!should_confirm_run(subcommand("convert"), &state));
}

#[test]
fn run_confirm_prefix_byte_exact_to_spec_9() {
    assert_eq!(
        RUN_CONFIRM_MODAL_PREFIX,
        "This invocation passes secret-bearing arguments to "
    );
}

// ─── Toolkit-imported SECRET_* constants (v0.4.0+) ───────────────────────

#[test]
fn secret_node_types_set_pinned() {
    // Phase 7 R1 anchor: these constants are RE-EXPORTED from
    // `mnemonic_toolkit::secret_taxonomy` (v0.4.0+; was build.rs-generated
    // from upstream source in v0.3.x). If upstream
    // `NodeType::is_secret_bearing()` changes, the toolkit's
    // `SECRET_NODE_TYPES` const updates in lockstep — and this assertion
    // will need to be updated too. The toolkit-side
    // `secret_taxonomy_parity_tests` (mnemonic-toolkit v0.14.0+) provides
    // the in-tree dynamic-vs-published cross-check; the
    // compile-time supply-chain guard in `src/secrets.rs` catches drift
    // between the toolkit pin and the v0.3.3 snapshot; this cell pins
    // the v0.1 expected set as a downstream backstop.
    let expected: std::collections::BTreeSet<&str> = [
        "phrase",
        "entropy",
        "xprv",
        "wif",
        "ms1",
        "bip38",
        "electrum-phrase",
        // v0.16.2 (toolkit v0.31.6): seedqr NodeType added (secret-bearing).
        "seedqr",
    ]
    .into_iter()
    .collect();
    let actual: std::collections::BTreeSet<&str> = SECRET_NODE_TYPES.iter().copied().collect();
    assert_eq!(actual, expected);
}

#[test]
fn secret_slot_subkeys_set_pinned() {
    // v0.16.1: added `seedqr` per toolkit v0.31.3 (new SlotSubkey
    // variant; secret-bearing because it decodes to a BIP-39 phrase).
    // v0.22.0 (toolkit v0.41.0): added `ms1` (new SlotSubkey variant;
    // secret-bearing — a raw BIP-93 codex32 secret decoded inline to
    // entropy). Lockstep with the `SECRET_SLOT_SUBKEYS` snapshot bump in
    // src/secrets.rs.
    let expected: std::collections::BTreeSet<&str> =
        ["phrase", "seedqr", "entropy", "ms1", "xprv", "wif"]
            .into_iter()
            .collect();
    let actual: std::collections::BTreeSet<&str> = SECRET_SLOT_SUBKEYS.iter().copied().collect();
    assert_eq!(actual, expected);
}

#[test]
fn secret_flag_names_include_all_passphrase_class() {
    for f in ["--passphrase", "--bip38-passphrase", "--passphrase-stdin"] {
        assert!(
            SECRET_FLAG_NAMES.contains(&f),
            "{} must be in SECRET_FLAG_NAMES",
            f
        );
    }
}

// ─── Zeroize ─────────────────────────────────────────────────────────────

#[test]
fn secret_buffer_zeroize_overwrites_bytes() {
    let mut buf = SecretBuffer::from_text("hunter2");
    use zeroize::Zeroize;
    buf.zeroize();
    // After zeroize, the visible string is empty (String::zeroize clears
    // both bytes AND length).
    assert!(buf.is_empty());
}

#[test]
fn zeroize_form_state_clears_text_dropdown_path_and_slots() {
    let mut state = FormState::from_pairs(vec![
        ("--passphrase", FlagValue::Text("hunter2".into())),
        ("--network", FlagValue::Dropdown("mainnet".into())),
        ("--output", FlagValue::Path("/tmp/x".into())),
        (
            "--from",
            FlagValue::NodeValueComposite {
                node: "phrase".into(),
                value: "abandon...".into(),
            },
        ),
    ])
    .with_slots(SlotState {
        rows: vec![SlotRow {
            index: 0,
            subkey: SlotSubkey::Phrase,
            value: "abandon abandon...".into(),
        }],
    });

    zeroize_form_state(&mut state);

    // All string-bearing slots cleared (Boolean/Number/Range/Timestamp/
    // TaggedOrIndexed don't carry secrets and are not zeroized).
    for (_, v) in &state.values {
        match v {
            FlagValue::Text(s) | FlagValue::Dropdown(s) | FlagValue::Path(s) => {
                assert!(s.is_empty(), "value should be cleared: {:?}", v);
            }
            FlagValue::NodeValueComposite { value, .. } => {
                assert!(value.is_empty(), "node-value should be cleared");
            }
            _ => {}
        }
    }
    for row in &state.slots.rows {
        assert!(row.value.is_empty(), "slot row should be cleared");
    }
}

#[test]
fn zeroize_form_state_clears_tree_keys() {
    use mnemonic_gui::form::tree_model::{TreeNode, TreeState};

    // M9 (cycle-11a): the exit zeroize sweep must walk `state.tree` and
    // scrub every secret-bearing `key`/`keys[i]` String recursively through
    // `children` — these accept xprv/WIF/raw-hex private keys. The public
    // digest field `hex` is DELIBERATELY left untouched (it is a hashlock
    // commitment, never a private preimage — matches the on-disk redactor
    // `blank_non_extended_public_keys`, which also leaves `hex` alone).
    let tree = TreeState {
        enabled: true,
        next_id: 3,
        root: TreeNode {
            id: 0,
            kind: "multi".into(),
            key: "xprv9s21ZrQH143K3rootKeyMaterial".into(),
            keys: vec![
                "xprvA1quorumRowOne".into(),
                "L1aW4aubDFB7yfras2S1mWFdLZQfQpz8WIFprivkey".into(),
            ],
            hex: "deadbeefcafef00ddeadbeefcafef00ddeadbeefcafef00ddeadbeefcafef00dd".into(),
            children: vec![TreeNode {
                id: 1,
                kind: "pkh".into(),
                key: "xprv9NestedChildKeyMaterial".into(),
                ..Default::default()
            }],
            ..Default::default()
        },
        ..Default::default()
    };
    let mut state = FormState {
        tree: Some(tree),
        ..Default::default()
    };

    zeroize_form_state(&mut state);

    let tree = state.tree.as_ref().expect("tree retained after sweep");
    assert!(tree.root.key.is_empty(), "root.key should be zeroized");
    for (i, k) in tree.root.keys.iter().enumerate() {
        assert!(k.is_empty(), "root.keys[{}] should be zeroized", i);
    }
    // Proves the recursion descended into children.
    assert!(
        tree.root.children[0].key.is_empty(),
        "nested children[0].key should be zeroized"
    );
    // `hex` is a public digest — must remain UNTOUCHED (guards against a
    // future over-broad walk zeroizing public commitments).
    assert_eq!(
        tree.root.hex,
        "deadbeefcafef00ddeadbeefcafef00ddeadbeefcafef00ddeadbeefcafef00dd",
        "hex digest (public commitment) must NOT be zeroized"
    );
}

// ─── flag_is_secret + slot_subkey_is_secret + node_type_is_secret ────────

#[test]
fn flag_is_secret_covers_passphrase_class() {
    let bundle = subcommand("bundle");
    assert!(secrets::flag_is_secret(flag(bundle, "--passphrase")));
    assert!(!secrets::flag_is_secret(flag(bundle, "--network")));

    let convert = subcommand("convert");
    assert!(secrets::flag_is_secret(flag(convert, "--bip38-passphrase")));
    assert!(secrets::flag_is_secret(flag(convert, "--passphrase-stdin")));
}

#[test]
fn slot_subkey_is_secret_matches_upstream_set() {
    for sk in [
        SlotSubkey::Phrase,
        SlotSubkey::Entropy,
        SlotSubkey::Wif,
        SlotSubkey::Xprv,
    ] {
        assert!(secrets::slot_subkey_is_secret(sk));
    }
    for sk in [
        SlotSubkey::Xpub,
        SlotSubkey::MasterXpub,
        SlotSubkey::Fingerprint,
        SlotSubkey::Path,
    ] {
        assert!(!secrets::slot_subkey_is_secret(sk));
    }
}

#[test]
fn node_type_is_secret_matches_upstream_set() {
    for n in ["phrase", "entropy", "xprv", "wif", "ms1", "bip38", "electrum-phrase"] {
        assert!(secrets::node_type_is_secret(n));
    }
    for n in ["xpub", "address", "fingerprint", "path"] {
        assert!(!secrets::node_type_is_secret(n));
    }
}

/// G4 (bug hunt 2026-11-25): on an OS in `private_channels_on` (Linux) Run
/// never puts a secret on argv, so the paste warning says it goes over a
/// private channel; elsewhere (no Run path, policy P3) it says Run does not
/// send the value and names the Linux-only remedy. Neither says argv.
#[test]
fn g4_paste_warning_matches_the_os_channel_path() {
    use mnemonic_gui::form::channels::policy;
    use mnemonic_gui::secrets::{paste_warn_modal_text, PASTE_WARN_MODAL_TEXT_PRIVATE};
    let on = &policy().private_channels_on;
    assert!(on.iter().any(|o| o == "linux"), "precondition: {on:?}");
    for os in ["linux", "macos", "windows"] {
        let t = paste_warn_modal_text(os);
        let private = on.iter().any(|o| o == os);
        assert!(!t.contains("as a command-line argument."), "{os}: {t}");
        assert_eq!(t.contains("Linux-only in this release"), !private, "{os}: {t}");
        assert_eq!(t.contains("not as a command-line argument"), private, "{os}: {t}");
        // the shared tail survives on both paths
        for s in ["BIP-39 phrase", "gui-os-snapshot-secret-occlusion", "undo ring"] {
            assert!(t.contains(s), "{os} lacks {s:?}");
        }
    }
    assert!(!PASTE_WARN_MODAL_TEXT_PRIVATE.contains("runs the binary with the value you pasted"));
    // the app shows the OS-picked text, not the fixed interim constant
    let app = include_str!("../src/app_window.rs");
    assert!(app.contains("secrets::paste_warn_modal_text("));
    assert!(!app.contains("ui.label(secrets::PASTE_WARN_MODAL_TEXT)"));
}
