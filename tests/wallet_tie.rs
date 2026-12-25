//! Key cards that name their wallet, or none (SPEC_mk1_optional_wallet_tie v0.4,
//! step 7): the fields of the forms, and what the window says of a result.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::conditional::run_block_text;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::{self, PersistedState};
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema, SubcommandSchema};

const TPUB: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";

fn sub(schema: &'static Schema, name: &str) -> &'static SubcommandSchema {
    schema.subcommands.iter().find(|s| s.name == name).unwrap()
}

fn text(v: &str) -> FlagValue {
    FlagValue::Text(v.into())
}

const TICK: FlagValue = FlagValue::Boolean(true);

/// An `mk encode` form that lacks only the wallet, and these fields.
fn encode(more: Vec<(&str, FlagValue)>) -> FormState {
    let mut v = vec![
        ("--xpub", text(TPUB)),
        ("--origin-path", text("m/84'/1'/0'")),
        ("--origin-fingerprint", text("73c5da0a")),
    ];
    v.extend(more);
    FormState::from_pairs(v)
}

fn stop(cli: &str, form: &str, st: &FormState) -> Option<String> {
    run_block_text(cli, form, st)
}

const NEEDS_A_CHOICE: &str = "say which wallet the card names: --from-md1 or --from-md1-set with the policy card that holds every key, or --tie as mr create printed it for this plate; or --untied for a shorter card that names none";
const UNTIED_AND_TIE: &str = "--untied makes a card that names no wallet; leave out --tie, --from-md1 and --from-md1-set";
const VERIFY_BOTH: &str = "--untied asks that the card names no wallet, and --tie that it names one; give one of them";

fn ties() -> [(&'static str, FlagValue); 3] {
    [
        ("--tie", text("7cb27ebf")),
        ("--from-md1", text("md1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq")),
        ("--from-md1-set", FlagValue::Path("/x/policy.txt".into())),
    ]
}

#[test]
fn gui_encode_needs_a_choice() {
    assert_eq!(stop("mk", "encode", &encode(vec![])).as_deref(), Some(NEEDS_A_CHOICE));
    for tie in ties() {
        assert_eq!(stop("mk", "encode", &encode(vec![tie.clone()])), None, "{}", tie.0);
    }
    let untied = encode(vec![("--untied", TICK)]);
    assert_eq!(stop("mk", "encode", &untied), None);
    let argv = assemble_argv(&schema::mk::SCHEMA, sub(&schema::mk::SCHEMA, "encode"), &untied);
    assert!(argv.iter().any(|t| t == "--untied"), "{argv:?}");
}

#[test]
fn gui_encode_untied_excludes_ties() {
    for tie in ties() {
        let both = encode(vec![tie.clone(), ("--untied", TICK)]);
        assert_eq!(stop("mk", "encode", &both).as_deref(), Some(UNTIED_AND_TIE), "{}", tie.0);
        let h = form(CliTab::Mk, "encode", both);
        assert!(h.query_by_label_contains(UNTIED_AND_TIE).is_some(), "{}: not on the form", tie.0);
    }
}

#[test]
fn gui_encode_tie_zero() {
    let zero = encode(vec![("--tie", text("7cb27ebf")), ("--tie", text("00000000"))]);
    assert_eq!(
        stop("mk", "encode", &zero).as_deref(),
        Some("--tie 00000000 names no wallet; use --untied")
    );
    // `mk verify` compares it as given.
    let st = FormState::from_pairs(vec![("--tie", text("00000000"))]);
    assert_eq!(stop("mk", "verify", &st), None);
}

/// `mk` takes 8 hex characters and nothing else.
#[test]
fn gui_tie_has_8_hex_characters() {
    for form in ["encode", "verify"] {
        for bad in ["7cb27eb", "7cb27ebf0", "7cb27ebg", " 7cb27ebf", "0x7cb27ebf"] {
            let st = encode(vec![("--tie", text(bad))]);
            assert_eq!(
                stop("mk", form, &st).as_deref(),
                Some("--tie takes 8 hex characters."),
                "{form} {bad:?}"
            );
        }
        assert_eq!(stop("mk", form, &encode(vec![("--tie", text("7CB27ebf"))])), None);
    }
}

#[test]
fn gui_verify_untied_excludes_tie() {
    let st = |v: Vec<(&str, FlagValue)>| FormState::from_pairs(v);
    let [tie, md1, set] = ties();
    let both = st(vec![tie.clone(), ("--untied", TICK)]);
    assert_eq!(stop("mk", "verify", &both).as_deref(), Some(VERIFY_BOTH));
    // Beside a policy card key and path are compared.
    for with in [md1, set] {
        assert_eq!(stop("mk", "verify", &st(vec![with, ("--untied", TICK)])), None);
    }
    assert_eq!(stop("mk", "verify", &st(vec![tie])), None);
}

/// A stub saved by an older version is no tie: it named a wallet's shape.
#[test]
fn gui_old_stub_in_a_draft_is_not_sent() {
    for form in ["encode", "verify"] {
        let s = sub(&schema::mk::SCHEMA, form);
        assert!(!s.flags.iter().any(|f| f.name == "--policy-id-stub"), "{form}");
        let st = encode(vec![("--policy-id-stub", text("5436d724"))]);
        let argv = assemble_argv(&schema::mk::SCHEMA, s, &st);
        assert!(!argv.iter().any(|t| t.contains("5436d724")), "{argv:?}");
        if form == "encode" {
            assert_eq!(stop("mk", form, &st).as_deref(), Some(NEEDS_A_CHOICE));
        }
    }
}

/// The cards of the spec's 3.5, both forms: the form knows them as key cards, so
/// they may stand in the command. A card of today (version 0) is none.
#[test]
fn gui_key_cards_of_version_1_are_public() {
    use mnemonic_gui::secrets::public_composite_value;
    for card in [
        "mk1ppwh20pqpcqhevn7haeutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4v3raepqeznq5p8ty mk1ppwh20pp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4f6af738rhal2ncejetd2",
        "mk1ppuvmvpqp3eutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4dr4p7ds9zahurplhexyuxhvp mk1ppuvmvppj9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4t3ndjh7fw7g5uljvvc08",
    ] {
        assert!(public_composite_value("mk1", card), "{card}");
    }
    let old = "mk1qpe9m4pqqsqsqqqqqpeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qjt8k8r9fgxmzmht mk1qpe9m4pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6n0yhwh6mr79jfqallmwff";
    assert!(!public_composite_value("mk1", old));
}

/// Until step 8 `mr` takes the old name (O2).
#[test]
fn gui_mr_keeps_accept_stub_mismatch() {
    let with = |name: &str| {
        let has = |s: &&SubcommandSchema| s.flags.iter().any(|f| f.name == name);
        schema::mr::SCHEMA.subcommands.iter().filter(has).count()
    };
    assert_eq!((with("--accept-stub-mismatch"), with("--accept-tie-mismatch")), (2, 0));
}

const NO_WALLET: &str = "The card names no wallet. Nothing on it will show if it is mixed up with a card of another wallet of the same kind.";
const NO_WALLETS: &str = "The key cards name no wallet. Nothing on them will show if one is mixed up with a card of another wallet of the same kind.";
const ACCEPTS: &str = "Goes on when no key card names the wallet that these keys make. A card of another wallet may be among them. Compare the first two addresses with ones you know before you trust it.";

/// Every box, its form, and the line that says what a tick costs.
const BOXES: [(CliTab, &Schema, &str, &str, &str); 5] = [
    (CliTab::Mk, &schema::mk::SCHEMA, "encode", "--untied", NO_WALLET),
    (CliTab::Mnemonic, &schema::mnemonic::SCHEMA, "bundle", "--untied", NO_WALLETS),
    (CliTab::Mnemonic, &schema::mnemonic::SCHEMA, "restore", "--accept-tie-mismatch", ACCEPTS),
    (CliTab::Md, &schema::md::SCHEMA, "address", "--accept-tie-mismatch", ACCEPTS),
    (CliTab::Md, &schema::md::SCHEMA, "descriptor", "--accept-tie-mismatch", ACCEPTS),
];

#[test]
fn gui_tie_boxes_say_what_they_cost() {
    for (tab, _, name, flag, line) in BOXES {
        let h = form(tab, name, FormState::default());
        assert_eq!(h.query_all_by_label(line).count(), 1, "{name} {flag}");
    }
}

/// Never ticked by itself, never in a draft, never on another form.
#[test]
fn gui_tie_boxes_are_never_kept() {
    let ticked = |st: Option<&FormState>, flag: &str| {
        st.is_some_and(|f| f.values.iter().any(|(k, v)| k == flag && *v == TICK))
    };
    let verify = (CliTab::Mk, &schema::mk::SCHEMA, "verify", "--untied", "");
    for (tab, sch, name, flag, _) in BOXES.into_iter().chain([verify]) {
        let key = format!("{}:{name}", sch.cli_name);
        let flag_of = sub(sch, name).flags.iter().find(|f| f.name == flag).expect("the box");
        assert_eq!(flag_of.default_value, None, "{key}");
        let h = form(tab, name, FormState::default());
        assert!(!ticked(h.state().form_state.get(&key), flag), "{key}: a fresh form is ticked");

        let h = form(tab, name, FormState::from_pairs(vec![(flag, TICK)]));
        for (k, st) in &h.state().form_state {
            assert!(k == &key || !ticked(Some(st), flag), "{key} {flag}: also ticked on {k}");
        }

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
        st.form_state_per_subcommand.insert(key.clone(), FormState::from_pairs(vec![(flag, TICK)]));
        persistence::save(&st, &path).unwrap();
        assert!(!std::fs::read_to_string(&path).unwrap().contains(flag), "{key} {flag}: saved");
        // A file written some other way loads unticked too.
        std::fs::write(&path, serde_json::to_string(&st).unwrap()).unwrap();
        let back = persistence::load(&path).expect("load");
        assert!(!ticked(back.form_state_per_subcommand.get(&key), flag), "{key} {flag}: came back");
    }
}

/// Without a key card there is no tie to accept.
#[test]
fn gui_accept_box_is_off_without_key_cards() {
    for name in ["address", "descriptor"] {
        let s = sub(&schema::md::SCHEMA, name);
        let sent = |st: FormState| {
            assemble_argv(&schema::md::SCHEMA, s, &st).iter().any(|t| t == "--accept-tie-mismatch")
        };
        assert!(!sent(FormState::from_pairs(vec![("--accept-tie-mismatch", TICK)])), "{name}");
        for card in [("--from-mk1", text("mk1x")), ("--from-mk1-file", FlagValue::Path("/x".into()))] {
            assert!(sent(FormState::from_pairs(vec![card, ("--accept-tie-mismatch", TICK)])), "{name}");
        }
    }
}

// ─── results ────────────────────────────────────────────────────────────────

fn harness(tab: CliTab, name: &str, loaded: PersistedState, st: FormState, run: Option<RunResult>) -> Harness<'static, MnemonicGuiApp> {
    let f = || Detected::Found(PathBuf::from("/nonexistent-tie/tool"));
    let state = AppState {
        mnemonic_detect: f(),
        md_detect: f(),
        ms_detect: f(),
        mk_detect: f(),
        mr_detect: f(),
        mt_detect: f(),
        me_detect: f(),
        active_tab: tab,
    };
    let mut app = MnemonicGuiApp::new_headless(state, Some(loaded), None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, name.to_string());
    app.form_state.insert(format!("{}:{name}", tab.bin_name()), st);
    if let Some(r) = run {
        app.set_last_run(r);
    }
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(2400.0, 5000.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

fn form(tab: CliTab, name: &str, st: FormState) -> Harness<'static, MnemonicGuiApp> {
    harness(tab, name, PersistedState::default(), st, None)
}

/// The window after a run, with "show stdout" and "show stderr" off.
fn after(tab: CliTab, name: &str, code: i32, out: &str, err: &str) -> Harness<'static, MnemonicGuiApp> {
    let quiet = PersistedState { show_stdout: false, show_stderr: false, ..Default::default() };
    let argv: Vec<String> = vec![tab.bin_name().into(), name.into()];
    let run = RunResult {
        mask: vec![false; argv.len()],
        argv,
        exit_code: Some(code),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: out.as_bytes().to_vec(),
        stderr: err.as_bytes().to_vec(),
    };
    harness(tab, name, quiet, FormState::default(), Some(run))
}

const DONE: &str = "exit: 0 — done";
const WARNED: &str = "exit: 0 — done, but with a warning on the key cards: read it below";
const NOT_COMPARED: &str = "exit: 0 — done, but the wallet tie of a key card was not compared: read why below";

fn json(row: &str) -> String {
    format!(r#"{{"result":"ok","mode":"multisig","checks":[{{"name":"md1_xpub_match","passed":true,"detail":"x"}},{{"name":"mk1_wallet_tie[1]",{row}}}]}}"#)
}

/// A check that did not run is never shown as passed, in whichever form the
/// program writes the row: the pinned one's, and that of step 4's review.
#[test]
fn gui_skipped_tie_row_is_no_pass() {
    let why = "the card names no wallet";
    let tail = "result: ok (wallet tie not compared for 1 key card: it names no wallet)";
    for (out, err) in [
        (format!("md1_xpub_match: ok\nmk1_wallet_tie[1]: skipped {why}\n{tail}\n"), String::new()),
        (format!("md1_xpub_match: ok\nmk1_wallet_tie[1]: not checked: {why}\n{tail}\n"), String::new()),
        // The row alone, and the last line alone.
        (format!("mk1_wallet_tie: skipped {why}\nresult: ok\n"), String::new()),
        (format!("{tail}\n"), String::new()),
        ("OK (single-sig template recomposed)\n".into(), format!("✓ mk1_xpub_match: x\n- mk1_wallet_tie: skipped {why}\n")),
        ("OK (single-sig template recomposed)\n".into(), format!("- mk1_wallet_tie: not checked: {why}\n")),
        (json(&format!(r#""passed":true,"detail":"","decode_error":"skipped: {why}""#)), String::new()),
        (json(&format!(r#""passed":true,"status":"skipped","detail":"","decode_error":"skipped: {why}""#)), String::new()),
        (json(&format!(r#""passed":null,"status":"not checked","detail":"","decode_error":"skipped: {why}""#)), String::new()),
        (json(r#""passed":null,"detail":"""#), String::new()),
        (json(r#""detail":"""#), String::new()),
    ] {
        let h = after(CliTab::Mnemonic, "verify-bundle", 0, &out, &err);
        assert!(h.query_by_label(NOT_COMPARED).is_some(), "no word on it: {out}{err}");
        assert!(h.query_by_label(DONE).is_none(), "shown as passed: {out}{err}");
        // The row itself is on the screen, though both streams are switched off.
        let shown = h.query_by_label_contains("mk1_wallet_tie").is_some()
            || h.query_by_label_contains("wallet tie not compared for").is_some();
        assert!(shown, "the row is not on the screen: {out}{err}");
    }
}

#[test]
fn gui_tie_row_that_ran() {
    let named = "the card names this wallet (7cb27ebf)";
    for out in [
        format!("mk1_wallet_tie[0]: ok {named}\nresult: ok\n"),
        json(&format!(r#""passed":true,"detail":"{named}""#)),
        json(&format!(r#""passed":true,"status":"ok","detail":"{named}","decode_error":null"#)),
    ] {
        let h = after(CliTab::Mnemonic, "verify-bundle", 0, &out, "");
        assert!(h.query_by_label(DONE).is_some(), "{out}");
    }
    let other = "the card names 4bb3aabd; another card names this wallet (7cb27ebf). That is right only if its key is also used in 7cb27ebf";
    for out in [
        format!("mk1_wallet_tie[2]: ok {other}\nresult: ok\n"),
        json(&format!(r#""passed":true,"detail":"{other}""#)),
    ] {
        let h = after(CliTab::Mnemonic, "verify-bundle", 0, &out, "");
        assert!(h.query_by_label(WARNED).is_some(), "{out}");
        assert!(h.query_by_label_contains(other).is_some(), "not on the screen: {out}");
    }
    let bad = "the card names 4bb3aabd; this wallet is 7cb27ebf";
    let h = after(CliTab::Mnemonic, "verify-bundle", 1, &format!("mk1_wallet_tie[2]: fail {bad}\nresult: mismatch\n"), "");
    assert!(h.query_by_label_contains(bad).is_some(), "a failed row is not on the screen");
}

/// The warnings of 5.2 and 5.5 that a program gives with exit 0.
#[test]
fn gui_tie_warnings_are_on_the_screen() {
    let v1 = "note: the keys make wallet 7cb27ebf, and 2 of 3 key cards name it: 75d4f, 8a9e0";
    for line in [
        "warning: key card 1c2f4 names another wallet (4bb3aabd), not the one that these keys make. That is right only if its key is also used in wallet 7cb27ebf. Compare the first address with one you know before you trust it.",
        "warning: the keys make wallet 4ecb83de, and no key card names it: 75d4f names 7cb27ebf; af232 names no wallet. Accepted by --accept-tie-mismatch. Compare the first address with one you know before you trust it.",
        "warning: no key card names its wallet, so nothing shows that these keys belong together. Compare the first two addresses with ones you know before you trust it.",
        "warning: the key card names no wallet, so nothing shows that it belongs to this policy. Compare the first two addresses with ones you know before you trust it.",
        "me: warning: 4 key cards for 3 places. By the wallet they name: 4bb3aabd: 1c2f4; 7cb27ebf: 75d4f, 8a9e0, bddd0. Give the cards of one wallet.",
    ] {
        for (tab, name) in [(CliTab::Md, "address"), (CliTab::Mnemonic, "restore"), (CliTab::Me, "bundle")] {
            let h = after(tab, name, 0, "tb1qxyz\n", &format!("{v1}\n{line}\n"));
            assert!(h.query_by_label(WARNED).is_some(), "{name}: {line}");
            assert!(h.query_by_label(DONE).is_none(), "{name}: {line}");
            assert!(h.query_by_label_contains(line).is_some(), "{name}, not on the screen: {line}");
        }
    }
}

/// `multi` and `sortedmulti` of the same keys can share address 0: after a warning on
/// the key cards the holder sees both addresses, whatever is switched off, and
/// neither is cut off.
#[test]
fn gui_two_addresses_after_a_tie_warning() {
    let first = "tb1qr3az57pxl8z7q6d9q7v0fmeaphuwe3z0ghvkjr457ch4vqwmtkasmn0gme";
    let second = "note: address 1 (chain 0, index 1) is tb1qfd7fatk95p6w2qnv5yxsz8r3ks0yl4x2ku9r7m6jd3tqgxw8k0ysh5z7ne — compare against your wallet software before trusting.";
    for warning in [
        "warning: the keys make wallet 4ecb83de, and no key card names it: 75d4f names 7cb27ebf; af232 names no wallet. Accepted by --accept-tie-mismatch. Compare the first two addresses with ones you know before you trust it.",
        "warning: the keys make wallet c1571a22, and no key card names it: 8a9e0 names 7cb27ebf. Accepted, because this wallet has the address given with --search-address. Another wallet of these keys can share that address: compare a second one with one you know before you trust it.",
        "warning: no key card names its wallet, so nothing shows that these keys belong together. Compare the first two addresses with ones you know before you trust it.",
    ] {
        for (tab, name, out) in [
            (CliTab::Mnemonic, "restore", format!("first recv: {first}\n")),
            (CliTab::Md, "address", format!("{first}\n")),
        ] {
            let mut h = after(tab, name, 0, &out, &format!("{warning}\n{second}\n"));
            h.set_size(egui::Vec2::new(800.0, 3000.0));
            h.run();
            for text in [warning, first, second] {
                let at = h.query_by_label_contains(text);
                let at = at.unwrap_or_else(|| panic!("{name}, not on the screen: {text}"));
                let at = at.raw_bounds().expect("a place");
                assert!(at.x1 <= 800.0, "{name}, cut off at the side: {text}");
            }
        }
    }
    // Not beside a set whose cards name the wallet: that is the program's plain note.
    let v1 = "note: the keys make wallet 7cb27ebf, and 3 of 3 key cards name it: 75d4f, 8a9e0, bddd0";
    let h = after(CliTab::Md, "address", 0, "x\n", &format!("{v1}\n{second}\n"));
    assert!(h.query_by_label_contains(second).is_none());
}

/// Notes: in full on the screen, and no warning.
#[test]
fn gui_tie_notes_are_on_the_screen() {
    for (tab, name, line) in [
        (CliTab::Md, "address", "note: the keys make wallet 7cb27ebf, and 3 of 3 key cards name it: 75d4f, 8a9e0, bddd0"),
        (CliTab::Md, "address", "note: key card e336c names no wallet; its key is one of this wallet's"),
        (CliTab::Mk, "encode", "note: the card names no wallet. Nothing on it will show if it is mixed up with a card of another wallet of the same kind."),
        (CliTab::Mk, "encode", "note: the card names wallet 7cb27ebf"),
        (CliTab::Mnemonic, "bundle", "note: the 3 key cards name no wallet. Nothing on them will show if one is mixed up with a card of another wallet of the same kind."),
        (CliTab::Mk, "verify", "note: the card also names 4bb3aabd"),
    ] {
        let h = after(tab, name, 0, "x\n", &format!("{line}\n"));
        assert!(h.query_by_label(DONE).is_some(), "{line}");
        assert!(h.query_by_label_contains(line).is_some(), "not on the screen: {line}");
    }
    // Only key and path were compared; two cards of different wallets.
    for (tab, name, line) in [
        (CliTab::Mk, "verify", "note: the card names no wallet; only its key and path were compared"),
        (CliTab::Me, "bundle", "note: key cards bddd0 and 1c2f4 name different wallets"),
    ] {
        let h = after(tab, name, 0, "x\n", &format!("{line}\n"));
        assert!(h.query_by_label(DONE).is_none(), "{line}");
        assert!(h.query_by_label_contains(line).is_some(), "not on the screen: {line}");
    }
    let only = "OK: mk1 string(s) decode cleanly. The card names no wallet; only the values you gave were compared with it";
    let h = after(CliTab::Mk, "verify", 0, &format!("{only}\n"), "");
    assert!(h.query_by_label(NOT_COMPARED).is_some());
    assert!(h.query_by_label_contains(only).is_some());
}

/// The refusals of 5.2 to 5.5, whole, with "show stderr" off.
#[test]
fn gui_tie_refusals_are_on_the_screen() {
    for (tab, name, code, line) in [
        (CliTab::Md, "address", 2, "md: seating refused: the keys make wallet 4ecb83de, and no key card names it: 1c2f4 names 4bb3aabd; 75d4f names 7cb27ebf. A card of another wallet may be among them. If you know that these keys belong together, add --accept-tie-mismatch, and compare the first address before you trust it."),
        (CliTab::Md, "descriptor", 2, "md: seating refused: in none of the 6 orders in which they fit do the keys make a wallet that a key card names: 75d4f names 7cb27ebf. A card of another wallet may be among them, or a card is in the wrong place."),
        (CliTab::Md, "address", 2, "md: seating refused: 4 key cards for 3 places. By the wallet they name: none: e336c, 3538b, af232, bac70. None names its wallet, so md cannot tell which belong together."),
        (CliTab::Mnemonic, "restore", 1, "error: the keys make wallet 4ecb83de, and no key card names it: 1c2f4 names 4bb3aabd. A card of another wallet may be among them."),
        (CliTab::Mnemonic, "restore", 1, "error: the keys make wallet 8a11c0de, and no key card names it: 8a9e0 names 7cb27ebf; bddd0 names 7cb27ebf. A card of another wallet may be among them, or the seed, its passphrase or --account is another wallet's. If you know that these keys belong together, add --accept-tie-mismatch, and compare the first two addresses before you trust it."),
        (CliTab::Mnemonic, "restore", 1, "error: the keys make wallet 8a11c0de, and no key card names it: 8a9e0 names 7cb27ebf; bddd0 names 7cb27ebf. A card of another wallet may be among them, or the seed, its passphrase or --account is another wallet's, or --cosigner @N= puts a card in the wrong place: leave every @N= out, and restore takes the order that a key card names, if there is one. If you know that these keys belong together and that each card is in its place, add --accept-tie-mismatch, and compare the first two addresses before you trust it."),
        (CliTab::Me, "bundle", 8, "me: the md1 card and the mk1 cards do not restore a wallet together: the md1 card names no fingerprint for the keys @0, @1, so an mk1 card fits more than one of them, and another order of the keys can be another wallet. Nothing was written."),
        (CliTab::Mk, "encode", 2, "mk: the policy card holds no key for @2, so the wallet has no name yet: it needs every key. Give the policy card with all keys, or make a card that names no wallet with --untied"),
        (CliTab::Mk, "verify", 1, "mk: mismatch on wallet_ties: expected 4ecb83de, found 4bb3aabd"),
        (CliTab::Mk, "decode", 2, "mk: mk1: the wallets on the card are not in order"),
        (CliTab::Mk, "decode", 2, "mk: mk1 version 0 is not one this release reads (it reads 1)"),
        (CliTab::Me, "bundle", 8, "me: the keys make wallet 4ecb83de, and no key card names it: 75d4f names 7cb27ebf. A card of another wallet may be among them: give only this wallet's mk1 cards."),
    ] {
        let h = after(tab, name, code, "", &format!("{line}\n"));
        assert!(h.query_by_label_contains(line).is_some(), "not on the screen: {line}");
        assert!(h.query_by_label_contains("exit: 0").is_none(), "{line}");
    }
}

/// A run that says nothing on ties is shown as before.
#[test]
fn gui_other_results_are_as_before() {
    let line = "warning: something else";
    let h = after(CliTab::Md, "address", 0, "tb1qxyz\n", &format!("{line}\n"));
    assert!(h.query_by_label(DONE).is_some());
    assert!(h.query_by_label_contains(line).is_none(), "show stderr is off");
    // Words that a card without a tie must not get (row no_checked_word_for_untied).
    for text in [WARNED, NOT_COMPARED, NO_WALLET, NO_WALLETS, ACCEPTS] {
        for word in ["checked", "confirmed", "matches", "verified", "belongs to this", "✓"] {
            assert!(!text.contains(word), "{word}: {text}");
        }
    }
}
