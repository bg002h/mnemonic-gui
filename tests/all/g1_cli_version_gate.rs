//! Bug hunt 2026-11-25 G1: no runtime check of the spawned CLI's version.
//!
//! The planner sends a secret as `@env:MNEMONIC_GUI_S<i>` (or `-`, or
//! `/dev/fd/N`) on Linux, measured against the pinned binaries only. An older
//! CLI first on `$PATH` can take that reference literally as the secret. The
//! gate (`cli_version::gate_run`, called by the app's `spawn_and_capture`
//! before every run) refuses a run unless the binary reports a version at
//! least the pinned one, and never alters a plan it admits.

use mnemonic_gui::cli_version::{gate_run, pinned_version_for};
use mnemonic_gui::form::channels;
use mnemonic_gui::schema::{self, FlagValue, FormState, SubcommandSchema};

const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

fn restore() -> &'static SubcommandSchema {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == "restore")
        .expect("restore subcommand")
}

fn env_ref_plan() -> channels::RunPlan {
    let st = FormState::from_pairs(vec![("--from", FlagValue::Text("ms1=@env:SEED".into()))]);
    let env = |k: &str| (k == "SEED").then(|| MS1.to_string());
    let p =
        channels::plan(&schema::mnemonic::SCHEMA, restore(), &st, &env, "linux").expect("planned");
    assert!(
        p.argv.iter().any(|t| t == "ms1=-") && p.stdin.is_some(),
        "precondition: the private path sends the card over stdin (policy P2): {:?}",
        p.argv
    );
    p
}

#[test]
fn g1_env_reference_to_an_older_cli_is_refused() {
    let p = env_ref_plan();
    let mut probed = None;
    let r = gate_run(&p, |bin| {
        probed = Some(bin.to_string());
        Ok("mnemonic 0.25.0\n".to_string())
    });
    assert_eq!(probed.as_deref(), Some("mnemonic"));
    let err = r.expect_err("an older CLI must be refused");
    assert!(err.contains("older than the pinned mnemonic "), "{err}");
}

#[test]
fn g1_a_different_program_named_like_the_cli_is_refused() {
    let p = env_ref_plan();
    assert!(gate_run(&p, |_| Ok("something-else 3.0.0\n".into())).is_err());
    assert!(gate_run(&p, |_| Err("exit 2".into())).is_err());
}

#[test]
fn g1_pinned_or_newer_cli_passes_and_the_plan_is_untouched() {
    let p = env_ref_plan();
    let before = (
        p.argv.clone(),
        p.mask.clone(),
        String::from_utf8_lossy(p.stdin.as_ref().unwrap()).into_owned(),
    );
    let pinned = pinned_version_for("mnemonic").unwrap().to_string();
    assert_eq!(gate_run(&p, |_| Ok(format!("{pinned}\n"))), Ok(()));
    assert_eq!(gate_run(&p, |_| Ok("mnemonic 9.0.0\n".into())), Ok(()));
    let after = (
        p.argv.clone(),
        p.mask.clone(),
        String::from_utf8_lossy(p.stdin.as_ref().unwrap()).into_owned(),
    );
    assert_eq!(before, after);
    assert_eq!(
        after.2.trim_end(), MS1,
        "the secret reaching a correct CLI is unchanged"
    );
}

#[test]
fn g1_public_run_is_probed_too() {
    let st = FormState::from_pairs(vec![(
        "--from",
        FlagValue::Text("xpub=xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8".into()),
    )]);
    let none = |_: &str| None;
    // `addresses` takes xpub=; `restore` does not (journey 2026-12-23 c1).
    let addresses = schema::mnemonic::SCHEMA.subcommands.iter().find(|s| s.name == "addresses").unwrap();
    let p = channels::plan(&schema::mnemonic::SCHEMA, addresses, &st, &none, "linux").unwrap();
    assert!(!p.has_secrets());
    let mut probed = false;
    let r = gate_run(&p, |_| {
        probed = true;
        Ok("mnemonic 0.25.0\n".into())
    });
    let err = r.expect_err("an older CLI must be refused without a secret too");
    assert!(probed && err.contains("older than the pinned mnemonic "), "{err}");
    assert!(!err.contains("secret"), "{err}");
}

/// The app wires the gate into `spawn_and_capture`, the single choke point
/// every Run (confirmed or not) passes through, before `runner::run_plan`.
#[test]
fn g1_spawn_and_capture_calls_the_gate_before_spawning() {
    let src = include_str!("../../src/app_window.rs");
    let f = src
        .find("fn spawn_and_capture(")
        .expect("spawn_and_capture exists");
    let body = &src[f..];
    let gate = body
        .find("cli_version::gate_run(")
        .expect("spawn_and_capture must call the version gate");
    // Exit-code spec §7j: the spawn site is `run_plan_decoded`.
    let spawn = body.find("runner::run_plan_decoded(").expect("spawn site");
    assert!(gate < spawn, "the gate must run before the spawn");
}

/// Review m5 / F-M1: the refusal names the private channels the Run really
/// uses and warns that the Copy command is not safe with that binary. There is
/// no argv wording any more (codex-gui-child-argv-env, policy P1).
#[test]
fn g1_refusal_text_names_the_private_channels_and_warns_about_copy() {
    let linux = gate_run(&env_ref_plan(), |_| Ok("mnemonic 0.25.0\n".into())).unwrap_err();
    assert!(linux.contains("over private channels (@env:"), "{linux}");
    assert!(!linux.contains("--allow-argv-secret"), "{linux}");
    assert!(linux.contains("older than the pinned mnemonic "), "{linux}");
    assert!(
        linux.contains("The copied command (Copy buttons) is not safe with this binary either"),
        "{linux}"
    );
}
