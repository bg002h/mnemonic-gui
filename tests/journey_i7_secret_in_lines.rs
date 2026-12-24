//! A secret that comes in several lines or rows is still one secret (review of
//! #106): never in the preview, the command, the copied command or the draft.
use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::card_intake_widget::row_id;
use mnemonic_gui::form::channels::{self, copy};
use mnemonic_gui::form::invocation::assemble_argv_with_secret_mask;
use mnemonic_gui::form::secret_file::LoadKey;
use mnemonic_gui::form::widget::text_box_id;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::{load, redact_for_persistence, PersistedState, SCHEMA_VERSION};
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema};

const PHRASE: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
const HEX: &str = "7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f";
const WIF: &str = "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MR1: [&str; 2] = ["mr1qqqqqqqqqqqqqqqqqqqqqqqqqqqqq", "mr1pppppppppppppppppppppppppppppp"];
const XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

type Window = Harness<'static, MnemonicGuiApp>;

fn window(tab: CliTab, sub: &str, st: FormState) -> Window {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let state = AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: tab,
    };
    let mut app = MnemonicGuiApp::new_headless(state, None, None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    app.form_state.insert(format!("{}:{sub}", tab.bin_name()), st);
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

fn paste(h: &mut Window, id: egui::Id, text: &str) {
    h.ctx.memory_mut(|m| m.request_focus(id));
    h.run();
    h.input_mut().events.push(egui::Event::Paste(text.to_string()));
    h.run();
}

fn words(per_line: usize) -> String {
    let w: Vec<&str> = PHRASE.split(' ').collect();
    w.chunks(per_line).map(|c| c.join(" ")).collect::<Vec<_>>().join("\n")
}

fn numbered(sep: &str) -> String {
    PHRASE.split(' ').enumerate().map(|(i, w)| format!("{}{sep}{w}", i + 1)).collect::<Vec<_>>().join("\n")
}

fn in_two(s: &str) -> String {
    let (a, b) = s.split_at(s.len() / 2);
    format!("{a}\n{b}")
}

fn in_groups(s: &str) -> String {
    s.as_bytes().chunks(10).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("\n")
}

fn secrets_in_lines() -> Vec<String> {
    vec![
        words(1), words(2), words(3), numbered(". "), numbered(": "), numbered(" "),
        in_two(HEX), in_two(WIF), in_groups(WIF), in_groups(MS1),
    ]
}

/// Nothing is run, copied, shown in the command or saved.
fn assert_private(sch: &'static Schema, sub: &str, st: &FormState, what: &str) {
    let sub = sch.subcommands.iter().find(|s| s.name == sub).unwrap();
    let env = |_: &str| None;
    assert!(channels::plan(sch, sub, st, &env, "linux").is_err(), "runs: {what}");
    let (posix, windows) = copy::copy_commands(sch, sub, st, &env);
    for c in [posix, windows] {
        assert!(matches!(c, copy::CopyState::Disabled(_)), "copies: {what}");
    }
    let (argv, mask) = assemble_argv_with_secret_mask(sch, sub, st);
    let shown = argv.iter().zip(&mask).filter(|(_, m)| !**m).map(|(a, _)| a.as_str()).collect::<Vec<_>>().join(" ");
    for part in ["winner", "7f7f", &WIF[..8], &MS1[..8]] {
        assert!(!shown.contains(part), "shown in the command: {what}");
    }
    let saved = redact_for_persistence(st);
    assert!(saved.values.is_empty() && saved.positionals.is_empty(), "saved: {what}");
}

#[test]
fn a_secret_pasted_in_lines_stays_a_secret() {
    for (tab, sch, sub, name) in [
        (CliTab::Mr, &schema::mr::SCHEMA, "lost-or-stolen", "mr1 strings and ITEMs"),
        (CliTab::Mr, &schema::mr::SCHEMA, "units", "template|mr1"),
    ] {
        for text in secrets_in_lines() {
            let mut h = window(tab, sub, FormState::default());
            paste(&mut h, text_box_id(tab.bin_name(), sub, name, Some(0)), &text);
            let positionals = h.state().form_state[&format!("mr:{sub}")].positionals.clone();
            let st = FormState { positionals, ..Default::default() };
            assert!(st.positionals.iter().any(|p| !p.is_empty()));
            assert_private(sch, sub, &st, &format!("{sub}: {text}"));
        }
    }
}

#[test]
fn a_secret_typed_row_by_row_stays_a_secret() {
    for (sch, sub, flag) in [
        (&schema::md::SCHEMA, "compose", "--spend-path"),
        (&schema::mnemonic::SCHEMA, "slip39-split", "--group"),
        (&schema::mt::SCHEMA, "encode", "--input-value"),
        (&schema::md::SCHEMA, "address", "--seat"),
    ] {
        for text in secrets_in_lines() {
            let st = FormState::from_pairs(text.lines().map(|l| (flag, FlagValue::Text(l.into()))).collect::<Vec<_>>());
            assert_private(sch, sub, &st, &format!("{sub} {flag}: {text}"));
        }
    }
    let st = FormState { positionals: PHRASE.split(' ').map(String::from).collect(), ..Default::default() };
    assert_private(&schema::mnemonic::SCHEMA, "word-card", &st, "word-card rows");
}

#[test]
fn a_draft_with_a_seed_in_rows_is_cleaned() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let form = FormState::from_pairs(
        PHRASE.split(' ').map(|w| ("--spend-path", FlagValue::Text(w.into()))).collect::<Vec<_>>(),
    );
    let old = PersistedState {
        schema_version: SCHEMA_VERSION,
        form_state_per_subcommand: [("md:compose".to_string(), form)].into(),
        ..Default::default()
    };
    std::fs::write(&path, serde_json::to_string(&old).unwrap()).unwrap();
    let loaded = load(&path).unwrap();
    // The rows stay, empty (promise hunt 2026-12-24 F2).
    let rows = &loaded.form_state_per_subcommand["md:compose"].values;
    assert_eq!(rows.len(), PHRASE.split(' ').count());
    assert!(rows.iter().all(|(_, v)| *v == FlagValue::Text(String::new())));
    assert!(loaded.load_notice.is_some());
    assert!(!std::fs::read_to_string(&path).unwrap().contains("sausage"));
}

/// Many public rows stay public.
#[test]
fn public_rows_are_not_taken_for_a_secret() {
    use mnemonic_gui::secrets::rows_refusal;
    let many = |v: &str, n: usize| vec![v.to_string(); n];
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    for (form, field, rows) in [
        ("mr export", "--keys", many(XPUB, 15)),
        ("mr export", "--keys", many(&format!("[5436d724/48'/1'/0'/2']{XPUB}"), 15)),
        ("mnemonic restore", "--cosigner", many(&format!("@1={XPUB}"), 15)),
        ("mr units", "<template|mr1>", [s(&MR1), s(&MR1), s(&MR1)].concat()),
        ("mr lost-or-stolen", "<mr1 strings and ITEMs>", [s(&MR1), s(&["root", "hot", "card", "journal", "@1", "ms1@2", "signer@3", "mk1@4", "ms1@B"])].concat()),
        ("mk encode", "--policy-id-stub", s(&["7f7f7f7f", "abcdef01", "deadbeef", "5436d724", "01020304"])),
        ("md encode", "--fingerprint", s(&["@0=7f7f7f7f", "@1=abcdef01", "@2=deadbeef", "@3=5436d724", "@4=01020304"])),
        ("mnemonic slip39-split", "--group", many("2,3", 16)),
        ("mt encode", "--input-value", many("2100000000000000", 8)),
        ("md compose", "--spend-path", many(&format!("2of3,sha256={}", HEX.repeat(2)), 4)),
        ("mnemonic build-descriptor", "--hash", many(&HEX.repeat(2), 4)),
    ] {
        assert_eq!(rows_refusal(form, field, rows.iter().map(String::as_str)), None, "{form} {field}");
    }
    let printed = "# mk1 (key card)\nmk1qpft0fpqqsq54h5uq6ux3r03zvzrtp70n877gye8lq205rc35qkd495j5c98p93w6vvwdjm78tt0dfnq0c57kstcjqp56yr736z9vwly7f04\nmk1qpft0fppsshdlmqzugt7p9w28s8q6sdhclmxn4vkm0wk2g278nqdf56cqm25h22vy7y7kpudgmpgy\nchunk-set-id: 2bd2d\n\n# md1\nmd1f2yz9pqpqpm6j8pqqxqqksts6yd7y25zp8lq205rc35qkd495j5xlq5qnsvhm029\nmd1f2yz9pqfs2wztza5ccum9huwkk76nxql3fadqh3yqrfkzzahlvqawdy7rpq0wejw\nmd1f2yz9pqshzzlsftj3upcx5rd787e5at9kmm4jjzh3ucr2dxkqxq4rerh7mvddscp";
    assert!(!mnemonic_gui::secrets::text_has_secret_shape(printed), "printed cards");
    assert!(!mnemonic_gui::secrets::text_has_secret_shape(&[XPUB; 15].join("\n")), "15 keys");
    let mut h = window(CliTab::Mr, "units", FormState::default());
    paste(&mut h, text_box_id("mr", "units", "template|mr1", Some(0)), &MR1.join("\n"));
    assert_eq!(h.state().form_state["mr:units"].positionals, MR1);
}

/// The notice after a pasted secret, also when the paste goes into new rows.
#[test]
fn the_notice_comes_for_rows_the_paste_made() {
    let notice = "You pasted a secret.";
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "positional:shares".into(),
        vec![mnemonic_gui::form::secret_widget::SecretLineEdit::from_text("ms12typed")],
    );
    let mut h = window(CliTab::Ms, "combine", st);
    paste(&mut h, LoadKey::new("ms", "combine", "positional:shares", 0).field_id(), &format!("{MS1}\n{MS1}\n"));
    assert!(h.query_by_label_contains(notice).is_some(), "a filled share row");

    let mut st = FormState::default();
    st.secret_widgets.insert(
        mnemonic_gui::form::card_intake::INTAKE_KEY.into(),
        vec![mnemonic_gui::form::secret_widget::SecretLineEdit::from_text("mk1typed")],
    );
    let mut h = window(CliTab::Mnemonic, "verify-bundle", st);
    paste(&mut h, row_id("mnemonic", "verify-bundle", 0), &format!("{MS1}\n"));
    assert!(h.query_by_label_contains(notice).is_some(), "a filled Cards row");
}

/// The line that names what was left out never repeats a seed.
#[test]
fn a_numbered_seed_is_not_repeated_under_the_cards_box() {
    let mut h = window(CliTab::Mnemonic, "verify-bundle", FormState::default());
    paste(&mut h, row_id("mnemonic", "verify-bundle", 0), &numbered(": "));
    assert!(h.query_by_label_contains("sausage").is_none());
}
