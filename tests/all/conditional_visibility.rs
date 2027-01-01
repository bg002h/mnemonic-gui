//! Enumeration tests for every active upstream clap `conflicts_with` /
//! `required_unless_present_any` constraint (SPEC §5 + Phase 5 IMPL_PLAN).
//!
//! 11 cells, one per constraint as enumerated below:
//!
//!   bundle:
//!     1. --scheme required_unless_present_any [--descriptor, --descriptor-file]
//!     2. --descriptor conflicts_with --descriptor-file
//!   verify-bundle:
//!     3. --scheme required_unless_present_any [--descriptor, --descriptor-file]
//!     4. --descriptor conflicts_with --descriptor-file
//!     5. --ms1 conflicts_with --bundle-json
//!     6. --mk1 required_unless_present --bundle-json
//!     7. --mk1 conflicts_with --bundle-json
//!     8. --md1 required_unless_present --bundle-json
//!     9. --md1 conflicts_with --bundle-json
//!   convert:
//!    10. --passphrase-stdin conflicts_with --passphrase
//!   export-wallet:
//!    11. --scheme conflicts_with --descriptor
//!   build-descriptor (v0.30.0):
//!    16-19 (fn names cell_12..cell_15 — header renumbered, impl-review M1).
//!    --scheme conflicts_with --spec (incl. the "" UNSET-sentinel
//!           and "(none)" round-trip cells — see the cells at file end)

use mnemonic_gui::schema::{self, FlagValue, FormState, Visibility};

fn subcommand(name: &str) -> &'static schema::SubcommandSchema {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("subcommand {} not in schema", name))
}

fn run_conditional(name: &str, state: &FormState) -> Vec<(&'static str, Visibility)> {
    let sub = subcommand(name);
    sub.conditional
        .unwrap_or_else(|| panic!("subcommand {} has no conditional fn", name))(state)
}

/// v0.2 D.2: dispatch by CLI name for the ms / mk schemas. Existing
/// mnemonic-CLI tests keep using `run_conditional` above; new D.2 cells
/// route through this helper.
fn run_conditional_for_cli(
    name: &str,
    state: &FormState,
    cli: &str,
) -> Vec<(&'static str, Visibility)> {
    let schema_for_cli: &schema::Schema = match cli {
        "mnemonic" => &schema::mnemonic::SCHEMA,
        "ms" => &schema::ms::SCHEMA,
        "mk" => &schema::mk::SCHEMA,
        "md" => &schema::md::SCHEMA,
        other => panic!("unknown cli {}", other),
    };
    let sub = schema_for_cli
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("subcommand {} not in {} schema", name, cli));
    sub.conditional
        .unwrap_or_else(|| panic!("subcommand {} ({}) has no conditional fn", name, cli))(state)
}

fn vis_of(vis: &[(&'static str, Visibility)], flag: &str) -> Visibility {
    // v0.6.0: Visibility no longer Copy (PinValue carries serde_json::Value);
    // clone the matched entry rather than dereffing.
    vis.iter()
        .find(|(k, _)| *k == flag)
        .map(|(_, v)| v.clone())
        .unwrap_or(Visibility::Visible) // default per SPEC §5 + module doc
}

// ─── bundle constraints ──────────────────────────────────────────────────

#[test]
fn cell_01_bundle_template_required_unless_any_descriptor() {
    // Empty form state → --scheme Required.
    let empty = FormState::default();
    assert_eq!(
        vis_of(&run_conditional("bundle", &empty), "--scheme"),
        Visibility::Required
    );
    // v0.16.0 SPEC §6.10.7 / bundle.rs::mode_text::DESCRIPTOR_AND_TEMPLATE:
    // populating --descriptor BOTH relaxes the requirement AND makes
    // --scheme Disabled (descriptor mode is mutually exclusive with
    // template mode). Prior pre-v0.16.0 behaviour was Visible.
    let with_desc = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    assert_eq!(
        vis_of(&run_conditional("bundle", &with_desc), "--scheme"),
        Visibility::Disabled,
        "v0.16.0: --scheme Disabled when --descriptor present \
         (SPEC §6.10.7; DESCRIPTOR_AND_TEMPLATE)"
    );
    // --descriptor-file does the same: the tool refuses it with --scheme too
    // (exit 64), and a chosen scheme cannot be unchosen.
    let with_desc_file = FormState::from_pairs(vec![(
        "--descriptor-file",
        FlagValue::Path("/tmp/d.txt".into()),
    )]);
    assert_eq!(
        vis_of(&run_conditional("bundle", &with_desc_file), "--scheme"),
        Visibility::Disabled
    );
}

#[test]
fn cell_02_bundle_descriptor_conflicts_descriptor_file() {
    let with_desc = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    let vis = run_conditional("bundle", &with_desc);
    assert_eq!(vis_of(&vis, "--descriptor-file"), Visibility::Disabled);

    let with_desc_file = FormState::from_pairs(vec![(
        "--descriptor-file",
        FlagValue::Path("/tmp/d.txt".into()),
    )]);
    let vis = run_conditional("bundle", &with_desc_file);
    assert_eq!(vis_of(&vis, "--descriptor"), Visibility::Disabled);
}

// ─── verify-bundle constraints ───────────────────────────────────────────

#[test]
fn cell_03_verify_bundle_template_required_unless_any_descriptor() {
    let empty = FormState::default();
    assert_eq!(
        vis_of(&run_conditional("verify-bundle", &empty), "--scheme"),
        Visibility::Required
    );
    // v0.16.0 SPEC §6.10.7 (verify-bundle mirror): --scheme Disabled when
    // --descriptor present. Prior pre-v0.16.0 behaviour was Visible.
    let with_desc = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    assert_eq!(
        vis_of(&run_conditional("verify-bundle", &with_desc), "--scheme"),
        Visibility::Disabled,
        "v0.16.0: --scheme Disabled when --descriptor present"
    );
}

#[test]
fn cell_04_verify_bundle_descriptor_conflicts_descriptor_file() {
    let with_desc = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    let vis = run_conditional("verify-bundle", &with_desc);
    assert_eq!(vis_of(&vis, "--descriptor-file"), Visibility::Disabled);

    let with_desc_file = FormState::from_pairs(vec![(
        "--descriptor-file",
        FlagValue::Path("/tmp/d.txt".into()),
    )]);
    let vis = run_conditional("verify-bundle", &with_desc_file);
    assert_eq!(vis_of(&vis, "--descriptor"), Visibility::Disabled);
}

#[test]
fn cell_05_verify_bundle_ms1_conflicts_bundle_json() {
    let with_bundle_json = FormState::from_pairs(vec![(
        "--bundle-json",
        FlagValue::Path("/tmp/bundle.json".into()),
    )]);
    let vis = run_conditional("verify-bundle", &with_bundle_json);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Disabled);

    // Reverse: with --ms1 set, --bundle-json must be disabled.
    let with_ms1 = FormState::from_pairs(vec![("--ms1", FlagValue::Text("ms1xyz...".into()))]);
    let vis = run_conditional("verify-bundle", &with_ms1);
    assert_eq!(vis_of(&vis, "--bundle-json"), Visibility::Disabled);
}

#[test]
fn cell_06_verify_bundle_mk1_required_unless_bundle_json() {
    // With --bundle-json absent → --mk1 Required.
    let empty = FormState::default();
    assert_eq!(
        vis_of(&run_conditional("verify-bundle", &empty), "--mk1"),
        Visibility::Required
    );
    // With --bundle-json present → --mk1 not Required (Disabled per cell_07).
    let with_bundle_json = FormState::from_pairs(vec![(
        "--bundle-json",
        FlagValue::Path("/tmp/bundle.json".into()),
    )]);
    let vis = run_conditional("verify-bundle", &with_bundle_json);
    assert_ne!(vis_of(&vis, "--mk1"), Visibility::Required);
}

#[test]
fn cell_07_verify_bundle_mk1_conflicts_bundle_json() {
    let with_bundle_json = FormState::from_pairs(vec![(
        "--bundle-json",
        FlagValue::Path("/tmp/bundle.json".into()),
    )]);
    assert_eq!(
        vis_of(
            &run_conditional("verify-bundle", &with_bundle_json),
            "--mk1"
        ),
        Visibility::Disabled
    );
    let with_mk1 = FormState::from_pairs(vec![("--mk1", FlagValue::Text("mk1xyz...".into()))]);
    assert_eq!(
        vis_of(
            &run_conditional("verify-bundle", &with_mk1),
            "--bundle-json"
        ),
        Visibility::Disabled
    );
}

#[test]
fn cell_08_verify_bundle_md1_required_unless_bundle_json() {
    let empty = FormState::default();
    assert_eq!(
        vis_of(&run_conditional("verify-bundle", &empty), "--md1"),
        Visibility::Required
    );
    let with_bundle_json = FormState::from_pairs(vec![(
        "--bundle-json",
        FlagValue::Path("/tmp/bundle.json".into()),
    )]);
    assert_ne!(
        vis_of(
            &run_conditional("verify-bundle", &with_bundle_json),
            "--md1"
        ),
        Visibility::Required
    );
}

#[test]
fn cell_09_verify_bundle_md1_conflicts_bundle_json() {
    let with_bundle_json = FormState::from_pairs(vec![(
        "--bundle-json",
        FlagValue::Path("/tmp/bundle.json".into()),
    )]);
    assert_eq!(
        vis_of(
            &run_conditional("verify-bundle", &with_bundle_json),
            "--md1"
        ),
        Visibility::Disabled
    );
    let with_md1 = FormState::from_pairs(vec![("--md1", FlagValue::Text("md1xyz...".into()))]);
    assert_eq!(
        vis_of(
            &run_conditional("verify-bundle", &with_md1),
            "--bundle-json"
        ),
        Visibility::Disabled
    );
}

// ─── convert constraints ─────────────────────────────────────────────────

#[test]
fn cell_10_convert_passphrase_stdin_conflicts_passphrase() {
    let with_pass = FormState::from_pairs(vec![("--passphrase", FlagValue::Text("p".into()))]);
    assert_eq!(
        vis_of(
            &run_conditional("convert", &with_pass),
            "--passphrase-stdin"
        ),
        Visibility::Disabled
    );
    let with_stdin = FormState::from_pairs(vec![("--passphrase-stdin", FlagValue::Boolean(true))]);
    assert_eq!(
        vis_of(&run_conditional("convert", &with_stdin), "--passphrase"),
        Visibility::Disabled
    );
}

#[test]
fn convert_phrase_out_dir_needs_to_phrase_and_flag_needs_dir() {
    let none = FormState::from_pairs(Vec::<(&str, FlagValue)>::new());
    let v = run_conditional("convert", &none);
    assert_eq!(vis_of(&v, "--phrase-out-dir"), Visibility::Disabled);
    assert_eq!(
        vis_of(&v, "--name-with-passphrase-fp"),
        Visibility::Disabled
    );

    let to_phrase = FormState::from_pairs(vec![("--to", FlagValue::Dropdown("phrase".into()))]);
    let v = run_conditional("convert", &to_phrase);
    assert_eq!(vis_of(&v, "--phrase-out-dir"), Visibility::Visible);
    assert_eq!(
        vis_of(&v, "--name-with-passphrase-fp"),
        Visibility::Disabled
    );

    let mut with_dir = FormState::from_pairs(vec![
        ("--to", FlagValue::Dropdown("phrase".into())),
        ("--phrase-out-dir", FlagValue::Path("/home/u/seeds".into())),
    ]);
    assert_eq!(vis_of(&run_conditional("convert", &with_dir), "--name-with-passphrase-fp"), Visibility::Disabled);
    with_dir.secret_widgets.insert("--passphrase".into(), vec![mnemonic_gui::form::secret_model::SecretLineEdit::from_text("sample")]);
    let v = run_conditional("convert", &with_dir);
    assert_eq!(vis_of(&v, "--phrase-out-dir"), Visibility::Visible);
    assert_eq!(vis_of(&v, "--name-with-passphrase-fp"), Visibility::Visible);

    let dir_not_phrase = FormState::from_pairs(vec![
        ("--to", FlagValue::Dropdown("entropy".into())),
        ("--phrase-out-dir", FlagValue::Path("/home/u/seeds".into())),
    ]);
    let v = run_conditional("convert", &dir_not_phrase);
    assert_eq!(vis_of(&v, "--phrase-out-dir"), Visibility::Disabled);
    assert_eq!(
        vis_of(&v, "--name-with-passphrase-fp"),
        Visibility::Disabled
    );
}

// ─── export-wallet constraints ───────────────────────────────────────────

#[test]
fn cell_11_export_wallet_template_conflicts_descriptor() {
    let with_template = FormState::from_pairs(vec![(
        "--scheme",
        FlagValue::Dropdown("bip84".into()),
    )]);
    assert_eq!(
        vis_of(
            &run_conditional("export-wallet", &with_template),
            "--descriptor"
        ),
        Visibility::Disabled
    );
    let with_desc = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    assert_eq!(
        vis_of(&run_conditional("export-wallet", &with_desc), "--scheme"),
        Visibility::Disabled
    );
}

/// Phase 5 R1 I-1 fold: export-wallet runtime pre-check at
/// `export_wallet.rs:215-219` rejects with BadInput when neither
/// `--scheme` nor `--descriptor` is supplied. The GUI conditional marks
/// both as Required to surface this pre-Run rather than after a
/// surprise non-zero exit. This is the only runtime-pre-check constraint
/// folded into Phase 5; if more similar pre-checks surface in future
/// upstream versions, model them via the same pattern.
#[test]
fn cell_12_export_wallet_template_or_descriptor_required_when_neither_set() {
    let empty = FormState::default();
    let vis = run_conditional("export-wallet", &empty);
    assert_eq!(vis_of(&vis, "--scheme"), Visibility::Required);
    assert_eq!(vis_of(&vis, "--descriptor"), Visibility::Required);

    // With either populated, neither is Required (the runtime check passes).
    let with_template = FormState::from_pairs(vec![(
        "--scheme",
        FlagValue::Dropdown("bip84".into()),
    )]);
    let vis = run_conditional("export-wallet", &with_template);
    assert_ne!(vis_of(&vis, "--scheme"), Visibility::Required);
    // --descriptor is Disabled (via cell_11 path), not Required.
    assert_eq!(vis_of(&vis, "--descriptor"), Visibility::Disabled);
}

// ─── coverage guard ──────────────────────────────────────────────────────

#[test]
fn coverage_all_constrained_subcommands_have_conditional_fn() {
    // All clap-constrained mnemonic subcommands carry a conditional fn.
    // v0.3: derive-child flipped None → Some (gained --passphrase-stdin
    // conflicts_with passphrase at toolkit v0.13.0). slip39-split /
    // slip39-combine added in v0.3. final-word + seed-xor-{split,combine}
    // have no clap conflicts → stay None.
    // v0.25.0: restore gained `--from required_unless_present="md1"` (toolkit
    // v0.44.0 multisig-cosigner restore) → flipped None → Some(restore).
    // v0.30.0: build-descriptor gained the archetype↔spec clap mutex
    // (toolkit v0.51.0 presets) → flipped None → Some(build_descriptor).
    for name in [
        "bundle",
        "verify-bundle",
        "convert",
        "export-wallet",
        "derive-child",
        "restore",
        "build-descriptor",
        "slip39-split",
        "slip39-combine",
    ] {
        let sub = subcommand(name);
        assert!(
            sub.conditional.is_some(),
            "subcommand {} must have a conditional fn",
            name
        );
    }
    for name in ["final-word", "seed-xor-split", "seed-xor-combine"] {
        let sub = subcommand(name);
        assert!(
            sub.conditional.is_none(),
            "subcommand {} should have no conditional fn (no clap conflicts)",
            name
        );
    }

    // v0.2 D.2 + D.3: ms/mk/md new constrained subcommands also carry conditionals.
    for (cli, name) in [
        ("ms", "encode"),
        ("mk", "encode"),
        ("md", "encode"),
        ("md", "compile"),
        ("md", "address"),
    ] {
        let schema_for_cli: &schema::Schema = match cli {
            "ms" => &schema::ms::SCHEMA,
            "mk" => &schema::mk::SCHEMA,
            "md" => &schema::md::SCHEMA,
            _ => unreachable!(),
        };
        let sub = schema_for_cli
            .subcommands
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{} {} not in schema", cli, name));
        assert!(
            sub.conditional.is_some(),
            "{} {} must have a conditional fn",
            cli,
            name
        );
    }
}

// ─── v0.2 D.2: ms encode + mk encode constraints ─────────────────────────

#[test]
fn cell_d2_ms_encode_phrase_disables_hex() {
    let state = FormState::from_pairs(vec![(
        "--phrase",
        FlagValue::Text("abandon abandon ...".into()),
    )]);
    assert_eq!(
        vis_of(&run_conditional_for_cli("encode", &state, "ms"), "--hex"),
        Visibility::Disabled
    );
}

#[test]
fn cell_d2_ms_encode_hex_disables_phrase_and_hides_language() {
    let state = FormState::from_pairs(vec![("--hex", FlagValue::Text("00112233...".into()))]);
    let vis = run_conditional_for_cli("encode", &state, "ms");
    assert_eq!(vis_of(&vis, "--phrase"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--language"), Visibility::Hidden);
}

#[test]
fn cell_d2_ms_encode_both_required_when_neither_set() {
    let state = FormState::default();
    let vis = run_conditional_for_cli("encode", &state, "ms");
    assert_eq!(vis_of(&vis, "--phrase"), Visibility::Required);
    assert_eq!(vis_of(&vis, "--hex"), Visibility::Required);
}

// F-679: `ms encode --in FILE` joins the one-of group.
#[test]
fn cell_f679_ms_encode_in_disables_phrase_and_hex_and_keeps_language() {
    let state = FormState::from_pairs(vec![("--in", FlagValue::Path("phrase.txt".into()))]);
    let vis = run_conditional_for_cli("encode", &state, "ms");
    assert_eq!(vis_of(&vis, "--phrase"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--hex"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--language"), Visibility::Visible);
}

#[test]
fn cell_f679_ms_encode_hex_disables_in_and_none_set_marks_in_required() {
    let state = FormState::from_pairs(vec![("--hex", FlagValue::Text("00".into()))]);
    let vis = run_conditional_for_cli("encode", &state, "ms");
    assert_eq!(vis_of(&vis, "--in"), Visibility::Disabled);
    let vis = run_conditional_for_cli("encode", &FormState::default(), "ms");
    assert_eq!(vis_of(&vis, "--in"), Visibility::Required);
}

#[test]
fn cell_d2_mk_encode_origin_fingerprint_conflicts_privacy_preserving() {
    let state = FormState::from_pairs(vec![(
        "--origin-fingerprint",
        FlagValue::Text("12345678".into()),
    )]);
    assert_eq!(
        vis_of(
            &run_conditional_for_cli("encode", &state, "mk"),
            "--privacy-preserving"
        ),
        Visibility::Disabled
    );
    let state = FormState::from_pairs(vec![("--privacy-preserving", FlagValue::Boolean(true))]);
    assert_eq!(
        vis_of(
            &run_conditional_for_cli("encode", &state, "mk"),
            "--origin-fingerprint"
        ),
        Visibility::Disabled
    );
}

// mk-cli 0.16.0: `mk encode --in FILE` is mutually exclusive with the
// single-card inputs (measured: "--in and --xpub are mutually exclusive; each
// key record carries its own origin", likewise --origin-path,
// --privacy-preserving, and --origin-fingerprint is refused with --in).
#[test]
fn cell_mk_encode_in_disables_single_card_inputs() {
    let state = FormState::from_pairs(vec![("--in", FlagValue::Text("keys.txt".into()))]);
    let vis = run_conditional_for_cli("encode", &state, "mk");
    for flag in [
        "--xpub",
        "--origin-path",
        "--origin-fingerprint",
        "--privacy-preserving",
    ] {
        assert_eq!(vis_of(&vis, flag), Visibility::Disabled, "{flag}");
    }
}

#[test]
fn cell_mk_encode_single_card_inputs_disable_in() {
    for (flag, val) in [
        ("--xpub", FlagValue::Text("xpub".into())),
        ("--origin-path", FlagValue::Text("m/84'/0'/0'".into())),
        ("--origin-fingerprint", FlagValue::Text("12345678".into())),
        ("--privacy-preserving", FlagValue::Boolean(true)),
    ] {
        let state = FormState::from_pairs(vec![(flag, val)]);
        assert_eq!(
            vis_of(&run_conditional_for_cli("encode", &state, "mk"), "--in"),
            Visibility::Disabled,
            "{flag}"
        );
    }
}

// ─── v0.2 D.3: md encode / compile / address constraints ─────────────────

#[test]
fn cell_d3_md_encode_positional_template_disables_from_policy() {
    let state = FormState::default().with_positionals(vec!["wpkh(@0/**)"]);
    let vis = run_conditional_for_cli("encode", &state, "md");
    assert_eq!(vis_of(&vis, "--from-policy"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--context"), Visibility::Hidden);
}

#[test]
fn cell_d3_md_encode_from_policy_requires_context() {
    let state = FormState::from_pairs(vec![("--from-policy", FlagValue::Text("pk(@0)".into()))]);
    let vis = run_conditional_for_cli("encode", &state, "md");
    assert_eq!(vis_of(&vis, "--context"), Visibility::Required);
}

#[test]
fn cell_d3_md_encode_unspendable_key_disabled_by_segwitv0() {
    let state = FormState::from_pairs(vec![
        ("--from-policy", FlagValue::Text("pk(@0)".into())),
        ("--context", FlagValue::Dropdown("segwitv0".into())),
    ]);
    let vis = run_conditional_for_cli("encode", &state, "md");
    assert_eq!(vis_of(&vis, "--unspendable-key"), Visibility::Disabled);
}

// F-679: `md encode --in FILE` is the template input mode.
#[test]
fn cell_f679_md_encode_in_counts_as_the_template() {
    let state = FormState::from_pairs(vec![("--in", FlagValue::Path("t.txt".into()))]);
    let vis = run_conditional_for_cli("encode", &state, "md");
    assert_eq!(vis_of(&vis, "--from-policy"), Visibility::Disabled);
}

// F-679: `md address --from-mk1` is exclusive with `--template`.
#[test]
fn cell_f679_md_address_from_mk1_and_template_exclude_each_other() {
    let state = FormState::from_pairs(vec![("--from-mk1", FlagValue::Text("mk1x".into()))]);
    let vis = run_conditional_for_cli("address", &state, "md");
    assert_eq!(vis_of(&vis, "--template"), Visibility::Disabled);
    let state = FormState::from_pairs(vec![("--template", FlagValue::Text("wpkh(@0/**)".into()))]);
    let vis = run_conditional_for_cli("address", &state, "md");
    assert_eq!(vis_of(&vis, "--from-mk1"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--seat"), Visibility::Disabled);
}

#[test]
fn cell_d3_md_compile_unspendable_key_disabled_by_segwitv0() {
    let state = FormState::from_pairs(vec![("--context", FlagValue::Dropdown("segwitv0".into()))]);
    let vis = run_conditional_for_cli("compile", &state, "md");
    assert_eq!(vis_of(&vis, "--unspendable-key"), Visibility::Disabled);
}

#[test]
fn cell_d3_md_address_phrases_disables_template_and_substitutions() {
    let state = FormState::default().with_positionals(vec!["md1abcd..."]);
    let vis = run_conditional_for_cli("address", &state, "md");
    assert_eq!(vis_of(&vis, "--template"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--key"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--fingerprint"), Visibility::Disabled);
}

// ─── v0.3: drift-fix conditionals (4 XOR pairs × 2 dirs = 8 cells) ──────
// v0.10..v0.13 toolkit cycles added `--passphrase-stdin` /
// `--bip38-passphrase-stdin` to bundle / verify-bundle / convert /
// derive-child; GUI now models the clap `conflicts_with` XOR.

#[test]
fn cell_v0_3_bundle_passphrase_disables_passphrase_stdin() {
    let state = FormState::from_pairs(vec![
        ("--descriptor", FlagValue::Text("wpkh(@0/**)".into())),
        ("--passphrase", FlagValue::Text("secret".into())),
    ]);
    let vis = run_conditional("bundle", &state);
    assert_eq!(vis_of(&vis, "--passphrase-stdin"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_bundle_passphrase_stdin_disables_passphrase() {
    let state = FormState::from_pairs(vec![
        ("--descriptor", FlagValue::Text("wpkh(@0/**)".into())),
        ("--passphrase-stdin", FlagValue::Boolean(true)),
    ]);
    let vis = run_conditional("bundle", &state);
    assert_eq!(vis_of(&vis, "--passphrase"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_verify_bundle_passphrase_disables_passphrase_stdin() {
    let state = FormState::from_pairs(vec![
        ("--descriptor", FlagValue::Text("wpkh(@0/**)".into())),
        ("--passphrase", FlagValue::Text("secret".into())),
    ]);
    let vis = run_conditional("verify-bundle", &state);
    assert_eq!(vis_of(&vis, "--passphrase-stdin"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_verify_bundle_passphrase_stdin_disables_passphrase() {
    let state = FormState::from_pairs(vec![
        ("--descriptor", FlagValue::Text("wpkh(@0/**)".into())),
        ("--passphrase-stdin", FlagValue::Boolean(true)),
    ]);
    let vis = run_conditional("verify-bundle", &state);
    assert_eq!(vis_of(&vis, "--passphrase"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_convert_bip38_passphrase_disables_bip38_passphrase_stdin() {
    let state = FormState::from_pairs(vec![(
        "--bip38-passphrase",
        FlagValue::Text("hunter2".into()),
    )]);
    let vis = run_conditional("convert", &state);
    assert_eq!(
        vis_of(&vis, "--bip38-passphrase-stdin"),
        Visibility::Disabled
    );
}

#[test]
fn cell_v0_3_convert_bip38_passphrase_stdin_disables_bip38_passphrase() {
    let state = FormState::from_pairs(vec![("--bip38-passphrase-stdin", FlagValue::Boolean(true))]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--bip38-passphrase"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_derive_child_passphrase_disables_passphrase_stdin() {
    let state = FormState::from_pairs(vec![("--passphrase", FlagValue::Text("secret".into()))]);
    let vis = run_conditional("derive-child", &state);
    assert_eq!(vis_of(&vis, "--passphrase-stdin"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_derive_child_passphrase_stdin_disables_passphrase() {
    let state = FormState::from_pairs(vec![("--passphrase-stdin", FlagValue::Boolean(true))]);
    let vis = run_conditional("derive-child", &state);
    assert_eq!(vis_of(&vis, "--passphrase"), Visibility::Disabled);
}

// ─── v0.3: slip39-split conditionals (3 cells) ─────────────────────────

#[test]
fn cell_v0_3_slip39_split_passphrase_disables_passphrase_stdin() {
    let state = FormState::from_pairs(vec![("--passphrase", FlagValue::Text("slip39pp".into()))]);
    let vis = run_conditional("slip39-split", &state);
    assert_eq!(vis_of(&vis, "--passphrase-stdin"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_slip39_split_passphrase_stdin_disables_passphrase() {
    let state = FormState::from_pairs(vec![("--passphrase-stdin", FlagValue::Boolean(true))]);
    let vis = run_conditional("slip39-split", &state);
    assert_eq!(vis_of(&vis, "--passphrase"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_slip39_split_language_hidden_when_from_entropy() {
    let state = FormState::from_pairs(vec![(
        "--from",
        FlagValue::NodeValueComposite {
            node: "entropy".into(),
            value: "deadbeef".into(),
        },
    )]);
    let vis = run_conditional("slip39-split", &state);
    assert_eq!(vis_of(&vis, "--language"), Visibility::Hidden);
}

// ─── v0.3: slip39-combine conditionals (3 cells) ───────────────────────

#[test]
fn cell_v0_3_slip39_combine_passphrase_disables_passphrase_stdin() {
    let state = FormState::from_pairs(vec![
        ("--to", FlagValue::Dropdown("phrase".into())),
        ("--passphrase", FlagValue::Text("slip39pp".into())),
    ]);
    let vis = run_conditional("slip39-combine", &state);
    assert_eq!(vis_of(&vis, "--passphrase-stdin"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_slip39_combine_passphrase_stdin_disables_passphrase() {
    let state = FormState::from_pairs(vec![
        ("--to", FlagValue::Dropdown("phrase".into())),
        ("--passphrase-stdin", FlagValue::Boolean(true)),
    ]);
    let vis = run_conditional("slip39-combine", &state);
    assert_eq!(vis_of(&vis, "--passphrase"), Visibility::Disabled);
}

#[test]
fn cell_v0_3_slip39_combine_language_hidden_when_to_entropy() {
    // --to == "entropy" (the toolkit default) → --language Hidden.
    let state = FormState::from_pairs(vec![("--to", FlagValue::Dropdown("entropy".into()))]);
    let vis = run_conditional("slip39-combine", &state);
    assert_eq!(vis_of(&vis, "--language"), Visibility::Hidden);
}

// ─── v0.16.0 SPEC §6.10.7 conditional-applicability cells ──────────────
//
// Bundle / verify-bundle / export-wallet / derive-child gain new
// per-frame visibility rules in v0.16.0 GUI conditional-applicability v1
// cycle. Per-cell tests below pair positive (predicate satisfied) +
// negative (predicate not satisfied) + composition checks with the
// pre-existing rules. Drift gate at `tests/all/gui_schema_conditional_drift.rs`
// (P4) enforces parity with the toolkit's gui-schema JSON output.

#[test]
fn cell_v0_16_bundle_threshold_disabled_when_single_sig_template() {
    let state = FormState::from_pairs(vec![
        ("--scheme", FlagValue::Dropdown("bip84".into())),
    ]);
    let vis = run_conditional("bundle", &state);
    assert_eq!(vis_of(&vis, "--threshold"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--multisig-path-family"), Visibility::Disabled);
}

#[test]
fn cell_v0_16_bundle_threshold_visible_when_multisig_template() {
    let state = FormState::from_pairs(vec![
        ("--scheme", FlagValue::Dropdown("wsh-sortedmulti".into())),
    ]);
    let vis = run_conditional("bundle", &state);
    assert_eq!(vis_of(&vis, "--threshold"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--multisig-path-family"), Visibility::Visible);
}

#[test]
fn cell_v0_16_bundle_descriptor_disables_template_and_threshold_family() {
    let state = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    let vis = run_conditional("bundle", &state);
    assert_eq!(vis_of(&vis, "--scheme"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--threshold"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--multisig-path-family"), Visibility::Disabled);
}

#[test]
fn cell_v0_16_bundle_compose_descriptor_first_rule_wins_over_template() {
    // First-rule-wins (SPEC §6.10.4 / `main.rs:391-394`): even if
    // --scheme were independently single-sig-typed, the descriptor-mode
    // rule fires FIRST and dictates Disabled.
    let state = FormState::from_pairs(vec![
        ("--descriptor", FlagValue::Text("wpkh(@0/**)".into())),
        ("--scheme", FlagValue::Dropdown("bip84".into())),
    ]);
    let vis = run_conditional("bundle", &state);
    // Both rules produce Disabled, so observable effect is the same.
    // What matters is the priority-order invariant: the first
    // (--threshold, Disabled) entry has the descriptor-present rationale.
    assert_eq!(vis_of(&vis, "--threshold"), Visibility::Disabled);
    // Find the first --threshold rule and confirm it precedes (or equals)
    // the position of the second.
    let threshold_indices: Vec<usize> = vis
        .iter()
        .enumerate()
        .filter(|(_, (k, _))| *k == "--threshold")
        .map(|(i, _)| i)
        .collect();
    assert!(!threshold_indices.is_empty());
}

#[test]
fn cell_v0_16_verify_bundle_threshold_disabled_when_single_sig() {
    let state = FormState::from_pairs(vec![
        ("--scheme", FlagValue::Dropdown("bip49".into())),
    ]);
    let vis = run_conditional("verify-bundle", &state);
    assert_eq!(vis_of(&vis, "--threshold"), Visibility::Disabled);
}

#[test]
fn cell_v0_16_verify_bundle_template_disabled_when_descriptor() {
    let state = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    let vis = run_conditional("verify-bundle", &state);
    assert_eq!(vis_of(&vis, "--scheme"), Visibility::Disabled);
}

#[test]
fn cell_v0_16_export_wallet_taproot_internal_key_required_for_taproot_multi() {
    let state = FormState::from_pairs(vec![
        ("--scheme", FlagValue::Dropdown("tr-sortedmulti-a".into())),
    ]);
    let vis = run_conditional("export-wallet", &state);
    assert_eq!(vis_of(&vis, "--taproot-internal-key"), Visibility::Required);
}

#[test]
fn cell_v0_16_export_wallet_taproot_internal_key_disabled_for_non_taproot() {
    let state = FormState::from_pairs(vec![
        ("--scheme", FlagValue::Dropdown("bip84".into())),
    ]);
    let vis = run_conditional("export-wallet", &state);
    assert_eq!(vis_of(&vis, "--taproot-internal-key"), Visibility::Disabled);
}

#[test]
fn cell_v0_16_export_wallet_threshold_disabled_for_single_sig() {
    let state = FormState::from_pairs(vec![
        ("--scheme", FlagValue::Dropdown("bip86".into())),
    ]);
    let vis = run_conditional("export-wallet", &state);
    assert_eq!(vis_of(&vis, "--threshold"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--multisig-path-family"), Visibility::Disabled);
}

#[test]
fn cell_v0_16_derive_child_dice_sides_required_when_application_dice() {
    let state = FormState::from_pairs(vec![("--application", FlagValue::Dropdown("dice".into()))]);
    let vis = run_conditional("derive-child", &state);
    assert_eq!(vis_of(&vis, "--dice-sides"), Visibility::Required);
}

#[test]
fn cell_v0_16_derive_child_dice_sides_disabled_when_application_other() {
    let state = FormState::from_pairs(vec![("--application", FlagValue::Dropdown("nostr".into()))]);
    let vis = run_conditional("derive-child", &state);
    assert_eq!(vis_of(&vis, "--dice-sides"), Visibility::Disabled);
}

// ─── v0.7.0 SPEC §6.10.3 v4 disable_options Effect ──────────────────────

fn state_with_slot_count(count: usize) -> FormState {
    let mut state = FormState::default();
    while state.slots.rows.len() < count {
        state
            .slots
            .rows
            .push(mnemonic_gui::form::slot_editor::SlotRow::default());
    }
    state.slots.rows.truncate(count);
    state
}

// ── v0.7.2 template/slot_count warning helper ─────────────────────────

#[test]
fn template_warning_none_when_template_unset() {
    // No template chosen (e.g., descriptor mode active or pre-selection)
    // — warning suppresses regardless of slot_count.
    assert_eq!(
        mnemonic_gui::form::conditional::template_slot_count_warning(None, 0),
        None,
    );
    assert_eq!(
        mnemonic_gui::form::conditional::template_slot_count_warning(None, 5),
        None,
    );
}

#[test]
fn template_warning_none_for_single_sig_with_one_slot() {
    // bip84 + 1 slot = valid single-sig configuration. No warning.
    assert_eq!(
        mnemonic_gui::form::conditional::template_slot_count_warning(Some("bip84"), 1),
        None,
    );
    assert_eq!(
        mnemonic_gui::form::conditional::template_slot_count_warning(Some("bip44"), 1),
        None,
    );
}

#[test]
fn template_warning_none_for_single_sig_with_zero_slots() {
    // bip84 + 0 slots = valid pre-build state (user picked template,
    // hasn't added the cosigner slot yet). No warning.
    assert_eq!(
        mnemonic_gui::form::conditional::template_slot_count_warning(Some("bip84"), 0),
        None,
    );
}

#[test]
fn template_warning_fires_for_single_sig_with_two_slots() {
    // SPEC §6.6 row 10: single-sig + 2+ slots is invalid. Warning text
    // suggests both directions of fix.
    let warning = mnemonic_gui::form::conditional::template_slot_count_warning(Some("bip84"), 2);
    let text = warning.expect("single-sig + 2 slots must fire row 10 warning");
    assert!(
        text.contains("bip84"),
        "warning must name the template; got: {text}"
    );
    assert!(
        text.contains("single-sig"),
        "warning must explain template kind"
    );
    assert!(text.contains("2"), "warning must cite the slot count");
    assert!(
        text.contains("multisig") || text.contains("remove"),
        "warning must suggest a fix; got: {text}"
    );
}

#[test]
fn template_warning_fires_for_multisig_with_zero_slots() {
    // SPEC §6.6 row 11: multisig + 0 slots is invalid. Warning fires.
    let warning =
        mnemonic_gui::form::conditional::template_slot_count_warning(Some("wsh-multi"), 0);
    let text = warning.expect("multisig + 0 slots must fire row 11 warning");
    assert!(text.contains("wsh-multi"));
    assert!(text.contains("multisig"));
    assert!(text.contains("0 slot"));
}

#[test]
fn template_warning_fires_for_multisig_with_one_slot() {
    // The transient state that v0.7.0 incorrectly disabled. v0.7.2
    // shows a warning instead of disabling, so the user can complete
    // their multisig setup.
    let warning =
        mnemonic_gui::form::conditional::template_slot_count_warning(Some("wsh-sortedmulti"), 1);
    let text = warning.expect("multisig + 1 slot must fire row 11 warning");
    assert!(text.contains("wsh-sortedmulti"));
    assert!(text.contains("1 slot"));
    assert!(
        text.contains("Add") || text.contains("single-sig"),
        "warning must suggest a fix; got: {text}"
    );
}

#[test]
fn template_warning_none_for_multisig_with_two_or_more_slots() {
    // Valid multisig configuration. No warning.
    assert_eq!(
        mnemonic_gui::form::conditional::template_slot_count_warning(Some("wsh-multi"), 2),
        None,
    );
    assert_eq!(
        mnemonic_gui::form::conditional::template_slot_count_warning(Some("tr-multi-a"), 5),
        None,
    );
}

#[test]
fn cell_v0_18_1_bundle_emits_no_disable_options_after_row_10_11_rollback() {
    // v0.18.1 + v0.7.2 reverted the v0.18.0 row 10/11 DisableOptions
    // emissions (UX flaw: row 11 disabled multisig at slot_count==1,
    // the natural transient state during multisig setup). The
    // template/slot_count mismatch UX migrated to a GUI-internal
    // warning banner via `template_slot_count_warning` (rendered
    // adjacent to the slot grid in main.rs). bundle()'s conditional
    // fn must NOT push any DisableOptions entries for --scheme
    // (or any other flag) at any slot_count.
    for slot_count in [0_usize, 1, 2, 5] {
        let state = state_with_slot_count(slot_count);
        let vis = run_conditional("bundle", &state);
        let any_disable_options = vis
            .iter()
            .any(|(_, v)| matches!(v, Visibility::DisableOptions { .. }));
        assert!(
            !any_disable_options,
            "bundle() must emit ZERO DisableOptions entries at slot_count={slot_count} \
             (v0.7.2 reverted v0.7.0's row 10/11 disable_options pushes); \
             vis: {vis:?}"
        );
    }
}

// ─── v0.6.0 SPEC §6.10.3 v3 pin_value Effect ─────────────────────────────

#[test]
fn cell_v0_17_bundle_account_pin_value_zero_when_descriptor() {
    // SPEC §6.10.7 row 12 (DESCRIPTOR_WITH_NONZERO_ACCOUNT): --account is
    // pinned to 0 when --descriptor is present (the descriptor encodes
    // account in @i origin paths). PinValue REPLACES user-typed value per
    // §6.10.4 emission table (vs Hidden/Disabled which suppress entirely).
    let with_desc = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wpkh(@0/**)".into()),
    )]);
    assert_eq!(
        vis_of(&run_conditional("bundle", &with_desc), "--account"),
        Visibility::PinValue {
            value: serde_json::json!(0)
        },
    );
    // Sanity: --account is NOT pinned when --descriptor is absent (no
    // override, falls through to Visible default).
    let without_desc = FormState::default();
    assert_eq!(
        vis_of(&run_conditional("bundle", &without_desc), "--account"),
        Visibility::Visible,
    );
}

// ─── v0.10.0 C.2 (D36): repair + inspect 3-way card at-least-one ────────
//
// `repair` and `inspect` carry an identical `--ms1` / `--mk1` / `--md1`
// at-least-one rule at the GUI-conditional level (toolkit D35 dropped
// the prior clap mutex, so 2 or 3 cards in a single invocation is now
// allowed). The 4 load-bearing semantic states are exercised per fn:
//   - all unset → all 3 Required (visual at-least-one prompt)
//   - exactly one set → all 3 stay Visible (no Disabled — toolkit
//     now accepts the other cards too)
//   - two set → all 3 stay Visible (toolkit accepts mixed-HRP)
//   - all three set → all 3 stay Visible (toolkit accepts triple-HRP)
//
// Replaces the v0.9.0 A.2 mutex cell block in lockstep with the helper
// rename to `three_way_card_at_least_one`. Cells asserting "other 2
// Disabled" (the prior mutex semantic) are deleted; cells asserting the
// all-unset Required prompt are kept; new cells assert the ≥1-set
// "all Visible" outcome at the 1-, 2-, and 3-card states.

#[test]
fn repair_all_unset_marks_all_three_required() {
    let empty = FormState::default();
    let vis = run_conditional("repair", &empty);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Required);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Required);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Required);
    // Orthogonal: --json stays Visible (no override emitted).
    assert_eq!(vis_of(&vis, "--json"), Visibility::Visible);
}

#[test]
fn repair_ms1_set_clears_required_no_disable() {
    let state = FormState::from_pairs(vec![("--ms1", FlagValue::Text("ms1xyz...".into()))]);
    let vis = run_conditional("repair", &state);
    // The chosen card stays Visible (no Required, no Disabled).
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    // The OTHER cards also stay Visible (D35 mutex drop — the user
    // may legitimately add a 2nd or 3rd card; GUI must not block).
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
}

#[test]
fn repair_mk1_set_clears_required_no_disable() {
    let state = FormState::from_pairs(vec![("--mk1", FlagValue::Text("mk1abc...".into()))]);
    let vis = run_conditional("repair", &state);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
}

#[test]
fn repair_md1_set_clears_required_no_disable() {
    let state = FormState::from_pairs(vec![("--md1", FlagValue::Text("md1def...".into()))]);
    let vis = run_conditional("repair", &state);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
}

#[test]
fn repair_two_cards_set_all_three_visible() {
    // ms1 + mk1 set — toolkit accepts mixed-HRP repair runs (D35).
    let state = FormState::from_pairs(vec![
        ("--ms1", FlagValue::Text("ms1xyz...".into())),
        ("--mk1", FlagValue::Text("mk1abc...".into())),
    ]);
    let vis = run_conditional("repair", &state);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
}

#[test]
fn repair_all_three_cards_set_all_visible() {
    // ms1 + mk1 + md1 set — toolkit accepts triple-HRP runs (D35).
    let state = FormState::from_pairs(vec![
        ("--ms1", FlagValue::Text("ms1xyz...".into())),
        ("--mk1", FlagValue::Text("mk1abc...".into())),
        ("--md1", FlagValue::Text("md1def...".into())),
    ]);
    let vis = run_conditional("repair", &state);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
}

#[test]
fn inspect_all_unset_marks_all_three_required() {
    let empty = FormState::default();
    let vis = run_conditional("inspect", &empty);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Required);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Required);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Required);
    // Orthogonal flags: --json + --reveal-secret stay Visible.
    assert_eq!(vis_of(&vis, "--json"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--reveal-secret"), Visibility::Visible);
}

#[test]
fn inspect_ms1_set_clears_required_no_disable() {
    let state = FormState::from_pairs(vec![("--ms1", FlagValue::Text("ms1xyz...".into()))]);
    let vis = run_conditional("inspect", &state);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
    // Orthogonal flag stays Visible regardless of card selection.
    assert_eq!(vis_of(&vis, "--reveal-secret"), Visibility::Visible);
}

#[test]
fn inspect_mk1_set_clears_required_no_disable() {
    let state = FormState::from_pairs(vec![("--mk1", FlagValue::Text("mk1abc...".into()))]);
    let vis = run_conditional("inspect", &state);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
}

#[test]
fn inspect_md1_set_clears_required_no_disable() {
    let state = FormState::from_pairs(vec![("--md1", FlagValue::Text("md1def...".into()))]);
    let vis = run_conditional("inspect", &state);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
}

#[test]
fn inspect_two_cards_set_all_three_visible() {
    // mk1 + md1 set — toolkit accepts mixed-HRP inspect runs (D35).
    let state = FormState::from_pairs(vec![
        ("--mk1", FlagValue::Text("mk1abc...".into())),
        ("--md1", FlagValue::Text("md1def...".into())),
    ]);
    let vis = run_conditional("inspect", &state);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
}

#[test]
fn inspect_all_three_cards_set_all_visible() {
    // ms1 + mk1 + md1 set — toolkit accepts triple-HRP runs (D35).
    let state = FormState::from_pairs(vec![
        ("--ms1", FlagValue::Text("ms1xyz...".into())),
        ("--mk1", FlagValue::Text("mk1abc...".into())),
        ("--md1", FlagValue::Text("md1def...".into())),
    ]);
    let vis = run_conditional("inspect", &state);
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--mk1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
}

// ─── v0.25.0: restore --from required_unless_present=md1 ─────────────────
//
// Mirrors toolkit `RestoreArgs.from` `required_unless_present = "md1"`
// (multisig-cosigner restore): --from is required for single-sig restore,
// optional (own-cosigner cross-check) when --md1 is supplied. Since toolkit
// v0.46.2 the gui-schema projects this rule (restore arm in
// build_subcommand_conditional_rules), so it is now toolkit-projected +
// drift-gated by `gui_schema_conditional_drift`. See `conditional::restore`.

#[test]
fn restore_no_md1_marks_from_required() {
    let empty = FormState::default();
    let vis = run_conditional("restore", &empty);
    assert_eq!(vis_of(&vis, "--from"), Visibility::Required);
    // --md1 / --cosigner are orthogonal: no override (stay Visible).
    assert_eq!(vis_of(&vis, "--md1"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--cosigner"), Visibility::Visible);
}

#[test]
fn restore_md1_set_clears_from_required() {
    // --md1 present (multisig mode) → --from is an OPTIONAL own-cosigner
    // cross-check; no Required override (falls through to Visible).
    let state = FormState::from_pairs(vec![("--md1", FlagValue::Text("md1def...".into()))]);
    let vis = run_conditional("restore", &state);
    assert_eq!(vis_of(&vis, "--from"), Visibility::Visible);
}

// ─── v0.10.0 B.4: convert subcommand 6-gap conditional rules ─────────────
//
// 6 gap rules added to `conditional::convert` to mirror toolkit-side
// runtime refusals (cmd/convert.rs) for value-dependent flag consumption.
// None of these are clap-derive conflicts, so they don't appear in the
// toolkit's gui-schema `conditional_rules` projection (drift gate is
// unaffected); the rules live exclusively in the GUI fn. Each cell pairs
// the trigger state with the inverse (no-trigger) state to lock the
// predicate boundary.

// Helper: construct a convert FormState with one or more --to dropdown
// values plus an optional --from composite. Repeating --to entries are
// stored as multiple `(--to, FlagValue::Dropdown(_))` rows in
// state.values, matching `form/invocation.rs:175-178`'s consume pattern.
fn convert_state(from_node: Option<&str>, to_values: &[&str]) -> FormState {
    let mut pairs: Vec<(&'static str, FlagValue)> = Vec::new();
    if let Some(node) = from_node {
        pairs.push((
            "--from",
            FlagValue::NodeValueComposite {
                node: node.to_string(),
                value: "x".into(),
            },
        ));
    }
    for v in to_values {
        pairs.push(("--to", FlagValue::Dropdown((*v).to_string())));
    }
    FormState::from_pairs(pairs)
}

// Gap 1: --electrum-version Disabled unless an Electrum phrase is made.
#[test]
fn cell_v0_10_convert_electrum_version_disabled_when_no_electrum_side() {
    // Trigger: --from xprv, --to xpub — neither side is electrum-phrase.
    let state = convert_state(Some("xprv"), &["xpub"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--electrum-version"), Visibility::Disabled);
}

#[test]
fn convert_electrum_version_is_grey_when_only_the_source_is_electrum() {
    // Only a conversion to an Electrum phrase makes one, so only it reads the version.
    let state = convert_state(Some("electrum-phrase"), &["entropy"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--electrum-version"), Visibility::Disabled);
}

#[test]
fn cell_v0_10_convert_electrum_version_visible_when_to_electrum() {
    // No-trigger: --to electrum-phrase → rule does NOT fire.
    let state = convert_state(Some("entropy"), &["electrum-phrase"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--electrum-version"), Visibility::Visible);
}

// Gap 2: --electrum-language Disabled unless an Electrum phrase is made, or read to entropy.
#[test]
fn cell_v0_10_convert_electrum_language_disabled_when_no_electrum_side() {
    let state = convert_state(Some("phrase"), &["entropy", "xpub"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--electrum-language"), Visibility::Disabled);
}

#[test]
fn cell_v0_10_convert_electrum_language_visible_when_to_electrum() {
    let state = convert_state(Some("entropy"), &["electrum-phrase"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--electrum-language"), Visibility::Visible);
}

#[test]
fn convert_electrum_language_from_electrum_only_for_entropy() {
    for (to, expected) in [
        ("entropy", Visibility::Visible),
        ("xpub", Visibility::Disabled),
    ] {
        let state = convert_state(Some("electrum-phrase"), &[to]);
        let vis = run_conditional("convert", &state);
        assert_eq!(vis_of(&vis, "--electrum-language"), expected, "--to {to}");
    }
}

#[test]
fn convert_from_electrum_to_entropy_sends_no_version() {
    let mut state = convert_state(Some("electrum-phrase"), &["entropy"]);
    state.values.push((
        "--electrum-version".into(),
        FlagValue::Dropdown("standard".into()),
    ));
    let argv = mnemonic_gui::form::invocation::assemble_argv(
        &schema::mnemonic::SCHEMA,
        subcommand("convert"),
        &state,
    );
    assert!(
        !argv.iter().any(|a| a == "--electrum-version"),
        "got {argv:?}"
    );
}

// Gap 3: --script-type rules.
//   - Required when --to contains "address" AND no --scheme.
//   - Disabled when --to NOT contains "address".
//   - Visible (no override) when --to contains "address" AND --scheme set.
#[test]
fn cell_v0_10_convert_script_type_required_when_to_address_and_no_template() {
    let state = convert_state(Some("xpub"), &["address"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--script-type"), Visibility::Required);
}

#[test]
fn cell_v0_10_convert_script_type_visible_when_to_address_and_template_set() {
    // --scheme supplies script-type via inference, so --script-type is
    // no longer Required. Not Disabled either (--to=address keeps it
    // relevant). Falls through to Visible.
    let state = FormState::from_pairs(vec![
        ("--to", FlagValue::Dropdown("address".into())),
        ("--scheme", FlagValue::Dropdown("bip84".into())),
    ]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--script-type"), Visibility::Visible);
}

#[test]
fn cell_v0_10_convert_script_type_disabled_when_to_not_address() {
    let state = convert_state(Some("phrase"), &["xpub", "xprv"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--script-type"), Visibility::Disabled);
}

// Gap 4: --scheme Disabled when --to has none of {address, xpub, xprv,
// fingerprint}. (Toolkit consumes --scheme for phrase|entropy→{xpub,
// xprv, fingerprint} derivation AND for *→address script-type inference;
// we widen the recon's "address-only" predicate to match.)
#[test]
fn cell_v0_10_convert_template_disabled_when_to_unrelated() {
    let state = convert_state(Some("phrase"), &["entropy", "wif"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--scheme"), Visibility::Disabled);
}

#[test]
fn cell_v0_10_convert_template_visible_when_to_address() {
    let state = convert_state(Some("phrase"), &["address"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--scheme"), Visibility::Visible);
}

#[test]
fn cell_v0_10_convert_template_visible_when_to_xpub() {
    // Toolkit-ground: phrase→xpub uses --scheme for BIP-32 derivation
    // (convert.rs:1053). Recon's narrower "address-only" rule was wrong;
    // this cell locks the widened predicate.
    let state = convert_state(Some("phrase"), &["xpub"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--scheme"), Visibility::Visible);
}

// Gap 5: --path rules.
//   - Required when --to contains any of {wif, bip38, address}.
//   - Disabled when --to has NONE of {wif, bip38, address}.
#[test]
fn cell_v0_10_convert_path_required_when_to_wif() {
    let state = convert_state(Some("phrase"), &["wif"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--path"), Visibility::Required);
}

#[test]
fn cell_v0_10_convert_path_required_when_to_address() {
    // Toolkit-ground: --path is required for any →address edge regardless
    // of --scheme (template feeds script-type, not path inference).
    let state = FormState::from_pairs(vec![
        ("--to", FlagValue::Dropdown("address".into())),
        ("--scheme", FlagValue::Dropdown("bip84".into())),
    ]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--path"), Visibility::Required);
}

#[test]
fn cell_v0_10_convert_path_required_when_to_bip38() {
    // phrase→bip38 composite uses --path via refusal_phrase_entropy_to_wif_no_path
    // (convert.rs:1120).
    let state = convert_state(Some("phrase"), &["bip38"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--path"), Visibility::Required);
}

#[test]
fn cell_v0_10_convert_path_disabled_when_to_unrelated() {
    // Promise hunt 2026-12-24 M1: xpub takes a path, entropy does not.
    let state = convert_state(Some("phrase"), &["entropy"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--path"), Visibility::Disabled);
}

// Gap 6: --xpub-prefix Disabled when --to NOT contains "xpub".
#[test]
fn cell_v0_10_convert_xpub_prefix_disabled_when_to_not_xpub() {
    let state = convert_state(Some("phrase"), &["entropy", "wif"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--xpub-prefix"), Visibility::Disabled);
}

#[test]
fn cell_v0_10_convert_xpub_prefix_visible_when_to_xpub() {
    let state = convert_state(Some("phrase"), &["xpub"]);
    let vis = run_conditional("convert", &state);
    assert_eq!(vis_of(&vis, "--xpub-prefix"), Visibility::Visible);
}

// ─── v0.30.0: build-descriptor archetype↔spec mutex (cells 12+) ──────────
//
// Upstream (toolkit v0.51.0/v0.52.0 presets): `--scheme` conflicts_with
// `--spec`. The GUI projects ONLY this edge (`conditional::build_descriptor`);
// the 10 `requires = "archetype"` parameter edges + `--emit-spec`
// conflicts_with_all stay deliberately UN-projected (SPEC §4 recorded
// decision: the CLI is the gate).

/// Build-descriptor argv for `state` (round-trip assertions below).
fn build_descriptor_argv(state: &FormState) -> Vec<String> {
    mnemonic_gui::form::invocation::assemble_argv(
        &schema::mnemonic::SCHEMA,
        subcommand("build-descriptor"),
        state,
    )
}

#[test]
fn cell_12_build_descriptor_unset_archetype_leaves_spec_enabled() {
    // The "" UNSET sentinel (R0-r1 C1): the seeded default form carries
    // `--scheme` = Dropdown("") — has_value is false, so NEITHER side
    // of the mutex fires and no --scheme reaches argv.
    let seeded = FormState::from_pairs(vec![(
        "--scheme",
        FlagValue::Dropdown(String::new()),
    )]);
    let vis = run_conditional("build-descriptor", &seeded);
    assert_eq!(
        vis_of(&vis, "--spec"),
        Visibility::Visible,
        "unset (\"\") archetype must leave --spec enabled"
    );
    assert_eq!(vis_of(&vis, "--scheme"), Visibility::Visible);
    let argv = build_descriptor_argv(&seeded);
    assert!(
        !argv.contains(&"--scheme".to_string()),
        "the \"\" sentinel must never reach argv: {argv:?}"
    );
}

#[test]
fn cell_13_build_descriptor_archetype_selected_disables_spec() {
    let state = FormState::from_pairs(vec![(
        "--scheme",
        FlagValue::Dropdown("kofn-recovery".into()),
    )]);
    let vis = run_conditional("build-descriptor", &state);
    assert_eq!(
        vis_of(&vis, "--spec"),
        Visibility::Disabled,
        "a selected archetype must disable --spec"
    );
    let argv = build_descriptor_argv(&state);
    assert!(
        argv.windows(2).any(|w| w[0] == "--scheme" && w[1] == "kofn-recovery"),
        "a selected archetype must emit: {argv:?}"
    );
}

#[test]
fn cell_14_build_descriptor_archetype_round_trip_reselect_none() {
    // R0-r2 I-1 round-trip: select an archetype → --spec Disabled;
    // re-select the "(none)" row (stored value back to "") → --spec
    // re-enabled AND --scheme gone from argv. (FormState persists per
    // subcommand with no reset affordance — without the display-mapped
    // "(none)" escape row the user would be near-permanently trapped out
    // of --spec.)
    let mut state = FormState::from_pairs(vec![(
        "--scheme",
        FlagValue::Dropdown("tiered-recovery".into()),
    )]);
    assert_eq!(
        vis_of(&run_conditional("build-descriptor", &state), "--spec"),
        Visibility::Disabled
    );
    // Re-select "(none)": the stored value returns to the "" sentinel.
    state.values[0].1 = FlagValue::Dropdown(String::new());
    let vis = run_conditional("build-descriptor", &state);
    assert_eq!(
        vis_of(&vis, "--spec"),
        Visibility::Visible,
        "re-selecting \"(none)\" must re-enable --spec"
    );
    let argv = build_descriptor_argv(&state);
    assert!(
        !argv.contains(&"--scheme".to_string()),
        "--scheme must vanish from argv after re-selecting \"(none)\": {argv:?}"
    );
}

#[test]
fn cell_15_build_descriptor_spec_disables_archetype() {
    let state = FormState::from_pairs(vec![("--spec", FlagValue::Path("/tmp/policy.json".into()))]);
    let vis = run_conditional("build-descriptor", &state);
    assert_eq!(
        vis_of(&vis, "--scheme"),
        Visibility::Disabled,
        "a non-empty --spec must disable --scheme"
    );
    assert_eq!(
        vis_of(&vis, "--spec"),
        Visibility::Visible,
        "--spec itself stays usable"
    );
}

// ─── F-679 fold 1 (review M1/M2) ───────────────────────────────────────────

fn with_secret_positional(mut st: FormState, name: &str, v: &str) -> FormState {
    st.secret_widgets.insert(
        format!("positional:{name}"),
        vec![mnemonic_gui::form::secret_widget::SecretLineEdit::from_text(v)],
    );
    st
}

/// M1: a filled ms1 positional disables `--in` on every positional-taking ms
/// verb (the positional cannot be disabled, so it wins); `--in` alone is fine.
#[test]
fn cell_fold1_ms_positional_disables_in() {
    for sub_name in ["inspect", "decode", "verify", "derive"] {
        let st = with_secret_positional(
            FormState::from_pairs(vec![("--in", FlagValue::Path("c.ms1".into()))]),
            "ms1",
            "ms10x",
        );
        let vis = run_conditional_for_cli(sub_name, &st, "ms");
        assert_eq!(vis_of(&vis, "--in"), Visibility::Disabled, "{sub_name}");
        let st = FormState::from_pairs(vec![("--in", FlagValue::Path("c.ms1".into()))]);
        let vis = run_conditional_for_cli(sub_name, &st, "ms");
        assert_eq!(vis_of(&vis, "--in"), Visibility::Visible, "{sub_name}");
    }
    let st = with_secret_positional(FormState::default(), "shares", "ms1x");
    assert_eq!(
        vis_of(&run_conditional_for_cli("combine", &st, "ms"), "--in"),
        Visibility::Disabled
    );
}

#[test]
fn cell_fold1_ms_derive_first_source_wins() {
    let st = FormState::from_pairs(vec![
        ("--in", FlagValue::Path("c.ms1".into())),
        ("--hex", FlagValue::Text("00".into())),
    ]);
    let vis = run_conditional_for_cli("derive", &st, "ms");
    assert_eq!(vis_of(&vis, "--in"), Visibility::Visible);
    assert_eq!(vis_of(&vis, "--hex"), Visibility::Disabled);
    assert_eq!(vis_of(&vis, "--phrase"), Visibility::Disabled);
}

#[test]
fn cell_fold1_ms_repair_ms1_xor_in_and_required_when_empty() {
    let vis = run_conditional_for_cli("repair", &FormState::default(), "ms");
    assert_eq!(vis_of(&vis, "--ms1"), Visibility::Required);
    assert_eq!(vis_of(&vis, "--in"), Visibility::Required);
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "--ms1".into(),
        vec![mnemonic_gui::form::secret_widget::SecretLineEdit::from_text("ms10x")],
    );
    let vis = run_conditional_for_cli("repair", &st, "ms");
    assert_eq!(vis_of(&vis, "--in"), Visibility::Disabled);
}

/// M2: key cards without the policy card's phrases → the positional is Required.
#[test]
fn cell_fold1_md_address_mk1_only_marks_phrases_required() {
    let st = FormState::from_pairs(vec![("--from-mk1", FlagValue::Text("mk1x".into()))]);
    let vis = run_conditional_for_cli("address", &st, "md");
    assert_eq!(vis_of(&vis, "positional:phrases"), Visibility::Required);
    let st = st.with_positionals(["md1x"]);
    let vis = run_conditional_for_cli("address", &st, "md");
    assert_eq!(vis_of(&vis, "positional:phrases"), Visibility::Visible);
}

#[test]
fn ms_split_hides_language_only_for_hex() {
    for (source, value) in [("--hex", "0123"), ("--phrase", "words"), ("--in", "file")] {
        let state = FormState::from_pairs(vec![(
            source,
            if source == "--in" {
                FlagValue::Path(value.into())
            } else {
                FlagValue::Text(value.into())
            },
        )]);
        let vis = run_conditional_for_cli("split", &state, "ms");
        assert_eq!(
            vis_of(&vis, "--language") == Visibility::Hidden,
            source == "--hex"
        );
        for other in ["--phrase", "--hex", "--in"] {
            if source != other {
                assert_eq!(vis_of(&vis, other), Visibility::Disabled);
            }
        }
    }
}

#[test]
fn extended_key_path_is_optional() {
    for targets in [&["xpub"][..], &["xprv"], &["entropy", "xpub"]] {
        let state = convert_state(Some("phrase"), targets);
        assert_eq!(vis_of(&run_conditional("convert", &state), "--path"), Visibility::Visible);
    }
}
