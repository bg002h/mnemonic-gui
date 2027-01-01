//! codex-gui-child-argv-env (grader's policy P1-P3, Brian 2026-12-03 Q1).
//!
//! P1: the GUI never puts a secret value on a child's argv, on any OS; the
//!     interim path (resolved bytes plus `--allow-argv-secret`) is deleted.
//! P2: on Linux a secret source takes stdin, then an fd, and only then the
//!     child-only `MNEMONIC_GUI_S<i>` entry (a measured fallback).
//! P3: off Linux a plan with any secret source refuses (the form disables the
//!     field, Decision B1, on every tab); public-only forms still run.
//! Also: Debug output of a secret holder never prints it, the runner refuses a
//! masked argv token, the child never inherits a variable the user pointed an
//! `@env:` reference at, and the version probe runs with a clean environment.

use mnemonic_gui::form::channels::{self, Provenance, RunPlan, SourceValue};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::runner;
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema, SubcommandSchema};

fn sub(schema: &'static Schema, name: &str) -> &'static SubcommandSchema {
    schema
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("{} {name}", schema.cli_name))
}

const MS1: &str = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
const CANARY: &str = "CANARYSECRETWORDS";

fn ms_decode_state() -> FormState {
    let mut state = FormState::default();
    state.secret_widgets.insert(
        "positional:ms1".into(),
        vec![SecretLineEdit::from_text(MS1)],
    );
    state
}

fn restore_phrase_state(v: &str) -> FormState {
    FormState::from_pairs(vec![("--from", FlagValue::Text(format!("phrase={v}")))])
}

fn plan_on(
    schema: &'static Schema,
    s: &'static SubcommandSchema,
    state: &FormState,
    os: &str,
) -> Result<RunPlan, channels::ChannelRefusal> {
    channels::plan(schema, s, state, &|_: &str| None, os)
}

#[test]
fn codex_gui_child_argv_env_off_linux_no_plan_carries_a_secret() {
    for os in ["macos", "windows"] {
        // ms: a typed ms1 card.
        let e = plan_on(&schema::ms::SCHEMA, sub(&schema::ms::SCHEMA, "decode"), &ms_decode_state(), os)
            .expect_err("a secret source has no Run path off Linux");
        assert_eq!(e.code, "secret-field-linux-only", "{os}: {e}");
        assert!(!e.to_string().contains(MS1), "{os}: {e}");
        // mnemonic: a typed phrase in a node field.
        let e = plan_on(
            &schema::mnemonic::SCHEMA,
            sub(&schema::mnemonic::SCHEMA, "restore"),
            &restore_phrase_state(CANARY),
            os,
        )
        .expect_err("a typed phrase has no Run path off Linux");
        assert_eq!(e.code, "secret-field-linux-only", "{os}: {e}");
        assert!(!e.to_string().contains(CANARY), "{os}: {e}");
        // An `@env:` reference resolves (C1), then refuses the same way.
        let state = restore_phrase_state("@env:CODEX_GUI_REF");
        let e = channels::plan(
            &schema::mnemonic::SCHEMA,
            sub(&schema::mnemonic::SCHEMA, "restore"),
            &state,
            &|n: &str| (n == "CODEX_GUI_REF").then(|| CANARY.to_string()),
            os,
        )
        .expect_err("a referenced secret has no Run path off Linux");
        assert_eq!(e.code, "secret-field-linux-only", "{os}: {e}");
    }
}

#[test]
fn codex_gui_child_argv_env_off_linux_public_only_forms_still_plan() {
    for os in ["macos", "windows"] {
        let s = sub(&schema::md::SCHEMA, "decode");
        let state = FormState::default().with_positionals(["md1xyz"]);
        let p = plan_on(&schema::md::SCHEMA, s, &state, os).expect("a public-only form runs");
        assert!(!p.has_secrets(), "{os}");
        assert!(p.stdin.is_none() && p.env.is_empty() && p.fds.is_empty(), "{os}");
        assert!(
            !p.argv.iter().any(|t| t == channels::ALLOW_ARGV_SECRET),
            "{os}: {:?}",
            p.argv
        );
    }
}

#[test]
fn codex_gui_child_argv_env_linux_never_adds_the_argv_opt_in() {
    let s = sub(&schema::ms::SCHEMA, "decode");
    let p = plan_on(&schema::ms::SCHEMA, s, &ms_decode_state(), "linux").expect("plans on Linux");
    assert!(
        !p.argv.iter().any(|t| t == channels::ALLOW_ARGV_SECRET || t == MS1),
        "{:?}",
        p.argv
    );
    assert!(p.mask.iter().all(|m| !m), "no masked token: {:?}", p.mask);
}

#[test]
fn codex_gui_child_argv_env_debug_output_never_prints_a_secret() {
    // SourceValue
    let v = SourceValue::one(CANARY);
    assert!(!format!("{v:?}").contains(CANARY));
    let g = SourceValue::Group(vec![zeroize::Zeroizing::new(CANARY.to_string())]);
    assert!(!format!("{g:?}").contains(CANARY));
    // Assembled
    let s = sub(&schema::mnemonic::SCHEMA, "restore");
    let state = restore_phrase_state(CANARY);
    let a = channels::assemble(&schema::mnemonic::SCHEMA, s, &state);
    assert!(!format!("{a:?}").contains(CANARY), "Assembled");
    // RunPlan (stdin or env carries the value on Linux)
    let p = plan_on(&schema::mnemonic::SCHEMA, s, &state, "linux").expect("plans");
    assert!(!format!("{p:?}").contains(CANARY), "RunPlan");
    // SecretBuffer
    let mut b = mnemonic_gui::secrets::SecretBuffer::new();
    b.0.push_str(CANARY);
    assert!(!format!("{b:?}").contains(CANARY), "SecretBuffer");
    // RunResult: argv, stdout and stderr all hold the canary.
    let r = runner::run(["sh", "-c", &format!("printf {CANARY}; printf {CANARY} >&2")])
        .expect("sh runs");
    assert!(r.stdout.starts_with(CANARY.as_bytes()));
    assert!(!format!("{r:?}").contains(CANARY), "RunResult");
}

/// A `Vec<u8>` prints as decimals (`[67, 65, ...]`), which `contains(CANARY)`
/// cannot see: the first eight bytes of the canary, as `Debug` writes them.
fn canary_byte_prefix() -> String {
    let d = format!("{:?}", &CANARY.as_bytes()[..8]);
    d[1..d.len() - 1].to_string()
}

#[test]
fn codex_gui_child_argv_env_debug_output_never_prints_secret_bytes() {
    let needle = canary_byte_prefix();
    assert_eq!(needle, "67, 65, 78, 65, 82, 89, 83, 69", "the decimal form the check looks for");
    // RunResult: stdout and stderr are byte vectors.
    let r = runner::run(["sh", "-c", &format!("printf {CANARY}; printf {CANARY} >&2")])
        .expect("sh runs");
    assert!(r.stdout.starts_with(CANARY.as_bytes()) && r.stderr.starts_with(CANARY.as_bytes()));
    let d = format!("{r:?}");
    assert!(!d.contains(&needle) && !d.contains(CANARY), "RunResult: {d}");
    // RunPlan: stdin and fds are byte vectors, env a String; all three held.
    let mut p = RunPlan::plain(vec!["true".into()]);
    p.stdin = Some(zeroize::Zeroizing::new(CANARY.as_bytes().to_vec()));
    p.env.push(("MNEMONIC_GUI_S0".into(), zeroize::Zeroizing::new(CANARY.to_string())));
    p.fds.push((3, zeroize::Zeroizing::new(CANARY.as_bytes().to_vec())));
    let d = format!("{p:?}");
    assert!(!d.contains(&needle) && !d.contains(CANARY), "RunPlan: {d}");
    // SlotRow (a slot's value is a typed phrase for a private subkey).
    let row = mnemonic_gui::form::slot_model::SlotRow {
        index: 0,
        subkey: mnemonic_gui::form::slot_model::SlotSubkey::Phrase,
        value: CANARY.into(),
    };
    let d = format!("{row:?}");
    assert!(!d.contains(&needle) && !d.contains(CANARY), "SlotRow: {d}");
}

#[test]
fn codex_gui_child_argv_env_md_decompose_positional_private_key_is_refused() {
    // gui92-s1 F1: the listed positional (`md decompose <descriptors>`) holding
    // a private key refuses at plan, on every OS, before it can be a masked token.
    let s = sub(&schema::md::SCHEMA, "decompose");
    let state = FormState::default().with_positionals([
        "wsh(pk(xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi))",
    ]);
    for os in ["linux", "macos", "windows"] {
        let e = plan_on(&schema::md::SCHEMA, s, &state, os)
            .expect_err("a private key in the listed positional is refused at plan");
        assert_eq!(e.code, "private-key-in-public-field", "{os}: {e}");
        assert!(!e.to_string().contains("xprv9s21"), "{os}: the refusal never repeats the key: {e}");
    }
    // a public descriptor in the same positional still plans.
    let ok = FormState::default().with_positionals([
        "wpkh(0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798)",
    ]);
    assert!(plan_on(&schema::md::SCHEMA, s, &ok, "linux").is_ok());
}

#[test]
fn codex_gui_child_argv_env_public_slot_with_a_phrase_is_refused_invalid_public_input() {
    // gui92-s2 I2: the slot arm of validate_public_inputs. A phrase under a
    // public slot label (`@0.xpub=<phrase>`) would ride `--slot` argv.
    use mnemonic_gui::form::slot_model::{SlotRow, SlotState, SlotSubkey};
    let s = sub(&schema::mnemonic::SCHEMA, "bundle");
    assert!(s.allows_slots);
    let state = FormState::default().with_slots(SlotState {
        rows: vec![SlotRow {
            index: 0,
            subkey: SlotSubkey::Xpub,
            value: "abandon abandon abandon".into(),
        }],
    });
    for os in ["linux", "macos"] {
        let e = plan_on(&schema::mnemonic::SCHEMA, s, &state, os)
            .expect_err("a phrase under a public slot label is refused");
        assert_eq!(e.code, "invalid-public-input", "{os}: {e}");
        assert!(!e.to_string().contains("abandon"), "{os}: {e}");
    }
}

#[test]
fn codex_gui_child_argv_env_runner_refuses_a_masked_argv_token() {
    let mut plan = RunPlan::plain(vec!["sh".into(), "-c".into(), format!("echo {CANARY}")]);
    plan.mask[2] = true;
    let e = runner::run_plan(&plan).expect_err("a secret token on argv is refused, not run");
    assert!(
        !e.to_string().contains(CANARY),
        "the refusal never repeats the token: {e}"
    );
    assert!(e.to_string().contains("secret"), "{e}");
}

#[test]
fn codex_gui_child_argv_env_child_never_inherits_the_referenced_variable() {
    std::env::set_var("CODEX_GUI_REFVAR", CANARY);
    let s = sub(&schema::mnemonic::SCHEMA, "restore");
    let state = restore_phrase_state("@env:CODEX_GUI_REFVAR");
    let mut plan = channels::plan(
        &schema::mnemonic::SCHEMA,
        s,
        &state,
        &|n: &str| std::env::var(n).ok(),
        "linux",
    )
    .expect("plans");
    assert!(plan
        .bindings
        .iter()
        .any(|b| b.provenance.contains(&Provenance::Env("CODEX_GUI_REFVAR".into()))));
    // Swap in a harmless program; keep the bindings (the runner reads them).
    plan.argv = vec![
        "sh".into(),
        "-c".into(),
        "printf '%s' \"${CODEX_GUI_REFVAR-unset}\"".into(),
    ];
    plan.mask = vec![false; 3];
    plan.stdin = None;
    plan.env.clear();
    plan.fds.clear();
    let r = runner::run_plan(&plan).expect("runs");
    assert_eq!(String::from_utf8_lossy(&r.stdout), "unset");
}

#[test]
fn codex_gui_child_argv_env_version_probe_runs_with_a_clean_environment() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("codex_gui_probe");
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join("fake-mnemonic");
    let pin = mnemonic_gui::cli_version::pinned_version_for("mnemonic").unwrap();
    std::fs::write(
        &script,
        "#!/bin/sh\nif [ -n \"${CODEX_GUI_PROBE_CANARY+x}\" ]; then echo leaked >&2; exit 3; fi\n\
         echo 'REPORTED'\n".replace("REPORTED", pin),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("CODEX_GUI_PROBE_CANARY", CANARY);
    let out = mnemonic_gui::cli_version::run_probe(
        &script.to_string_lossy(),
        "--version",
        std::time::Duration::from_secs(5),
    )
    .expect("the probe runs with a clean environment and still reads the version");
    assert_eq!(out.trim(), pin);
    mnemonic_gui::cli_version::check_reported(pin, &out).expect("version gate reads it");
}

#[test]
fn codex_gui_child_argv_env_md_private_key_in_a_public_field_is_refused() {
    let s = sub(&schema::md::SCHEMA, "shape-key");
    let state = FormState::from_pairs(vec![(
        "--descriptor",
        FlagValue::Text("wsh(pk(xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi))".into()),
    )]);
    for os in ["linux", "macos"] {
        let e = plan_on(&schema::md::SCHEMA, s, &state, os).expect_err("a private key on md's argv is refused");
        assert_eq!(e.code, "private-key-in-public-field", "{os}: {e}");
    }
}

#[test]
fn codex_gui_child_argv_env_linux_single_secret_takes_stdin_before_the_environment() {
    let s = sub(&schema::mnemonic::SCHEMA, "restore");
    let p = plan_on(&schema::mnemonic::SCHEMA, s, &restore_phrase_state(CANARY), "linux").expect("plans");
    assert!(p.env.is_empty(), "no environment entry when stdin is free: {:?}", p.bindings.iter().map(|b| b.binding.kind).collect::<Vec<_>>());
    assert!(p.stdin.is_some());
}

#[test]
fn codex_gui_child_argv_env_linux_pipe_fd_before_the_environment() {
    // gui-planner-fd-before-env: `repair --ms1` measures stdin (`-`), an
    // environment reference and an fd (`--in`, or `@fd:N` where the pinned CLI
    // has it). Two of them: the first takes the free stdin, the second takes
    // the fd, not the environment.
    let one = |v: &str| channels::PlanSource {
        key: "mnemonic repair --ms1".into(),
        form: channels::SourceForm::Value,
        value: SourceValue::one(v),
    };
    let planned = channels::plan_sources(
        &[one(MS1), one(MS1)],
        channels::channel_table(),
        channels::policy(),
        "linux",
        &|_: &str| None,
        channels::PlanOptions::default(),
    )
    .expect("plans");
    let kinds: Vec<_> = planned.bindings.iter().map(|b| b.kind).collect();
    assert_eq!(kinds[0], channels::ChannelKind::DashValue, "{kinds:?}");
    assert!(kinds[1].is_fd(), "{kinds:?}");
}
