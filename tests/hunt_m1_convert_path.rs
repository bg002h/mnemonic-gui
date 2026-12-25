//! Promise hunt 2026-12-24, M1: `convert` takes a path for an extended key,
//! public or private, and refuses one for a fingerprint.
#![cfg(target_os = "linux")]

mod hunt_common;

use hunt_common::{pick, says, sub_of, text, ABANDON};
use mnemonic_gui::form::channels;
use mnemonic_gui::schema::{self, FlagValue, FormState};

fn ran(to: &str, more: &[(&str, FlagValue)]) -> (Vec<String>, bool, String) {
    let mut st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--from", FlagValue::NodeValueComposite { node: "phrase".into(), value: ABANDON.into() }),
        ("--to", pick(to)),
        ("--path", text("m/84'/1'/7'")),
    ]);
    st.values.extend(more.iter().map(|(k, v)| (k.to_string(), v.clone())));
    let plan = channels::plan_for_run(&schema::mnemonic::SCHEMA, sub_of("convert"), &st).unwrap();
    let r = mnemonic_gui::runner::run_plan(&plan).unwrap();
    (plan.argv.clone(), r.exit_code == Some(0), String::from_utf8_lossy(&r.stdout).into_owned())
}

#[test]
fn hunt_m1_convert_takes_a_path_for_an_extended_key() {
    for to in ["xpub", "xprv"] {
        let (argv, ok, alone) = ran(to, &[]);
        assert!(ok && says(&argv, "--path", Some("m/84'/1'/7'")), "--to {to}: {argv:?}");
        // The path that is shown wins over the scheme's own account 0.
        let (argv, ok, beside) = ran(to, &[("--scheme", pick("bip84"))]);
        assert!(ok && alone == beside, "--to {to} with a scheme: {argv:?}");
    }
    let (argv, _, _) = ran("fingerprint", &[("--scheme", pick("bip84"))]);
    assert!(!says(&argv, "--path", None), "the tool refuses it: {argv:?}");
}
