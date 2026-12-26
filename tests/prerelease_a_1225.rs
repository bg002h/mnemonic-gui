//! Pre-release review 2026-12-25, half A: the command says what the window
//! shows, and the window says what the program does. Real programs, signet,
//! published phrases.
#![cfg(target_os = "linux")]

mod hunt_common;

use hunt_common::{blocked, mnemonic_bin, pick, says, slots, sub_of, text, window, with_form, Window, A, ABANDON, B, LEGAL};
use mnemonic_gui::form::channels;
use mnemonic_gui::form::conditional::descriptor_non_canonical_default_path_notice;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::slot_editor::SlotSubkey;
use mnemonic_gui::schema::{self, FlagValue, FormState};

/// What `mnemonic bundle` prints for these arguments.
fn bundle(args: &[&str]) -> (String, String) {
    let out = std::process::Command::new(mnemonic_bin())
        .args(["bundle", "--network", "signet", "--allow-argv-secret"])
        .args(args)
        .output()
        .unwrap();
    let said = |b: Vec<u8>| String::from_utf8(b).unwrap();
    (said(out.stdout), said(out.stderr))
}

fn cards<'a>(printed: &'a str, kind: &str) -> Vec<&'a str> {
    let found: Vec<&str> = printed.lines().filter(|l| l.starts_with(kind)).collect();
    assert!(!found.is_empty(), "no {kind} card in {printed}");
    found
}

/// Run the form as the Run button does.
fn run(sub: &str, st: &FormState) -> (Option<i32>, String) {
    let sch = &schema::mnemonic::SCHEMA;
    assert_eq!(blocked(sch, sub_of(sub), st), "", "{sub}: the road is open");
    let plan = channels::plan_for_run(sch, sub_of(sub), st).unwrap();
    let r = mnemonic_gui::runner::run_plan(&plan).unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr));
    (r.exit_code, said)
}

/// "Set" on `--account` shows 0. The cards are of account 5: the program
/// refuses a typed 0 and, without the flag, takes the account from the card.
#[test]
fn an_account_of_0_that_was_set_is_sent() {
    let seed = format!("@0.phrase={ABANDON}");
    let (printed, _) =
        bundle(&["--scheme", "bip84", "--account", "5", "--md1-form=template", "--slot", &seed]);
    let md1 = cards(&printed, "md1")[0];
    let mut form = vec![
        ("--network", pick("signet")),
        ("--account", FlagValue::Number(0)),
        ("--md1", text(md1)),
    ];
    for c in cards(&printed, "mk1") {
        form.push(("--mk1", text(c)));
    }
    let verify = FormState::from_pairs(form).with_slots(slots(&[(0, SlotSubkey::Phrase, ABANDON)]));
    let restore = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--account", FlagValue::Number(0)),
        ("--md1", text(md1)),
        ("--from", text(&format!("phrase={ABANDON}"))),
    ]);
    let mut wrong = Vec::new();
    for (sub, st) in [("verify-bundle", verify), ("restore", restore)] {
        let (code, said) = run(sub, &st);
        if code != Some(2) || !said.contains("m/84'/1'/5'") {
            wrong.push(format!("{sub}: the form says account 0, the cards are of account 5: exit {code:?}\n{said}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    // A form that nobody set an account in still sends none.
    let st = FormState::from_pairs(vec![("--network", pick("signet")), ("--md1", text(md1))]);
    assert!(!says(&assemble_argv(&schema::mnemonic::SCHEMA, sub_of("restore"), &st), "--account", None));
}

fn painted(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
        egui::Shape::Vec(v) => v.iter().for_each(|s| painted(s, out)),
        _ => {}
    }
}

fn texts(h: &Window) -> Vec<String> {
    let mut out = Vec::new();
    for s in &h.output().shapes {
        painted(&s.shape, &mut out);
    }
    out
}

/// The lines that name a key path in this form, with this descriptor and an
/// empty `@0.path` row.
fn paths_named(sub: &str, descriptor: &str) -> Vec<String> {
    let st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--descriptor", text(descriptor)),
    ])
    .with_slots(slots(&[(0, SlotSubkey::Path, "")]));
    let h = window(sub, with_form(&format!("mnemonic:{sub}"), st), [1600.0, 3000.0]);
    texts(&h).into_iter().filter(|t| t.contains("m/48'") || t.contains("m/87'")).collect()
}

/// The path that the form names for a key without an origin is the one that
/// `mnemonic bundle` gives it, and it names none where the program takes none.
#[test]
fn the_form_names_the_default_path_the_program_takes() {
    let (one, two) = (format!("@0.phrase={ABANDON}"), format!("@1.phrase={LEGAL}"));
    let mut wrong = Vec::new();
    for (descriptor, path) in [
        ("wsh(or_d(pk(@0/<0;1>/*),and_v(v:pk(@1/<0;1>/*),older(144))))", "m/48'/1'/0'/2'"),
        ("sh(wsh(or_d(pk(@0/<0;1>/*),and_v(v:pk(@1/<0;1>/*),older(144)))))", "m/48'/1'/0'/1'"),
        ("sh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))", "m/87'/1'/0'"),
        ("tr(@0/<0;1>/*,and_v(v:pk(@1/<0;1>/*),older(144)))", "m/87'/1'/0'"),
    ] {
        let (_, said) = bundle(&["--descriptor", descriptor, "--slot", &one, "--slot", &two]);
        assert!(said.contains(path), "{descriptor}: the program says {said}");
        for sub in ["bundle", "verify-bundle"] {
            let named = paths_named(sub, descriptor);
            // The notice, and the grey hint of the empty row.
            let notice = named.iter().any(|t| t.contains(&format!("default to {path} (")));
            let hint = named.iter().any(|t| t == path);
            if !notice || !hint || named.len() != 2 {
                wrong.push(format!("{sub} {descriptor}: the program takes {path}, the form names {named:?}"));
            }
        }
        // `export-wallet` takes no `@N` in a descriptor, so no path for one either.
        let named = paths_named("export-wallet", descriptor);
        if !named.is_empty() {
            wrong.push(format!("export-wallet {descriptor}: refused by the program, the form names {named:?}"));
        }
    }
    // One key: the program takes no default and asks for the path.
    let one_key = "wsh(and_v(v:pk(@0/<0;1>/*),older(144)))";
    let (_, said) = bundle(&["--descriptor", one_key, "--slot", &one]);
    assert!(said.contains("no default origin is assumed"), "{said}");
    let named = paths_named("bundle", one_key);
    if !named.is_empty() {
        wrong.push(format!("bundle {one_key}: refused by the program, the form names {named:?}"));
    }
    // Keys written out, in a descriptor or in a policy: no default for them either.
    let written = format!("wsh(or_d(pk({A}/<0;1>/*),and_v(v:pk({B}/<0;1>/*),older(144))))");
    let policy = format!(
        r#"{{"name":"x","description_template":"wsh(or_d(pk(@0/**),and_v(v:pk(@1/**),older(144))))","keys_info":["{A}","{B}"]}}"#
    );
    for descriptor in [written, policy] {
        let (_, said) = bundle(&["--descriptor", &descriptor]);
        assert!(said.contains("error:"), "{said}");
        if let Some(notice) = descriptor_non_canonical_default_path_notice(&descriptor, "signet", 0) {
            wrong.push(format!("{descriptor}: refused by the program, the form says {notice}"));
        }
    }
    assert!(wrong.is_empty(), "{} wrong places:\n{}", wrong.len(), wrong.join("\n"));
}
