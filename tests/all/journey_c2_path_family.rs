//! Journey 2026-12-23 c2: `--multisig-path-family` goes to the tool only when
//! the chosen scheme is a multisig one, on every form that has it; and a
//! bundle made through the program verifies through the program, for every
//! one-key scheme and for a multisig one, with the pinned `mnemonic`.

use mnemonic_gui::form::channels;
use mnemonic_gui::form::conditional::{MULTISIG_TEMPLATES, SINGLE_SIG_TEMPLATES};
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::form::slot_model::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::form::widget::default_flag_value_for_flag;
use mnemonic_gui::schema::{self, FlagValue, FormState, SubcommandSchema};

const FAMILY: &str = "--multisig-path-family";
const PHRASE_A: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const PHRASE_B: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

fn sub(name: &str) -> &'static SubcommandSchema {
    schema::mnemonic::SCHEMA.subcommands.iter().find(|s| s.name == name).unwrap()
}

/// A form as the window holds it once every flag was drawn: each flag at its
/// widget's first value, then `set`.
fn drawn(s: &SubcommandSchema, set: &[(&str, FlagValue)]) -> FormState {
    let mut st = FormState::default();
    for f in s.flags {
        if f.repeating || mnemonic_gui::secrets::flag_is_secret(f) || f.name == "--slot" {
            continue;
        }
        let v = set
            .iter()
            .find(|(k, _)| *k == f.name)
            .map(|(_, v)| v.clone())
            .unwrap_or_else(|| default_flag_value_for_flag(f));
        st.values.push((f.name.to_string(), v));
    }
    st
}

fn forms_with_family() -> Vec<&'static SubcommandSchema> {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .filter(|s| s.flags.iter().any(|f| f.name == FAMILY))
        .collect()
}

#[test]
fn c2_path_family_is_sent_only_with_a_multisig_scheme() {
    let forms = forms_with_family();
    let names: Vec<_> = forms.iter().map(|s| s.name).collect();
    assert_eq!(names.len(), 3, "bundle, verify-bundle, export-wallet: {names:?}");
    let mut bad = Vec::new();
    for s in forms {
        for scheme in SINGLE_SIG_TEMPLATES.iter().chain(MULTISIG_TEMPLATES).chain(&[""]) {
            // A family the holder chose, left over from any scheme.
            let st = drawn(
                s,
                &[
                    ("--scheme", FlagValue::Dropdown(scheme.to_string())),
                    (FAMILY, FlagValue::Dropdown("bip87".into())),
                ],
            );
            let sent = assemble_argv(&schema::mnemonic::SCHEMA, s, &st).iter().any(|t| t == FAMILY);
            if sent != MULTISIG_TEMPLATES.contains(scheme) {
                bad.push(format!("{} --scheme {scheme:?}: sent = {sent}", s.name));
            }
        }
        // A descriptor turns --scheme off, so no scheme is chosen.
        let st = drawn(
            s,
            &[
                ("--scheme", FlagValue::Dropdown("wsh-sortedmulti".into())),
                ("--descriptor", FlagValue::Text("wpkh(@0/<0;1>/*)".into())),
                (FAMILY, FlagValue::Dropdown("bip87".into())),
            ],
        );
        let argv = assemble_argv(&schema::mnemonic::SCHEMA, s, &st);
        if argv.iter().any(|t| t == FAMILY) && !argv.iter().any(|t| t == "--scheme") {
            bad.push(format!("{}: sent beside a descriptor", s.name));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn gui_run(name: &str, st: &FormState) -> (Option<i32>, String, String) {
    let mut plan = channels::plan(&schema::mnemonic::SCHEMA, sub(name), st, &|_: &str| None, "linux")
        .unwrap_or_else(|r| panic!("{name}: {r}"));
    assert!(!plan.argv.iter().any(|t| t.contains("abandon") || t.contains("legal")));
    plan.argv[0] = std::env::var("MNEMONIC_BIN").unwrap();
    let r = mnemonic_gui::runner::run_plan(&plan).expect("runner");
    (
        r.exit_code,
        String::from_utf8_lossy(&r.stdout).into_owned(),
        String::from_utf8_lossy(&r.stderr).into_owned(),
    )
}

#[test]
fn c2_a_bundle_verifies_for_every_one_key_scheme_and_a_multisig_one() {
    if std::env::var("MNEMONIC_BIN").map_or(true, |p| p.trim().is_empty()) {
        eprintln!("SKIP journey_c2: MNEMONIC_BIN is unset");
        return;
    }
    let mut bad = Vec::new();
    for scheme in SINGLE_SIG_TEMPLATES.iter().chain(&["wsh-sortedmulti"]) {
        let multi = MULTISIG_TEMPLATES.contains(scheme);
        let seeds: &[&str] = if multi { &[PHRASE_A, PHRASE_B] } else { &[PHRASE_A] };
        let mut set = vec![
            ("--scheme", FlagValue::Dropdown(scheme.to_string())),
            ("--network", FlagValue::Dropdown("signet".into())),
        ];
        if multi {
            set.push(("--threshold", FlagValue::Number(2)));
            set.push((FAMILY, FlagValue::Dropdown("bip48".into())));
        }
        let slots = SlotState {
            rows: seeds
                .iter()
                .enumerate()
                .map(|(i, p)| SlotRow {
                    index: i as u8,
                    subkey: SlotSubkey::Phrase,
                    value: p.to_string(),
                })
                .collect(),
        };
        let st = drawn(sub("bundle"), &set).with_slots(slots.clone());
        let (code, out, err) = gui_run("bundle", &st);
        assert_eq!(code, Some(0), "bundle {scheme}: {err}");

        let mut v = drawn(sub("verify-bundle"), &set).with_slots(slots);
        for line in out.lines() {
            for hrp in ["mk1", "md1"] {
                if line.starts_with(hrp) {
                    v.values.push((format!("--{hrp}"), FlagValue::Text(line.into())));
                }
            }
            if line.starts_with("ms1") {
                v.secret_widgets.entry("--ms1".into()).or_default().push(SecretLineEdit::from_text(line));
            }
        }
        let (code, out, err) = gui_run("verify-bundle", &v);
        if code != Some(0) || !out.lines().any(|l| l.trim() == "result: ok") {
            bad.push(format!("{scheme}: exit {code:?}\n{out}\n{err}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n---\n"));
}
