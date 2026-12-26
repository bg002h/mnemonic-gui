//! Pre-release review 2026-12-25, half B: a question and a verdict belong to
//! the form that they were made from, a private key stays off every command
//! line, and a release of the GUI asks for released programs.
#![cfg(target_os = "linux")]

mod hunt_common;

use std::os::unix::fs::PermissionsExt;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use hunt_common::{pick, sub_of, text, window, with_form, Window, A, ABANDON};
use mnemonic_gui::form::tree_model::{from_spec_json, TreeState};
use mnemonic_gui::schema::{FlagValue, FormState, TaggedOrIndexedValue};

const MADE: &str = "tb1q-of-this-run";
const CONFIRM: &str = "Confirm secret-bearing run";
/// The published test phrase's account key, `m/84h/1h/0h` on signet.
const PRIVATE: &str = "tprv8fSjiqEQ8YG7Ro7gw2ScwcvweYuuWi1ZzGUtrPz918HvDtBzL5s2voFTrN4y3yUwj5cYD54pLhxk6NKCzHUjcka3zbKjbTEcsuAnkzbjhkL";

/// A `mnemonic` alone on `$PATH`: writes its arguments to `args`, prints
/// `answer`. (nextest runs each row in its own process.)
fn program(answer: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("mnemonic");
    let args = d.path().join("args");
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo mnemonic 99.0.0; exit; fi\n\
         echo \"$@\" >> '{}'\necho '{answer}'\n",
        args.display()
    );
    std::fs::write(&p, script).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("PATH", d.path());
    std::env::set_var("HOME", d.path());
    d
}

/// The arguments of every run so far.
fn args(d: &tempfile::TempDir) -> String {
    std::fs::read_to_string(d.path().join("args")).unwrap_or_default()
}

/// A press of the mouse on the last `label`: what lies on top takes it.
fn press(h: &mut Window, label: &str) {
    h.query_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).simulate_click();
    h.run();
}

/// The addresses form, its secret question open, in the window's first size.
fn asked() -> (tempfile::TempDir, Window) {
    let d = program(MADE);
    let st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--address-type", text("p2wpkh")),
        ("--from", text(&format!("phrase={ABANDON}"))),
    ]);
    let mut h = window("addresses", with_form("mnemonic:addresses", st), [920.0, 720.0]);
    press(&mut h, "Run");
    assert!(h.query_by_label(CONFIRM).is_some(), "no question");
    (d, h)
}

/// Nothing is left that could run the first form's command here.
fn question_gone(h: &mut Window) {
    if h.query_by_label(CONFIRM).is_some() {
        press(h, "Run");
        assert!(
            h.query_by_label_contains(MADE).is_none(),
            "the result of `addresses` stands under another form"
        );
        panic!("the question of `addresses` stands over another form");
    }
}

#[test]
fn a_question_goes_when_another_tab_is_chosen() {
    let (_d, mut h) = asked();
    press(&mut h, "md");
    question_gone(&mut h);
}

#[test]
fn a_question_goes_when_another_form_is_chosen() {
    let (_d, mut h) = asked();
    h.query_all_by_role(Role::ComboBox).next().expect("the list of forms").simulate_click();
    h.run();
    press(&mut h, sub_of("bundle").human_name);
    question_gone(&mut h);
}

#[test]
fn a_replace_question_goes_when_another_tab_is_chosen() {
    let d = program(MADE);
    let old = d.path().join("old.txt");
    std::fs::write(&old, "old").unwrap();
    let old = old.to_string_lossy().into_owned();
    let st = FormState::from_pairs(vec![
        ("--from", text(&format!("phrase={ABANDON}"))),
        ("--json-out", FlagValue::Path(old)),
    ]);
    let form = with_form("mnemonic:seedqr-encode", st);
    let mut h = window("seedqr-encode", form, [920.0, 720.0]);
    press(&mut h, "Run");
    assert!(h.query_by_label("Replace").is_some(), "no question");
    press(&mut h, "md");
    assert!(h.query_by_label("Replace").is_none(), "the question stands over another form");
}

fn build_descriptor(st: FormState) -> Window {
    let form = with_form("mnemonic:build-descriptor", st);
    window("build-descriptor", form, [1400.0, 2400.0])
}

#[test]
fn a_private_key_in_a_public_field_reaches_no_command_line() {
    for field in ["--key", "--recovery-key"] {
        let d = program("{}");
        let mut key = text(A);
        let mut recovery = text(A);
        *(if field == "--key" { &mut key } else { &mut recovery }) = text(PRIVATE);
        let mut h = build_descriptor(FormState::from_pairs(vec![
            ("--scheme", pick("simple-timelocked-inheritance")),
            ("--network", pick("signet")),
            ("--key", key),
            ("--recovery-key", recovery),
            ("--older", FlagValue::Number(144)),
        ]));
        press(&mut h, "Edit as tree…");
        assert!(!args(&d).contains("tprv"), "{field}: {}", args(&d));
        let why = "edit as tree failed";
        assert!(h.query_by_label_contains(why).is_some(), "{field}: nothing says why");
    }
}

#[test]
fn a_verdict_goes_when_the_network_or_an_allowed_rule_changes() {
    let d = program(r#"{"descriptor":"wsh(of-this-check)","cost":null,"diagnostics":[]}"#);
    let raw = include_str!("fixtures/descriptor_builder/kofn-recovery.json");
    let mut tree = TreeState::fresh();
    tree.import_root(from_spec_json(&serde_json::from_str(raw).unwrap()).unwrap());
    tree.enabled = true;
    let mut st = FormState::from_pairs(vec![
        ("--network", pick("mainnet")),
        ("--allow", pick("sigless-branch")),
    ]);
    st.tree = Some(tree);
    let mut h = build_descriptor(st);
    let passed = |h: &Window| h.query_by_label_contains("gate passed").is_some();
    for (flag, now) in [("--network", "signet"), ("--allow", "")] {
        press(&mut h, "Validate");
        assert!(passed(&h), "no verdict: {}", args(&d));
        h.run_steps(5);
        assert!(passed(&h), "an unchanged form keeps its verdict");
        let form = h.state_mut().form_state.get_mut("mnemonic:build-descriptor").unwrap();
        form.values.iter_mut().find(|(k, _)| k == flag).unwrap().1 = pick(now);
        h.run();
        assert!(!passed(&h), "the verdict was given before {flag} changed");
    }
}

/// `--scheme tr-multi-a --threshold 2 --taproot-internal-key @0` over three keys
/// gives `tr(@0,multi_a(2,@1,@2))`: BIP-341 lets the internal key spend by itself.
#[test]
fn a_cosigner_as_the_internal_key_is_said_to_spend_alone() {
    let _d = program("{}");
    for (key, said) in [
        (TaggedOrIndexedValue::Indexed(1), true),
        (TaggedOrIndexedValue::Tag("nums".into()), false),
    ] {
        let st = FormState::from_pairs(vec![
            ("--network", pick("signet")),
            ("--scheme", pick("tr-multi-a")),
            ("--threshold", FlagValue::Number(2)),
            ("--taproot-internal-key", FlagValue::TaggedOrIndexed(key)),
        ]);
        let form = with_form("mnemonic:export-wallet", st);
        let h = window("export-wallet", form, [1400.0, 2400.0]);
        let note = h.query_by_label_contains("Key @1 alone can spend").is_some();
        assert_eq!(note, said);
    }
}

/// The version check compares numbers. A pin such as `0.114.0+249b81c6` lets
/// the released 0.115.0 through, which makes key cards that this GUI's `mk`
/// does not read; and no `cargo install --tag` finds it.
#[test]
fn a_release_of_the_gui_pins_released_programs() {
    let gui = semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
    if !gui.pre.is_empty() {
        return; // work in progress may pin commits
    }
    let of_commits: Vec<&str> = hunt_common::schemas()
        .iter()
        .map(|(_, s)| s.pinned_version)
        .filter(|p| p.contains('+') || p.contains("-dev"))
        .collect();
    assert!(of_commits.is_empty(), "version {gui} pins programs nobody can install: {of_commits:?}");
}

/// T3: Validate and "Edit as tree…" start only the `mnemonic` that passes the
/// version check, as Run does.
#[test]
fn an_older_mnemonic_is_not_started_by_the_tree_buttons() {
    let d = program("{}");
    let p = d.path().join("mnemonic");
    let old = std::fs::read_to_string(&p).unwrap().replace("99.0.0", "0.1.0");
    std::fs::write(&p, old).unwrap();
    let raw = include_str!("fixtures/descriptor_builder/kofn-recovery.json");
    let mut tree = TreeState::fresh();
    tree.import_root(from_spec_json(&serde_json::from_str(raw).unwrap()).unwrap());
    tree.enabled = true;
    let mut st = FormState::from_pairs(vec![("--network", pick("signet"))]);
    st.tree = Some(tree);
    let mut h = build_descriptor(st);
    press(&mut h, "Validate");
    assert_eq!(args(&d), "");
    assert!(h.query_by_label_contains("validate refused").is_some());

    let mut h = build_descriptor(FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--scheme", pick("simple-timelocked-inheritance")),
        ("--older", FlagValue::Number(144)),
    ]));
    press(&mut h, "Edit as tree…");
    assert_eq!(args(&d), "");
    assert!(h.query_by_label_contains("made for mnemonic").is_some());
}

/// R5: a wait is not a bare number (BIP-68: bit 22 counts units of 512
/// seconds; BIP-65: 500000000 and above is a date).
#[test]
fn the_tree_says_what_a_wait_means() {
    use mnemonic_gui::form::tree_form::wait_note;
    let now = 1_800_000_000;
    let says = |kind, n| wait_note(kind, n, now).unwrap();
    assert_eq!(says("older", 144), "waits 144 blocks (about 1.0 days at 10 minutes a block)");
    assert_eq!(says("older", 4_194_305), "waits 512 seconds (about 0.0 days)");
    assert!(says("older", 65_537).contains("waits 1 blocks"));
    assert!(says("older", 65_537).contains("ignores the other bits"));
    assert_eq!(says("after", 800_000), "not before block height 800000");
    assert_eq!(says("after", 500_000_000), "not before 1985-11-05 (UTC): already past");
    assert_eq!(says("after", 1_893_456_000), "not before 2030-01-01 (UTC)");
    assert_eq!(wait_note("pk_k", 5, now), None);
}

/// Half A: with "show stderr" off, the window says that stderr holds text.
#[test]
fn hidden_stderr_is_said_to_be_there() {
    let d = program(MADE);
    let p = d.path().join("mnemonic");
    let loud = std::fs::read_to_string(&p).unwrap() + "echo warning-of-this-run >&2\n";
    std::fs::write(&p, loud).unwrap();
    let st = FormState::from_pairs(vec![("--network", pick("signet"))]);
    let form = with_form("mnemonic:build-descriptor", st);
    let mut h = window("build-descriptor", form, [1400.0, 2400.0]);
    press(&mut h, "show stderr");
    press(&mut h, "Run");
    assert!(h.query_by_label_contains("tick \"show stderr\"").is_some(), "nothing says");
    assert!(h.query_by_label_contains("warning-of-this-run").is_none());
    press(&mut h, "show stderr");
    assert!(h.query_by_label_contains("tick \"show stderr\"").is_none());
}
