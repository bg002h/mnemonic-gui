//! Conditional rules of the new tabs (spec §7): a filled stdin field
//! disables `--in`; the GUI-hidden CLI flags stay hidden; node flags are
//! mutually disabling; and the off-Linux field is disabled and names `--in`.

use mnemonic_gui::form::conditional::{self, STDIN_FIELD_KEY};
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::form::stdin_field::{enabled_on, OFF_LINUX_TEXT};
use mnemonic_gui::schema::{FlagValue, FormState, Visibility};

fn vis_of(v: &[(&'static str, Visibility)], flag: &str) -> Option<Visibility> {
    v.iter().rev().find(|(n, _)| *n == flag).map(|(_, x)| x.clone())
}

fn filled() -> FormState {
    let mut st = FormState::default();
    st.secret_widgets
        .insert(STDIN_FIELD_KEY.into(), vec![SecretLineEdit::from_text("x")]);
    st
}

type Rule = fn(&FormState) -> mnemonic_gui::schema::FlagVisibility;
const RULES: [(&str, Rule); 7] = [
    ("mt encode", conditional::mt_encode),
    ("mt decode", conditional::mt_decode),
    ("mt verify", conditional::mt_verify),
    ("mt inspect", conditional::mt_inspect),
    ("me ndef", conditional::me_ndef),
    ("me seal", conditional::me_seal),
    ("me sysw-pack", conditional::me_sysw_pack),
];

#[test]
fn a_filled_stdin_field_disables_in_on_every_stdin_secret_verb() {
    for (name, rule) in RULES {
        assert_eq!(vis_of(&rule(&FormState::default()), "--in"), None, "{name} empty");
        assert_eq!(vis_of(&rule(&filled()), "--in"), Some(Visibility::Disabled), "{name}");
    }
}

#[test]
fn cli_flags_the_gui_never_sends_stay_hidden() {
    let e = FormState::default();
    for (name, rule) in RULES.iter().filter(|(n, _)| !n.starts_with("me ndef")) {
        assert_eq!(vis_of(&rule(&e), "--allow-argv-secret"), Some(Visibility::Hidden), "{name}");
    }
    assert_eq!(vis_of(&conditional::mt_verify(&e), "--bitcoin-cli"), Some(Visibility::Hidden));
    assert_eq!(vis_of(&conditional::mt_verify(&e), "--offline"), Some(Visibility::Hidden));
    assert_eq!(vis_of(&conditional::mt_decode(&e), "--transaction"), Some(Visibility::Hidden));
    assert_eq!(vis_of(&conditional::mt_inspect(&e), "--transaction"), Some(Visibility::Hidden));
    assert_eq!(vis_of(&conditional::me_ndef(&e), "--stdout"), Some(Visibility::Hidden));
}

#[test]
fn naming_a_node_flag_disables_its_conflicting_partner() {
    let off = FormState::from_pairs(vec![("--offline", FlagValue::Boolean(true))]);
    assert_eq!(
        vis_of(&conditional::mt_decode(&off), "--bitcoin-cli"),
        Some(Visibility::Disabled)
    );
    let cli = FormState::from_pairs(vec![("--bitcoin-cli", FlagValue::Path("bitcoin-cli".into()))]);
    assert_eq!(vis_of(&conditional::mt_decode(&cli), "--offline"), Some(Visibility::Disabled));
}

#[test]
fn me_ndef_out_is_required_unless_a_text_encoding_is_chosen() {
    assert_eq!(
        vis_of(&conditional::me_ndef(&FormState::default()), "--out"),
        Some(Visibility::Required)
    );
    let hex = FormState::from_pairs(vec![("--hex", FlagValue::Boolean(true))]);
    assert_eq!(vis_of(&conditional::me_ndef(&hex), "--out"), None);
}

// The GUI passes `me sysw show` its file as an argument; `--path-stdin` reads
// the file NAME from stdin, which the form never sends, so it must not be offered.
#[test]
fn me_sysw_show_hides_path_stdin() {
    let sub = mnemonic_gui::schema::me::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == "sysw-show")
        .unwrap();
    let vis = sub.conditional.expect("sysw-show has a visibility rule")(&FormState::default());
    assert_eq!(vis_of(&vis, "--path-stdin"), Some(Visibility::Hidden));
}

#[test]
fn off_linux_the_field_is_disabled_and_the_text_names_in() {
    assert!(enabled_on("linux"));
    assert!(!enabled_on("macos"));
    assert!(!enabled_on("windows"));
    assert!(OFF_LINUX_TEXT.contains("--in"), "{OFF_LINUX_TEXT}");
}

// gui#90 review fold (s1 I1, secret): `me ndef --echo` prints the validated
// input, which may be a bearer mt1 string typed into the masked stdin field,
// to stderr, where the pane shows it unmasked. The form must not offer it.
#[test]
fn fix_i1_me_ndef_hides_echo() {
    let vis = conditional::me_ndef(&FormState::default());
    assert!(
        vis.iter().any(|(f, v)| *f == "--echo" && *v == Visibility::Hidden),
        "me ndef must hide --echo (it echoes the possibly-bearer input to stderr): {vis:?}"
    );
}

#[test]
fn b15_input_or_file() {
    for (cli, sub) in [
        ("me", "ndef"),
        ("me", "seal"),
        ("me", "sysw-pack"),
        ("mt", "encode"),
        ("mt", "decode"),
        ("mt", "inspect"),
        ("mt", "verify"),
    ] {
        let mut st = FormState::default();
        assert!(
            conditional::run_blocker(cli, sub, &st).is_some_and(|s| s.contains("--in")),
            "{cli} {sub}"
        );
        assert_eq!(conditional::run_blocker(cli, sub, &filled()), None);
        st.values
            .push(("--in".into(), FlagValue::Path("records".into())));
        assert_eq!(conditional::run_blocker(cli, sub, &st), None);
    }
    let mut public = FormState::default();
    public
        .values
        .push(("--plaintext".into(), FlagValue::Text("records".into())));
    assert_eq!(conditional::run_blocker("me", "seal", &public), None);
}

#[test]
fn b15_seat_needs_both_halves() {
    for flag in ["--seed-language", "--passphrase-file"] {
        for (node, v, block) in [
            (" ", "english", true),
            ("2", "", true),
            ("2", "english", false),
            ("", "", false),
        ] {
            let mut s = FormState::default();
            s.values
                .push(("--network".into(), FlagValue::Dropdown("main".into())));
            s.values.push((
                flag.into(),
                FlagValue::NodeValueComposite {
                    node: node.into(),
                    value: v.into(),
                },
            ));
            assert_eq!(
                conditional::run_blocker("mr", "verify", &s).is_some(),
                block
            );
        }
    }
}

#[test]
fn b15_import_supplies_export_policy() {
    let mut st = FormState::default();
    st.values.push((
        "--from-import-json".into(),
        FlagValue::Path("wallet.json".into()),
    ));
    let v = conditional::export_wallet(&st);
    for flag in ["--scheme", "--descriptor"] {
        assert_eq!(vis_of(&v, flag), Some(Visibility::Disabled));
    }
    st.values
        .push(("--scheme".into(), FlagValue::Dropdown("bip84".into())));
    assert!(conditional::run_blocker("mnemonic", "export-wallet", &st).is_some());
}

#[test]
fn b16_repair_in_supplies_the_card_source() {
    let mut st = FormState::default();
    st.values
        .push(("--in".into(), FlagValue::Path("card.txt".into())));
    for flag in ["--ms1", "--mk1", "--md1"] {
        assert_ne!(
            vis_of(&conditional::repair(&st), flag),
            Some(Visibility::Required)
        );
    }
}

#[test]
fn b16_add_path_boundaries() {
    for (path, valid) in [
        ("m/0h", true),
        ("0'", true),
        ("m", true),
        ("m/1account'", true),
        ("m/88'/0'/account'", true),
        ("m/0H", false),
        ("m/0’", false),
        ("m/0'/", false),
        ("m/account’", false),
        ("m/account/account", false),
    ] {
        let mut st = FormState::default();
        st.values
            .push(("--network".into(), FlagValue::Dropdown("mainnet".into())));
        st.values
            .push(("--add-path".into(), FlagValue::Text(path.into())));
        assert_eq!(
            conditional::run_blocker("mnemonic", "xpub-search-address-of-seed", &st).is_none(),
            valid,
            "{path}"
        );
    }
}

#[test]
fn b16_convert_does_not_read_public_env_pointers() {
    for verb in ["convert", "addresses"] {
        for node in ["fingerprint", "xpub"] {
            let mut st = FormState::default();
            st.values
                .push(("--network".into(), FlagValue::Dropdown("mainnet".into())));
            st.values.push((
                "--from".into(),
                FlagValue::NodeValueComposite {
                    node: node.into(),
                    value: "@env:NAME".into(),
                },
            ));
            assert_eq!(
                conditional::run_blocker("mnemonic", verb, &st).is_some(),
                verb == "convert"
            );
        }
    }
}

#[test]
fn stdin_path_cannot_share_the_pasted_records_pipe() {
    let schema = &mnemonic_gui::schema::mt::SCHEMA;
    let sub = schema.subcommands.iter().find(|c| c.name == "encode").unwrap();
    for path in ["records", "/dev/stdin", "/dev/fd/0", "/proc/self/fd/0"] {
        let mut state = filled();
        state.values.push(("--out".into(), FlagValue::Path(path.into())));
        let planned = mnemonic_gui::form::channels::plan(schema, sub, &state, &|_| None, "linux");
        assert_eq!(planned.is_ok(), path == "records", "{path}");
    }
}
