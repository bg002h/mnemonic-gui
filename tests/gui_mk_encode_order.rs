//! gui-journey-no-guidance-order: the `mk encode` form says which field is
//! needed, and takes the labelled key line that `ms derive` prints.

use mnemonic_gui::form::{channels, conditional};
use mnemonic_gui::schema::{self, FlagValue, FormState, SubcommandSchema, Visibility};

const TPUB: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
const BINDING: [&str; 3] = ["--tie", "--from-md1", "--from-md1-set"];

fn encode() -> &'static SubcommandSchema {
    schema::mk::SCHEMA.subcommands.iter().find(|s| s.name == "encode").unwrap()
}

fn form(xpub: &str) -> FormState {
    FormState::from_pairs(vec![
        ("--xpub", FlagValue::Text(xpub.into())),
        ("--origin-path", FlagValue::Text("m/84'/1'/0'".into())),
        ("--origin-fingerprint", FlagValue::Text("73c5da0a".into())),
    ])
}

fn needed(state: &FormState) -> Vec<&'static str> {
    conditional::mk_encode(state)
        .into_iter()
        .filter(|(f, v)| BINDING.contains(f) && *v == Visibility::Required)
        .map(|(f, _)| f)
        .collect()
}

#[test]
fn mk_encode_says_that_one_binding_field_is_needed() {
    let state = form(TPUB);
    assert_eq!(needed(&state), BINDING);
    assert_eq!(
        conditional::run_blocker("mk", "encode", &state),
        Some("say which wallet the card names: --from-md1 or --from-md1-set with the policy card that holds every key, or --tie as mr create printed it for this plate; or --untied for a shorter card that names none")
    );
    for flag in BINDING {
        let mut filled = form(TPUB);
        let value = if flag == "--from-md1-set" {
            FlagValue::Path("cards.txt".into())
        } else {
            FlagValue::Text("01020304".into())
        };
        filled.values.push((flag.to_string(), value));
        assert!(needed(&filled).is_empty(), "{flag}");
        assert_eq!(conditional::run_blocker("mk", "encode", &filled), None, "{flag}");
    }
}

fn plan(xpub: &str) -> Result<channels::RunPlan, channels::ChannelRefusal> {
    channels::plan(&schema::mk::SCHEMA, encode(), &form(xpub), &|_| None, "linux")
}

#[test]
fn mk_encode_takes_the_labelled_account_xpub_line() {
    for line in [
        format!("account_xpub:        {TPUB}"),
        format!("  account_xpub: {TPUB} "),
    ] {
        let p = plan(&line).unwrap_or_else(|e| panic!("{line:?}: {e:?}"));
        assert!(p.argv.iter().any(|a| a == TPUB), "{:?}", p.argv);
        assert!(!p.argv.iter().any(|a| a.contains("account_xpub")), "{:?}", p.argv);
        assert!(p.mask.iter().all(|m| !m), "a public key is not masked");
    }
}

/// Only that label before a public key: nothing else is unwrapped.
#[test]
fn a_label_does_not_make_another_value_public() {
    let entropy = "00".repeat(32);
    for line in [
        format!("account_xpub: {entropy}"),
        "account_xpub: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about".to_string(),
        format!("account_xpub: {TPUB} extra"),
        format!("master_xpub: {TPUB}"),
    ] {
        assert!(plan(&line).is_err(), "{line:?}");
    }
}
