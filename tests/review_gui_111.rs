//! Review of #111: what a form shows beside a descriptor or an envelope that
//! holds its own keys, and a draft of an earlier version that lost a key.
#![cfg(target_os = "linux")]

mod hunt_common;

use egui_kittest::kittest::Queryable;
use hunt_common::{blocked, mnemonic_bin, pick, says, slots, sub_of, text, window, with_form, A, ABANDON, B, LEGAL};
use mnemonic_gui::form::channels;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::card_intake::{sort_into_fields, INTAKE_KEY};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::form::slot_editor::SlotSubkey;
use mnemonic_gui::persistence;
use mnemonic_gui::schema::{self, FlagValue, FormState};

/// The key of the published "abandon ... about" words, account 0 on signet.
const OWN: &str = "wpkh([73c5da0a/84'/1'/0']tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M/<0;1>/*)";
const AT: &str = "wpkh(@0/<0;1>/*)";

fn beside(source: &str, v: FlagValue, account: i64) -> FormState {
    FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--account", FlagValue::Number(account)),
        (source, v),
    ])
}

/// The tool takes these with exit 0 and does not use them.
#[test]
fn an_account_or_slot_the_tool_does_not_use_stops_the_run() {
    let sch = &schema::mnemonic::SCHEMA;
    let own_row = slots(&[(0, SlotSubkey::Xpub, "")]);
    for sub in ["bundle", "verify-bundle", "export-wallet"] {
        let why = blocked(sch, sub_of(sub), &beside("--descriptor", text(OWN), 5));
        assert!(why.contains("--account 5 is not used"), "{sub}: {why:?}");
        // The remedy, as printed: 0 is right.
        let st = beside("--descriptor", text(OWN), 0).with_slots(own_row.clone());
        assert_eq!(blocked(sch, sub_of(sub), &st), "", "{sub}");
        let st = beside("--descriptor", text(OWN), 0)
            .with_slots(slots(&[(0, SlotSubkey::Phrase, LEGAL)]));
        let why = blocked(sch, sub_of(sub), &st);
        assert!(why.contains("Slot @0.phrase is not used"), "{sub}: {why:?}");
        // The other remedy, as printed: with the slot removed the run is open.
        let mut st = st;
        st.slots.rows.remove(0);
        assert_eq!(blocked(sch, sub_of(sub), &st), "", "{sub}");
        // A descriptor with places for its keys needs the slots.
        let st = beside("--descriptor", text(AT), 0).with_slots(slots(&[(0, SlotSubkey::Xpub, A)]));
        assert_eq!(blocked(sch, sub_of(sub), &st), "", "{sub}");
    }
    let policy = r#"{"name":"w","description_template":"wpkh(@0/**)","keys_info":["[73c5da0a/84'/1'/0']tpub"]}"#;
    assert!(blocked(sch, sub_of("bundle"), &beside("--descriptor", text(policy), 5)).contains("not used"));
    let env = |n| beside("--import-json", FlagValue::Path("/x/env.json".into()), n);
    assert!(blocked(sch, sub_of("bundle"), &env(5)).contains("--account 5 is not used"));
    assert_eq!(blocked(sch, sub_of("bundle"), &env(0)), "");
    // The envelope takes a seed for its watch-only key.
    let st = env(0).with_slots(slots(&[(0, SlotSubkey::Phrase, LEGAL)]));
    assert_eq!(blocked(sch, sub_of("bundle"), &st), "");
    // A threshold beside an envelope is greyed and not sent.
    let mut st = env(0);
    st.values.push(("--threshold".into(), FlagValue::Number(3)));
    assert!(!says(&assemble_argv(sch, sub_of("bundle"), &st), "--threshold", None));
}

/// Open question of #111: the form's own empty first row beside every source
/// of keys. The cards are those of the source, or the tool refuses.
#[test]
fn the_forms_own_row_never_costs_a_key() {
    let d = tempfile::tempdir().unwrap();
    let sch = &schema::mnemonic::SCHEMA;
    let file = |name: &str, body: &str| {
        let p = d.path().join(name);
        std::fs::write(&p, body).unwrap();
        FlagValue::Path(p.to_str().unwrap().into())
    };
    let env = std::process::Command::new(mnemonic_bin())
        .args(["import-wallet", "--network", "signet", "--format", "descriptor", "--json", "--blob", "-"])
        .stdin(std::process::Stdio::from({
            file("own.txt", OWN);
            std::fs::File::open(d.path().join("own.txt")).unwrap()
        }))
        .output()
        .unwrap();
    let envelope = String::from_utf8(env.stdout).unwrap();
    for (source, v, right) in [
        ("--descriptor", text(OWN), true),
        ("--descriptor-file", file("own2.txt", OWN), true),
        ("--import-json", file("env.json", &envelope), true),
        ("--descriptor", text(AT), false),
        ("--descriptor-file", file("at.txt", AT), false),
        ("--descriptor-file", file("at2.txt", "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))"), false),
    ] {
        let st = beside(source, v, 0).with_slots(slots(&[(0, SlotSubkey::Xpub, "")]));
        assert_eq!(blocked(sch, sub_of("bundle"), &st), "", "{source}");
        let plan = channels::plan_for_run(sch, sub_of("bundle"), &st).unwrap();
        let r = mnemonic_gui::runner::run_plan(&plan).unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr));
        if right {
            assert!(r.exit_code == Some(0) && said.contains("73c5da0a"), "{source}: {said}");
        } else {
            assert!(r.exit_code == Some(2) && said.contains("no --slot inputs supplied"), "{source}: {said}");
        }
    }
}

/// 0.73.1 left the seed slot out of its draft, so the 2-of-3 comes back as a
/// 2-of-2 that can run. The program says so once.
#[test]
fn a_draft_of_an_earlier_version_says_that_keys_may_be_missing() {
    const SAYS: &str = "Compare the number of keys";
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("state.json");
    let st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--scheme", pick("wsh-sortedmulti")),
        ("--multisig-path-family", pick("bip48")),
        ("--threshold", FlagValue::Number(2)),
    ])
    .with_slots(slots(&[(0, SlotSubkey::Xpub, A), (1, SlotSubkey::Xpub, B)]));
    persistence::save(&with_form("mnemonic:bundle", st), &path).unwrap();
    // This version's own draft lost nothing.
    assert!(persistence::load(&path).unwrap().load_notice.is_none());
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    json.as_object_mut().unwrap().remove("slots_are_kept");
    std::fs::write(&path, json.to_string()).unwrap();
    let h = window("bundle", persistence::load(&path).unwrap(), [1600.0, 3000.0]);
    assert!(!h.get_by_label("Run").is_disabled(), "the road is open");
    assert!(h.query_by_label_contains(SAYS).is_some());
}

/// F4 through "Cards (any kind)": every card of a 2-of-2 whose first key is
/// watch-only, pasted and sorted, verifies.
#[test]
fn sorted_cards_of_a_watch_only_first_cosigner_verify() {
    let out = std::process::Command::new(mnemonic_bin())
        .args(["bundle", "--network", "signet", "--scheme", "wsh-sortedmulti"])
        .args(["--multisig-path-family", "bip48", "--threshold", "2"])
        .args(["--slot", &format!("@0.xpub={A}"), "--slot", "@0.fingerprint=73c5da0a"])
        .args(["--slot", &format!("@1.phrase={LEGAL}"), "--allow-argv-secret"])
        .output()
        .unwrap();
    let printed = String::from_utf8(out.stdout).unwrap();
    let card = |l: &&str| ["ms1", "mk1", "md1"].iter().any(|k| l.starts_with(k));
    let cards: Vec<&str> = printed.lines().filter(card).collect();
    assert_eq!(cards.iter().filter(|c| c.starts_with("ms1")).count(), 1, "one seed card");
    let mut st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--scheme", pick("wsh-sortedmulti")),
        ("--multisig-path-family", pick("bip48")),
        ("--threshold", FlagValue::Number(2)),
    ])
    .with_slots(slots(&[
        (0, SlotSubkey::Xpub, A),
        (0, SlotSubkey::Fingerprint, "73c5da0a"),
        (1, SlotSubkey::Phrase, LEGAL),
    ]));
    st.secret_widgets
        .insert(INTAKE_KEY.into(), cards.iter().map(|c| SecretLineEdit::from_text(c)).collect());
    let sub = sub_of("verify-bundle");
    sort_into_fields("mnemonic", sub, &mut st).expect("sorts");
    let sch = &schema::mnemonic::SCHEMA;
    assert_eq!(blocked(sch, sub, &st), "");
    let r = mnemonic_gui::runner::run_plan(&channels::plan_for_run(sch, sub, &st).unwrap()).unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr));
    assert!(r.exit_code == Some(0) && said.contains("result: ok"), "{:?}\n{said}", r.exit_code);
}

fn sort(st: &mut FormState, cards: &[&str]) {
    let rows = cards.iter().map(|c| SecretLineEdit::from_text(c)).collect();
    st.secret_widgets.insert(INTAKE_KEY.into(), rows);
    sort_into_fields("mnemonic", sub_of("verify-bundle"), st).expect("sorts");
}

/// The public cards are sorted first, then the seed is typed and its card
/// sorted: a right backup is still right.
#[test]
fn a_seed_card_sorted_after_the_public_cards_verifies() {
    let out = std::process::Command::new(mnemonic_bin())
        .args(["bundle", "--network", "signet", "--scheme", "bip84"])
        .args([
            "--slot",
            &format!("@0.phrase={ABANDON}"),
            "--allow-argv-secret",
        ])
        .output()
        .unwrap();
    let printed = String::from_utf8(out.stdout).unwrap();
    let of = |k: &[&str]| -> Vec<&str> {
        printed
            .lines()
            .filter(|l| k.iter().any(|k| l.starts_with(k)))
            .collect()
    };
    let form = || {
        FormState::from_pairs(vec![
            ("--network", pick("signet")),
            ("--scheme", pick("bip84")),
        ])
    };
    // The form is drawn once before the holder sorts; "+ add" pressed or not.
    for added in [0, 1] {
        let mut h = window(
            "verify-bundle",
            with_form("mnemonic:verify-bundle", form()),
            [1600.0, 3000.0],
        );
        let st = h
            .state_mut()
            .form_state
            .get_mut("mnemonic:verify-bundle")
            .unwrap();
        for _ in 0..added {
            st.secret_widgets
                .get_mut("--ms1")
                .unwrap()
                .push(SecretLineEdit::new());
        }
        sort(st, &of(&["mk1", "md1"]));
        st.slots = slots(&[(0, SlotSubkey::Phrase, ABANDON)]);
        sort(st, &of(&["ms1"]));
        let sch = &schema::mnemonic::SCHEMA;
        let sub = sub_of("verify-bundle");
        assert_eq!(blocked(sch, sub, st), "");
        let r =
            mnemonic_gui::runner::run_plan(&channels::plan_for_run(sch, sub, st).unwrap()).unwrap();
        let said = String::from_utf8_lossy(&r.stdout).to_string();
        assert!(
            r.exit_code == Some(0) && said.contains("result: ok"),
            "added {added}: {said}"
        );
    }
}

/// An empty slot beside a descriptor that holds its keys: "fill it in" would
/// lead to a slot that is not used.
#[test]
fn an_empty_slot_beside_own_keys_is_to_be_removed() {
    let sch = &schema::mnemonic::SCHEMA;
    for sub in ["bundle", "verify-bundle", "export-wallet"] {
        let st = FormState::from_pairs(vec![
            ("--network", pick("signet")),
            ("--descriptor", text(OWN)),
        ])
        .with_slots(slots(&[(0, SlotSubkey::Phrase, "")]));
        let why = blocked(sch, sub_of(sub), &st);
        assert!(
            why.contains("is not used") && !why.contains("fill it in"),
            "{sub}: {why}"
        );
    }
}

/// `export-wallet --from-import-json` takes any slot and uses none.
#[test]
fn a_slot_beside_an_envelope_to_export_is_not_used() {
    let sch = &schema::mnemonic::SCHEMA;
    let form = |s: &[(u8, SlotSubkey, &str)]| {
        FormState::from_pairs(vec![
            ("--network", pick("signet")),
            ("--from-import-json", FlagValue::Path("/x/env.json".into())),
        ])
        .with_slots(slots(s))
    };
    let why = blocked(
        sch,
        sub_of("export-wallet"),
        &form(&[(0, SlotSubkey::Xpub, A)]),
    );
    assert!(
        why.contains("Slot @0.xpub is not used: the envelope holds its own keys."),
        "{why}"
    );
    assert_eq!(blocked(sch, sub_of("export-wallet"), &form(&[])), "");
}

/// Seeds at @0 and @2, their cards sorted one after the other: the row of the
/// watch-only @1 stays empty.
#[test]
fn seed_cards_sorted_one_by_one_go_to_their_keys() {
    let card = |words: &str| {
        let out = std::process::Command::new(mnemonic_bin())
            .args(["bundle", "--network", "signet", "--scheme", "bip84"])
            .args([
                "--slot",
                &format!("@0.phrase={words}"),
                "--allow-argv-secret",
            ])
            .output()
            .unwrap();
        let printed = String::from_utf8(out.stdout).unwrap();
        printed
            .lines()
            .find(|l| l.starts_with("ms1"))
            .unwrap()
            .to_string()
    };
    let (first, third) = (card(ABANDON), card(LEGAL));
    let mut st = FormState::from_pairs(vec![("--network", pick("signet"))]).with_slots(slots(&[
        (0, SlotSubkey::Phrase, ABANDON),
        (1, SlotSubkey::Xpub, A),
        (2, SlotSubkey::Phrase, LEGAL),
    ]));
    sort(&mut st, &[&first]);
    sort(&mut st, &[&third]);
    let rows: Vec<String> = st.secret_widgets["--ms1"]
        .iter()
        .map(|w| w.as_string().to_string())
        .collect();
    assert_eq!(rows, [first, String::new(), third]);
}
