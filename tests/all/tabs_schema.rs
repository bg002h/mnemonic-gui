//! Choices the generated mr, mt and me schemas make (their file headers point
//! here): seat-row emission, `sysw` un-flattening, and the version gate on the
//! new CLIs' runs.

use mnemonic_gui::cli_version::{check_reported, gate_run, pinned_version_for};
use mnemonic_gui::form::channels::plan;
use mnemonic_gui::form::conditional::STDIN_FIELD_KEY;
use mnemonic_gui::form::invocation::{assemble_argv, subcommand_tokens};
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema, SubcommandSchema};

fn sub<'a>(s: &'a Schema, name: &str) -> &'a SubcommandSchema {
    s.subcommands.iter().find(|x| x.name == name).expect(name)
}

fn row(node: &str, value: &str) -> FlagValue {
    FlagValue::NodeValueComposite { node: node.into(), value: value.into() }
}

fn mr_argv(verb: &str, vals: Vec<(&str, FlagValue)>) -> Vec<String> {
    let st = FormState::from_pairs(vals);
    assemble_argv(&schema::mr::SCHEMA, sub(&schema::mr::SCHEMA, verb), &st)
}

#[test]
fn mr_exact_applies_once_to_all_passphrase_files() {
    for verb in ["verify", "member", "address", "export"] {
        let argv = mr_argv(verb, vec![
            ("--passphrase-file", row("1", "first.txt")),
            ("--passphrase-file", row("2", "second.txt")),
            ("--passphrase-exact", FlagValue::Boolean(true)),
        ]);
        assert_eq!(argv.iter().filter(|t| *t == "--passphrase-exact").count(), 1, "{verb}");
        for path in ["1=first.txt", "2=second.txt"] {
            assert!(argv.windows(2).any(|w| w == ["--passphrase-file", path]), "{verb}");
        }
    }
}

#[test]
fn seat_rows_emit_one_n_equals_value_token_each() {
    let a = mr_argv("verify", vec![("--passphrase-file", row("2", "/p/pp.txt"))]);
    assert!(a.windows(2).any(|w| w == ["--passphrase-file", "2=/p/pp.txt"]), "{a:?}");
    let a = mr_argv("verify", vec![("--seed-language", row("1", "french"))]);
    assert!(a.windows(2).any(|w| w == ["--seed-language", "1=french"]), "{a:?}");
}

#[test]
fn a_position_only_seat_row_emits_just_n() {
    let a = mr_argv("verify", vec![("--accept-seed-language", row("3", ""))]);
    assert!(a.windows(2).any(|w| w == ["--accept-seed-language", "3"]), "{a:?}");
}

#[test]
fn an_incomplete_seat_row_emits_nothing() {
    let a = mr_argv("verify", vec![("--passphrase-file", row("2", ""))]);
    assert!(!a.iter().any(|t| t == "--passphrase-file"), "{a:?}");
    let a = mr_argv("verify", vec![("--seed-language", row("", "french"))]);
    assert!(!a.iter().any(|t| t == "--seed-language"), "{a:?}");
}

#[test]
fn me_sysw_verbs_un_flatten_to_two_tokens() {
    for (name, child) in [("sysw-pack", "pack"), ("sysw-show", "show"), ("sysw-wipe", "wipe")] {
        assert_eq!(subcommand_tokens(name), vec!["sysw", child]);
        let a = assemble_argv(&schema::me::SCHEMA, sub(&schema::me::SCHEMA, name), &FormState::default());
        assert_eq!(&a[..3], ["me", "sysw", child], "{a:?}");
    }
}

#[test]
fn me_passphrase_words_is_optional_and_mirrors_wire_bounds() {
    let s = &schema::me::SCHEMA;
    let pack = sub(s, "sysw-pack");
    let f = pack
        .flags
        .iter()
        .find(|f| f.name == "--passphrase-words")
        .unwrap();
    assert!(matches!(
        f.kind,
        schema::FlagKind::Number {
            min: 2,
            max: schema::NumberMax::Static(24)
        }
    ));
    assert!(!assemble_argv(s, pack, &FormState::default())
        .iter()
        .any(|t| t == f.name));
    for n in [2, 24] {
        let state = FormState::from_pairs(vec![(f.name, FlagValue::Number(n))]);
        let args = assemble_argv(s, pack, &state);
        assert!(args
            .windows(2)
            .any(|w| w[0] == f.name && w[1] == n.to_string()));
    }
}

fn mt_secret_plan() -> mnemonic_gui::form::channels::RunPlan {
    let mut st = FormState::default();
    st.secret_widgets
        .insert(STDIN_FIELD_KEY.to_string(), vec![SecretLineEdit::from_text("0200")]);
    plan(&schema::mt::SCHEMA, sub(&schema::mt::SCHEMA, "decode"), &st, &|_| None, "linux")
        .expect("planned")
}

#[test]
fn version_gate_on_the_new_clis_with_and_without_a_commit_suffix_and_on_a_mismatch() {
    for n in ["mr", "mt", "me"] {
        assert!(pinned_version_for(n).is_some(), "{n}");
    }
    let p = mt_secret_plan();
    assert!(p.has_secrets());
    // the pinned version, bare and with a commit suffix, passes
    assert_eq!(gate_run(&p, |_| Ok("mt 0.7.0\n".into())), Ok(()));
    assert_eq!(gate_run(&p, |_| Ok("mt 0.7.0 (abc1234 2026-11-30)\n".into())), Ok(()));
    // older, or another program: a run is refused
    assert!(gate_run(&p, |_| Ok("mt 0.4.0\n".into())).is_err());
    assert!(gate_run(&p, |_| Ok("mt-st 1.7\n".into())).is_err());
    assert!(gate_run(&p, |_| Err("exit 2".into())).is_err());
    // a non-secret run is judged the same way
    let plain = plan(
        &schema::mt::SCHEMA,
        sub(&schema::mt::SCHEMA, "decode"),
        &FormState::default(),
        &|_| None,
        "linux",
    )
    .expect("planned");
    assert!(!plain.has_secrets());
    assert!(gate_run(&plain, |_| Ok("mt 0.4.0\n".into())).is_err());
    assert_eq!(gate_run(&plain, |_| Ok("mt 0.7.0\n".into())), Ok(()));
    // A candidate for the same release is still below the stable floor.
    assert!(gate_run(&p, |_| Ok("mt 0.7.0-rc.1".into())).is_err());
    assert!(check_reported("mr 0.1.0-alpha.3", "mr 0.1.0-alpha.1").is_err());
    assert!(check_reported("mr 0.1.0-alpha.3", "mr 0.1.0-alpha.3").is_ok());
}

#[test]
fn wipe_fill_choices_match_the_me_contract() {
    let flag = sub(&schema::me::SCHEMA, "sysw-wipe").flags.iter().find(|f| f.name == "--fill").unwrap();
    let schema::FlagKind::Dropdown(options) = flag.kind else { panic!("expected fill choices") };
    assert_eq!(options, ["random", "zeros", "ones"]);
}
