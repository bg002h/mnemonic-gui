//! Promise hunt 2026-12-24, F4: an empty ms1 row marks a watch-only cosigner,
//! and the tool counts the cards by their place.

use crate::hunt_common;

use std::process::Command;

use egui_kittest::kittest::Queryable;
use hunt_common::{blocked, mnemonic_bin, pick, slots, sub_of, text, window, with_form, A, LEGAL};
use mnemonic_gui::form::channels;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::form::slot_editor::SlotSubkey;
use mnemonic_gui::schema::{self, FlagValue, FormState};

fn rows(sub: &str, cards: &[&str]) -> Vec<String> {
    let mut st = FormState::default();
    st.secret_widgets
        .insert("--ms1".into(), cards.iter().map(|c| SecretLineEdit::from_text(c)).collect());
    let argv = assemble_argv(&schema::mnemonic::SCHEMA, sub_of(sub), &st);
    argv.windows(2).filter(|w| w[0] == "--ms1").map(|w| w[1].clone()).collect()
}

#[test]
fn hunt_f4_an_empty_ms1_row_keeps_its_place() {
    for sub in ["verify-bundle", "import-wallet"] {
        assert_eq!(rows(sub, &["", "ms1a"]), ["", "ms1a"], "{sub}");
        assert_eq!(rows(sub, &["ms1a", "", "ms1b"]), ["ms1a", "", "ms1b"], "{sub}");
        // No card at all is no card: the tool then expects none.
        assert!(rows(sub, &[""]).is_empty(), "{sub}");
    }
    // Elsewhere the place of a card says nothing.
    assert_eq!(rows("inspect", &["", "ms1a"]), ["ms1a"]);
}

fn flat(v: &serde_json::Value) -> Vec<String> {
    match v {
        serde_json::Value::Array(a) => a.iter().flat_map(flat).collect(),
        other => vec![other.as_str().unwrap().to_string()],
    }
}

/// The seed of a 2-of-2 is at `seed_at`, the other key is watch-only: the
/// correct cards verify through the form.
fn verifies(seed_at: u8) {
    let other = 1 - seed_at;
    let bin = mnemonic_bin();
    let out = Command::new(&bin)
        .args(["bundle", "--network", "signet", "--scheme", "wsh-sortedmulti"])
        .args(["--multisig-path-family", "bip48", "--threshold", "2"])
        .args(["--slot", &format!("@{other}.xpub={A}")])
        .args(["--slot", &format!("@{other}.fingerprint=73c5da0a")])
        .args(["--slot", &format!("@{seed_at}.phrase={LEGAL}")])
        .args(["--allow-argv-secret", "--json"])
        .output()
        .unwrap();
    let cards: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
    let ms1 = flat(&cards["ms1"]);
    assert!(ms1.len() == 2 && ms1[other as usize].is_empty(), "the tool's own empty card");
    let mut st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--scheme", pick("wsh-sortedmulti")),
        ("--multisig-path-family", pick("bip48")),
        ("--threshold", FlagValue::Number(2)),
    ])
    .with_slots(slots(&[
        (other, SlotSubkey::Xpub, A),
        (other, SlotSubkey::Fingerprint, "73c5da0a"),
        (seed_at, SlotSubkey::Phrase, LEGAL),
    ]));
    for name in ["mk1", "md1"] {
        for c in flat(&cards[name]) {
            st.values.push((format!("--{name}"), text(&c)));
        }
    }
    st.secret_widgets
        .insert("--ms1".into(), ms1.iter().map(|c| SecretLineEdit::from_text(c)).collect());
    let sch = &schema::mnemonic::SCHEMA;
    assert_eq!(blocked(sch, sub_of("verify-bundle"), &st), "", "Copy is on");
    let plan = channels::plan_for_run(sch, sub_of("verify-bundle"), &st).unwrap();
    let r = mnemonic_gui::runner::run_plan(&plan).unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr));
    assert!(r.exit_code == Some(0) && said.contains("result: ok"), "{:?}\n{said}", r.exit_code);
}

#[test]
fn hunt_f4_a_watch_only_first_cosigner_verifies() {
    verifies(1);
}

#[test]
fn hunt_f4_a_watch_only_last_cosigner_verifies() {
    verifies(0);
}

/// The form says what an empty row means, and which key a row stands for.
#[test]
fn hunt_f4_the_rows_name_their_key() {
    let mut st = FormState::from_pairs(vec![("--network", pick("signet"))]);
    st.secret_widgets
        .insert("--ms1".into(), vec![SecretLineEdit::new(), SecretLineEdit::from_text("ms1a")]);
    let h = window("verify-bundle", with_form("mnemonic:verify-bundle", st), [1600.0, 3000.0]);
    assert!(h.query_by_label("card of @0").is_some() && h.query_by_label("card of @1").is_some());
    assert!(h.query_by_label_contains("Leave the row of a watch-only key empty").is_some());
}

fn card_rows(cards: &[&str]) -> FormState {
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "--ms1".into(),
        cards.iter().map(|s| SecretLineEdit::from_text(s)).collect(),
    );
    st
}

#[test]
fn wallet_card_prefix_checked_after_resolution_without_echo() {
    for sub in ["verify-bundle", "import-wallet"] {
        let plan = |cards: &[&str], env: &str| {
            channels::plan(
                &schema::mnemonic::SCHEMA,
                sub_of(sub),
                &card_rows(cards),
                &|_| Some(env.to_string()),
                "linux",
            )
        };
        for wrong in ["md1wrongcard", "@env:CARD"] {
            let Err(e) = plan(&["ms1a", "", wrong], "md1wrongcard") else {
                panic!("{sub} accepted the wrong card");
            };
            assert_eq!(e.code, "ms1-prefix");
            assert!(!e.why.contains("wrongcard"));
        }
        assert!(plan(&["", "MS1A", "@env:CARD"], "ms1b").is_ok());
        // Groups of one or two, as `--group-size` prints them.
        assert!(plan(&["ms 10 en", "M S 1 0", "ms-10-en", " ms1a"], "ms1b").is_ok());
    }
}

/// A card with a damaged prefix is what these two forms are for.
#[test]
fn inspect_and_repair_take_a_damaged_prefix() {
    for sub in ["inspect", "repair"] {
        let damaged = card_rows(&["nz10entrs"]);
        let plan = channels::plan(&schema::mnemonic::SCHEMA, sub_of(sub), &damaged, &|_| None, "linux");
        assert!(plan.is_ok(), "{sub} refused a damaged card");
    }
}

#[test]
fn blank_card_notice_only_when_all_rows_are_omitted() {
    for sub in ["verify-bundle", "import-wallet"] {
        let warns = |cards: &[&str]| {
            mnemonic_gui::form::conditional::form_notices("mnemonic", sub, &card_rows(cards))
                .iter()
                .any(|s| s.contains("No --ms1 seed cards"))
        };
        assert!(warns(&["", ""]));
        assert!(!warns(&[]));
        assert!(!warns(&["ms1a", ""]));
    }
}

#[test]
fn omitted_card_notice_is_visible_on_the_wallet_forms() {
    for sub in ["verify-bundle", "import-wallet"] {
        let loaded = with_form(&format!("mnemonic:{sub}"), card_rows(&["", ""]));
        let h = window(sub, loaded, [1400., 1200.]);
        h.get_by_label_contains("No --ms1 seed cards will be sent.");
    }
}
