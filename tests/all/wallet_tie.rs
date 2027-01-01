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

/// The cards of the spec's 3.5, both forms, and one whose path is in the short
/// form (taproot, `m/48'/1'/0'/3'`): the form knows them as key cards, so they
/// may stand in the command. A card of today (version 0) is none.
#[test]
fn gui_key_cards_of_version_1_are_public() {
    use mnemonic_gui::secrets::public_composite_value;
    for card in [
        "mk1ppwh20pqpcqhevn7haeutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4v3raepqeznq5p8ty mk1ppwh20pp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4f6af738rhal2ncejetd2",
        "mk1ppuvmvpqp3eutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4dr4p7ds9zahurplhexyuxhvp mk1ppuvmvppj9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4t3ndjh7fw7g5uljvvc08",
        "mk1ppfq9fpqp3eutks2rqzrtp70htq5swd82cv9wzgwyk5z4k8dg8j0ucwfl3eeq4ll6fsta2xujj3n7v3dhspekrn0dsg47fm95urwfty3z8ey mk1ppfq9fpp8s7zz79pakzfx6mdjztdjgjc38dsr0mqa4mw7zy2x9yq48f03z9hzz4yk4zyk",
    ] {
        assert!(public_composite_value("mk1", card), "{card}");
    }
    let old = "mk1qpe9m4pqqsqsqqqqqpeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qjt8k8r9fgxmzmht mk1qpe9m4pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6n0yhwh6mr79jfqallmwff";
    assert!(!public_composite_value("mk1", old));
}

/// `mr member` and `mr address` take `--accept-tie-mismatch`, and no form has
/// the old name.
#[test]
fn gui_mr_has_accept_tie_mismatch() {
    let with = |name: &str| {
        let has = |s: &&SubcommandSchema| s.flags.iter().any(|f| f.name == name);
        schema::mr::SCHEMA.subcommands.iter().filter(has).count()
    };
    assert_eq!((with("--accept-tie-mismatch"), with("--accept-stub-mismatch")), (2, 0));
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

const WENT_OFF: &str = "This box went off: a field that decides the wallet changed after you ticked it. Tick it again only if it holds for what the form says now.";

/// A tick holds for the cards that stood there. When a card, a key, the seed or
/// the file behind a path changes, the box goes off and the line under it says so.
#[test]
fn gui_tie_box_goes_off_when_the_cards_change() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cards.txt");
    std::fs::write(&file, "mk1x").unwrap();
    let in_file = ("--from-mk1-file", FlagValue::Path(file.display().to_string()));
    let was = |tab, name: &'static str, flag: &'static str, fields: Vec<(&'static str, FlagValue)>| (tab, name, flag, fields);
    let forms = [
        was(CliTab::Md, "address", "--accept-tie-mismatch", vec![("--from-mk1", text("mk1a"))]),
        was(CliTab::Md, "descriptor", "--accept-tie-mismatch", vec![in_file]),
        was(CliTab::Mnemonic, "restore", "--accept-tie-mismatch", vec![("--md1", text("md1a")), ("--cosigner", text("mk1a"))]),
        was(CliTab::Mnemonic, "restore", "--allow-mismatch", vec![("--expect-fingerprint", text("73c5da0a"))]),
        was(CliTab::Mnemonic, "bundle", "--untied", vec![("--scheme", FlagValue::Dropdown("bip84".into()))]),
        was(CliTab::Mk, "encode", "--untied", vec![("--xpub", text(TPUB))]),
        was(CliTab::Mr, "address", "--accept-tie-mismatch", vec![("--keys", text("@0=mk1a"))]),
    ];
    type Change = (&'static str, fn(&mut FormState));
    let change: [Change; 5] = [
        ("a card more", |st| {
            let (of, mut card) = st.values[0].clone();
            if let FlagValue::Text(t) | FlagValue::Path(t) = &mut card {
                t.push('4');
            }
            st.values.push((of, card));
        }),
        ("a card changed", |st| match &mut st.values[0].1 {
            FlagValue::Text(t) | FlagValue::Dropdown(t) | FlagValue::Path(t) => t.push('4'),
            _ => unreachable!(),
        }),
        ("the last card gone", |st| {
            st.values.remove(0);
        }),
        ("another network", |st| {
            st.values.retain(|(k, _)| k != "--network");
            st.values.push(("--network".into(), FlagValue::Dropdown("testnet".into())));
        }),
        ("the file rewritten", |_| ()),
    ];
    for (tab, name, flag, fields) in &forms {
        let key = format!("{}:{name}", tab.bin_name());
        let on = |h: &Harness<'static, MnemonicGuiApp>| {
            h.state().form_state[&key].values.iter().any(|(k, v)| k == flag && *v == TICK)
        };
        for (what, how) in change {
            let by_file = what == "the file rewritten";
            if by_file && fields[0].0 != "--from-mk1-file" {
                continue;
            }
            if what == "another network" && *tab == CliTab::Mk {
                continue; // `mk encode` has none.
            }
            let schema = mnemonic_gui::form::render_emit::schema_for(*tab);
            let first = sub(schema, name).flags.iter().find(|f| f.name == fields[0].0).unwrap();
            if what == "a card more" && !first.repeating {
                continue;
            }
            let mut v = fields.clone();
            v.push((flag, TICK));
            let mut h = form(*tab, name, FormState::from_pairs(v));
            h.run();
            assert!(on(&h), "{key} {flag}: off by itself");
            assert!(h.query_by_label(WENT_OFF).is_none(), "{key} {flag}");

            // How the answer is written decides no wallet.
            let st = h.state_mut().form_state.get_mut(&key).unwrap();
            st.values.push(("--json".into(), TICK));
            st.values.push(("--count".into(), FlagValue::Number(3)));
            h.run();
            assert!(on(&h), "{key} {flag}: off after --json and --count");

            how(h.state_mut().form_state.get_mut(&key).unwrap());
            if by_file {
                std::fs::write(&file, "mk1another").unwrap();
            }
            h.run();
            assert!(!on(&h), "{key} {flag}, {what}: still ticked");
            assert_eq!(h.query_all_by_label(WENT_OFF).count(), 1, "{key} {flag}, {what}: no word on it");

            // Ticked again, it holds for these.
            let st = h.state_mut().form_state.get_mut(&key).unwrap();
            st.values.retain(|(k, _)| k != flag);
            st.values.push((flag.to_string(), TICK));
            h.run();
            assert!(on(&h), "{key} {flag}, {what}: it cannot be ticked again");
            assert!(h.query_by_label(WENT_OFF).is_none(), "{key} {flag}, {what}");
        }
    }
}

/// A seed and a slot row decide the wallet too, and a form that was left and
/// changed meanwhile does not keep its tick.
#[test]
fn gui_tie_box_goes_off_when_a_seed_or_a_slot_changes() {
    use mnemonic_gui::form::slot_editor::{SlotRow, SlotSubkey};
    let off = |h: &Harness<'static, MnemonicGuiApp>, key: &str, flag: &str| {
        !h.state().form_state[key].values.iter().any(|(k, v)| k == flag && *v == TICK)
    };
    let from = |words: &str| text(&format!("phrase={words}"));
    let mut h = form(CliTab::Mnemonic, "restore", FormState::from_pairs(vec![
        ("--from", from("zoo")), ("--cosigner", text("mk1a")), ("--accept-tie-mismatch", TICK),
    ]));
    let st = h.state_mut().form_state.get_mut("mnemonic:restore").unwrap();
    st.values.retain(|(k, _)| k != "--from");
    st.values.push(("--from".into(), from("abandon")));
    h.run();
    assert!(off(&h, "mnemonic:restore", "--accept-tie-mismatch"), "another seed");

    let mut h = form(CliTab::Mnemonic, "bundle", FormState::from_pairs(vec![("--untied", TICK)]));
    let row = SlotRow { index: 0, subkey: SlotSubkey::Xpub, value: TPUB.into() };
    h.state_mut().form_state.get_mut("mnemonic:bundle").unwrap().slots.rows.push(row);
    h.run();
    assert!(off(&h, "mnemonic:bundle", "--untied"), "another slot");

    let mut h = form(CliTab::Md, "address", FormState::from_pairs(vec![("--from-mk1", text("mk1a")), ("--accept-tie-mismatch", TICK)]));
    h.state_mut().active_subcommand.insert(CliTab::Md, "descriptor".into());
    h.run();
    h.state_mut().form_state.get_mut("md:address").unwrap().values.push(("--from-mk1".into(), text("mk1b")));
    h.state_mut().active_subcommand.insert(CliTab::Md, "address".into());
    h.run();
    assert!(off(&h, "md:address", "--accept-tie-mismatch"), "changed while another form stood there");
}

/// Two wallets of the same keys can share the first address.
#[test]
fn gui_restore_hint_asks_for_two_addresses() {
    let h = after_args(CliTab::Mnemonic, "restore", &["--md1", "md1x"], "x\n", "");
    let hint = "Compare the full policy, key origins and the first two receive addresses with your original wallet (--count 2 shows both). Stop if they disagree.";
    assert!(h.query_by_label_contains(hint).is_some());
}

/// A policy card that holds every key: `mnemonic restore` compares the keys of the
/// key cards with it, and speaks of a tie only when a card names no wallet or
/// another. Its silence is no missing comparison.
#[test]
fn gui_restore_with_every_key_on_the_policy_card() {
    let args = &["--md1", "md1x", "--cosigner", "@1=mk1x"][..];
    let line = "The policy card holds every key. The program compared the key cards with it and gave no warning on the wallets they name.";
    let row = "  cosigner @1: b8688df1 [48'/1'/0'/2']  cross-checked\n";
    let partial = "PARTIAL: cross-checked 1/2 cosigners; positions @0 were NOT independently verified — confirm their fingerprints against your records before importing\n";
    for (out, err) in [(row, ""), (row, partial), ("wpkh(x)\n", partial), (r#"{"cosigner_keys":[{"note":"cross-checked"}]}"#, "")] {
        let h = after_args(CliTab::Mnemonic, "restore", args, out, err);
        assert!(h.query_by_label(DONE).is_some(), "{out}{err}");
        assert!(h.query_by_label(line).is_some(), "{out}{err}");
    }
    // A key that is not the policy card's was let through: not a word of comfort.
    let over = "✗ MISMATCH (overridden): a supplied cross-check key does NOT match the md1 wallet\n";
    let h = after_args(CliTab::Mnemonic, "restore", args, row, over);
    assert!(h.query_by_label(NOT_COMPARED).is_some() && h.query_by_label(line).is_none());
    // A card that names none keeps the program's note.
    let none = "note: key card 3538b names no wallet; its key is one of this wallet's\n";
    let h = after_args(CliTab::Mnemonic, "restore", args, row, none);
    assert!(h.query_by_label(NOT_COMPARED).is_some() && h.query_by_label(line).is_none());
    // `me bundle` is silent there too, and its manifest says that every key is on the card.
    let manifest = |slots: u8, more: &str| {
        format!(r#"{{"key_slots":{slots},"keyless_template":false{more},"sets":[{{"kind":"mk1"}}],"plates":[{{"kind":"mk1-chunk"}}]}}"#)
    };
    let h = after_args(CliTab::Me, "bundle", &[], &manifest(2, ""), "");
    assert!(h.query_by_label(DONE).is_some() && h.query_by_label(line).is_some());
    // No policy card, one that lacks a key, one without keys.
    for out in [manifest(0, ""), manifest(2, r#","missing_keys":[{}]"#), manifest(2, "").replace("false", "true")] {
        let h = after_args(CliTab::Me, "bundle", &[], &out, "");
        assert!(h.query_by_label(NOT_COMPARED).is_some() && h.query_by_label(line).is_none(), "{out}");
    }
    // The keyless way says which wallet the keys make; without that it is silent.
    let h = after_args(CliTab::Mnemonic, "restore", args, "multisig wallet completed from template:\n", "wallet-id (completed): 00\n");
    assert!(h.query_by_label(NOT_COMPARED).is_some() && h.query_by_label(line).is_none());
}

/// Is `flag` still ticked in the form `key` after a frame? The line stands if not.
fn stays(h: &mut Harness<'static, MnemonicGuiApp>, key: &str, flag: &str) -> bool {
    h.run();
    let on = h.state().form_state[key].values.iter().any(|(k, v)| k == flag && *v == TICK);
    assert_eq!(h.query_by_label(WENT_OFF).is_some(), !on, "{key} {flag}");
    on
}

/// Every file that decides the wallet counts, wherever its path stands in the field, and
/// a swap that keeps the length and the time is one too.
#[test]
fn gui_tie_box_goes_off_when_a_file_is_swapped() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    let path = |name: &str| at(name).display().to_string();
    let write = |name: &str, what: &str| std::fs::write(at(name), what).unwrap();

    // mr: the passphrase file of seed 1. Its field is a seat and a path.
    write("pass", "one");
    let row = FlagValue::NodeValueComposite { node: "1".into(), value: path("pass") };
    let mut h = form(CliTab::Mr, "address", FormState::from_pairs(vec![("--passphrase-file", row), ("--accept-unconfirmed-seeds", TICK)]));
    assert!(stays(&mut h, "mr:address", "--accept-unconfirmed-seeds"));
    write("pass", "another");
    assert!(!stays(&mut h, "mr:address", "--accept-unconfirmed-seeds"), "another passphrase");

    // md: the text field that takes a file.
    write("against", "md1x");
    let fields = vec![("--from-mk1", text("mk1a")), ("--verify-against", text(&path("against"))), ("--accept-tie-mismatch", TICK)];
    let mut h = form(CliTab::Md, "descriptor", FormState::from_pairs(fields));
    assert!(stays(&mut h, "md:descriptor", "--accept-tie-mismatch"));
    write("against", "md1another");
    assert!(!stays(&mut h, "md:descriptor", "--accept-tie-mismatch"), "another card to compare with");

    // Cards of two wallets, as long and as old as each other: a memory stick keeps times
    // to two seconds.
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    for name in ["cards", "others"] {
        write(name, &format!("mk1{}", &name[..5]));
        std::fs::File::options().write(true).open(at(name)).unwrap().set_modified(old).unwrap();
    }
    let cards = |name: &str| FormState::from_pairs(vec![("--from-mk1-file", FlagValue::Path(path(name))), ("--accept-tie-mismatch", TICK)]);
    let mut h = form(CliTab::Md, "address", cards("cards"));
    assert!(stays(&mut h, "md:address", "--accept-tie-mismatch"));
    std::fs::rename(at("others"), at("cards")).unwrap();
    assert!(!stays(&mut h, "md:address", "--accept-tie-mismatch"), "a file as long and as old");

    // Not there, then a folder, then a file.
    let mut h = form(CliTab::Md, "address", cards("late"));
    assert!(stays(&mut h, "md:address", "--accept-tie-mismatch"));
    std::fs::create_dir(at("late")).unwrap();
    assert!(!stays(&mut h, "md:address", "--accept-tie-mismatch"), "a folder");
    let mut h = form(CliTab::Md, "address", cards("late"));
    assert!(stays(&mut h, "md:address", "--accept-tie-mismatch"));
    std::fs::remove_dir(at("late")).unwrap();
    write("late", "mk1x");
    assert!(!stays(&mut h, "md:address", "--accept-tie-mismatch"), "a file in place of the folder");
}

/// A field cleared and typed again was empty in between: the box went off then, and the
/// same text does not bring it back. A tick of one form is none of another.
#[test]
fn gui_tie_box_does_not_come_back_by_itself() {
    let key = "md:address";
    let flag = "--accept-tie-mismatch";
    let mut h = form(CliTab::Md, "address", FormState::from_pairs(vec![("--from-mk1", text("mk1a")), (flag, TICK)]));
    assert!(stays(&mut h, key, flag));
    let set = |h: &mut Harness<'static, MnemonicGuiApp>, v: &str| {
        h.state_mut().form_state.get_mut(key).unwrap().values.iter_mut().find(|(k, _)| k == "--from-mk1").unwrap().1 = text(v);
    };
    set(&mut h, "");
    assert!(!stays(&mut h, key, flag));
    set(&mut h, "mk1a");
    assert!(!stays(&mut h, key, flag));

    // The other form of the same program has the same field and its own box.
    h.state_mut().form_state.insert("md:descriptor".into(), FormState::from_pairs(vec![("--from-mk1", text("mk1a"))]));
    h.state_mut().active_subcommand.insert(CliTab::Md, "descriptor".into());
    h.run();
    assert!(h.query_by_label(WENT_OFF).is_none());
    assert!(!h.state().form_state["md:descriptor"].has_value(flag));
}

/// Keeping the spaces can select another wallet even when the text or
/// file has not changed. An approval given in either mode is specific to it.
#[test]
fn changing_passphrase_handling_clears_wallet_approvals_both_ways() {
    use mnemonic_gui::form::invocation::PASSPHRASE_EXACT;
    use mnemonic_gui::form::wallet_tick::{WalletTicks, WENT_OFF};
    for (sch, verb, approvals) in [
        (&schema::mnemonic::SCHEMA, "restore", "--accept-tie-mismatch --allow-mismatch"),
        (&schema::mr::SCHEMA, "member", "--accept-tie-mismatch --accept-unconfirmed-seeds"),
        (&schema::mr::SCHEMA, "address", "--accept-tie-mismatch --accept-unconfirmed-seeds"),
        (&schema::mr::SCHEMA, "export", "--accept-unconfirmed-seeds"),
    ] {
        let sub = sub(sch, verb);
        for was_exact in [false, true] {
            let mut ticks = WalletTicks::default();
            let mut pairs: Vec<_> = approvals.split_whitespace().map(|name| (name, TICK)).collect();
            if was_exact {
                pairs.push((PASSPHRASE_EXACT, TICK));
            }
            let mut state = FormState::from_pairs(pairs);
            ticks.check(verb, sch, sub, &mut state);
            assert!(!ticks.check(verb, sch, sub, &mut state));
            if was_exact {
                state.values.retain(|(k, _)| k != PASSPHRASE_EXACT);
            } else {
                state.values.push((PASSPHRASE_EXACT.into(), TICK));
            }
            assert!(ticks.check(verb, sch, sub, &mut state), "{verb} from exact={was_exact}");
            assert_eq!(state.has_value(PASSPHRASE_EXACT), !was_exact);
            for flag in approvals.split_whitespace() {
                assert!(!state.has_value(flag), "{verb} {flag}");
                assert_eq!(ticks.line(verb, flag), Some(WENT_OFF), "{verb} {flag}");
            }
        }
    }
}

/// The fields that leave a tick on, form by form. None of them can change a wallet, a
/// card, a key, a seed or a network; `--index`, `--count`, `--chain` and `--change` pick
/// addresses of the wallet that was looked at. The rest are consents of their own. A field
/// that the form does not send here (a default, one that is off) is left out.
#[test]
fn gui_tie_tick_stays_only_beside_fields_of_the_answer() {
    use mnemonic_gui::form::wallet_tick::WalletTicks;
    use mnemonic_gui::schema::{FlagKind, SeatValue};
    let kept: [(CliTab, &str, &str, &str); 8] = [
        (CliTab::Mnemonic, "bundle", "--untied", "--group-size --passphrase-exact --json --path-exact"),
        (CliTab::Mnemonic, "restore", "--accept-tie-mismatch", "--format --count --allow-mismatch --out --json --allow-search-time"),
        (CliTab::Mk, "encode", "--untied", "--group-size --path-exact --short-path --out --json"),
        (CliTab::Md, "address", "--accept-tie-mismatch", "--chain --change --index --count --json --experimental --allow-invalid-miniscript"),
        (CliTab::Md, "descriptor", "--accept-tie-mismatch", "--chain --change --emit --json --experimental --allow-invalid-miniscript"),
        (CliTab::Mr, "member", "--accept-tie-mismatch", "--accept-seed-language --accept-tip --open-slot --accept-clamped --reorder-slot --lockup-slot --lockup-no-window --accept-deadline --beyond-horizon --for-spend --accept-unconfirmed-seeds"),
        (CliTab::Mr, "address", "--accept-tie-mismatch", "--index --accept-seed-language --accept-tip --change --open-slot --accept-clamped --reorder-slot --lockup-slot --lockup-no-window --accept-deadline --beyond-horizon --accept-unconfirmed-seeds"),
        (CliTab::Mr, "export", "--accept-unconfirmed-seeds", "--accept-seed-language"),
    ];
    let mut wrong = Vec::new();
    for (tab, name, tick, want) in kept {
        let schema = mnemonic_gui::form::render_emit::schema_for(tab);
        let sub = sub(schema, name);
        let mut stayed = Vec::new();
        for flag in sub.flags.iter().filter(|f| f.name != tick) {
            let value = match flag.kind {
                FlagKind::Boolean => TICK,
                FlagKind::Text => text("7"),
                FlagKind::Number { .. } => FlagValue::Number(7),
                FlagKind::Path { .. } => FlagValue::Path("/nonexistent-tie/x".into()),
                FlagKind::Dropdown(of) => FlagValue::Dropdown(of.iter().rfind(|v| !v.is_empty()).unwrap().to_string()),
                FlagKind::SeatRow(SeatValue::None) => FlagValue::NodeValueComposite { node: "7".into(), value: String::new() },
                FlagKind::SeatRow(_) => FlagValue::NodeValueComposite { node: "7".into(), value: "x".into() },
                _ => panic!("{name} {}: a kind without a sample", flag.name),
            };
            let mut st = FormState::from_pairs(vec![("--from-mk1", text("mk1a")), (tick, TICK)]);
            let before = assemble_argv(schema, sub, &st);
            let mut ticks = WalletTicks::default();
            ticks.check("f", schema, sub, &mut st);
            st.values.push((flag.name.to_string(), value));
            if assemble_argv(schema, sub, &st) == before {
                continue; // The form does not send it here: the command is the same.
            }
            ticks.check("f", schema, sub, &mut st);
            if st.has_value(tick) {
                stayed.push(flag.name);
            }
        }
        if stayed != want.split(' ').collect::<Vec<_>>() {
            wrong.push(format!("{} {name}: {}", tab.bin_name(), stayed.join(" ")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The plain "done" stands only where nothing at all is said on ties and the form of the
/// answer is known.
#[test]
fn gui_every_key_on_the_card_and_a_word_this_window_does_not_know() {
    let line = "The policy card holds every key. The program compared the key cards with it and gave no warning on the wallets they name.";
    let plain = |h: &Harness<'static, MnemonicGuiApp>| h.query_by_label(DONE).is_some() || h.query_by_label(line).is_some();
    let restore = &["--md1", "md1x", "--cosigner", "@1=mk1x"][..];
    let row = "  cosigner @1: b8688df1 [48'/1'/0'/2']  cross-checked\n";
    let manifest = |slots: &str, more: &str| {
        format!(r#"{{"key_slots":{slots},"keyless_template":false{more},"sets":[{{"kind":"mk1"}}],"plates":[{{"kind":"mk1-chunk"}}]}}"#)
    };
    let h = after_args(CliTab::Me, "bundle", &[], &manifest("2", r#","missing_keys":[]"#), "");
    assert!(plain(&h));
    for said in [
        "caution: key card 3538b names wallet aabbccdd; this is wallet 11223344\n",
        "the wallet tie of key card 3538b is another one\n",
        "note: of the key cards for this policy, 3538b is of wallet aabbccdd\n",
    ] {
        for (tab, verb, args, out) in [
            (CliTab::Mnemonic, "restore", restore, row.to_string()),
            (CliTab::Me, "bundle", &[][..], manifest("2", "")),
        ] {
            let h = after_args(tab, verb, args, &out, said);
            assert!(!plain(&h) && h.query_by_label(NOT_COMPARED).is_some(), "{verb}: {said}");
            assert!(h.query_by_label_contains(said.trim_end()).is_some(), "{verb}: {said}");
        }
    }
    for out in [
        manifest("2", r#","missing_keys":{"slots":[1]}"#),
        manifest("2", r#","missing_keys":1"#),
        manifest("2", r#","missing_keys":null"#),
        manifest("\"2\"", ""),
        manifest("2", "").replace("false", "null"),
        manifest("2", "").replace(r#""keyless_template":false,"#, ""),
    ] {
        let h = after_args(CliTab::Me, "bundle", &[], &out, "");
        assert!(!plain(&h) && h.query_by_label(NOT_COMPARED).is_some(), "{out}");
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
        notes: Vec::new(),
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
        "warning: key card 1c2f4 names another wallet (4bb3aabd), not the one that these keys make. That is right only if its key is also used in wallet 7cb27ebf. Compare the first two addresses with ones you know before you trust it.",
        "warning: the keys make wallet 4ecb83de, and no key card names it: 75d4f names 7cb27ebf; af232 names no wallet. Accepted by --accept-tie-mismatch. Compare the first two addresses with ones you know before you trust it.",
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

// `mr` 0.1.0-alpha.9 (d3dfe3cf), run on a signet card of its own tests (`uk`,
// wsh multi 2 of 3, keyed) with key plates (mk encode) whose xpub text states
// the parent fingerprint 0badcafe (`OTHER`), the card's own (`OWN`), or
// 0badcafe and another wallet's tie (`FOREIGN`); stderr whole, exit 0.
const MR_OTHER_PARENT: [(&str, &str); 4] = [
    ("verify", r#"warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
"#),
    ("export", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
"#),
    ("member", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
compare seat checks: @0 sc:4923-f7dc-f523-15fb-271c-abf0-70d4-9dfc, @1 sc:1080-ef94-3f88-81c7-0efa-9dd0-db6c-0411, @2 sc:5647-5dbf-06e3-f405-4c00-eb13-4f8c-3322
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) (`--accept-tip` is given)
warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
a Coldcard signs as the first registered wallet with the same keys unless you start from the member's own wallet (Settings > Multisig/Miniscript > <wallet> > Sign PSBT, then load the PSBT from microSD, Virtual Disk, NFC or QR) or a host sends that wallet's name over USB; if it refuses ('spk mismatch') or shows another member's name, sign that way; one member per PSBT
"#),
    ("address", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) (`--accept-tip` is given)
warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
before the first deposit to this shape, check this address on a signer's screen
"#),
];
const MR_OWN_PARENT: [(&str, &str); 4] = [
    ("verify", r#""#),
    ("export", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
"#),
    ("member", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
compare seat checks: @0 sc:4923-f7dc-f523-15fb-271c-abf0-70d4-9dfc, @1 sc:1080-ef94-3f88-81c7-0efa-9dd0-db6c-0411, @2 sc:5647-5dbf-06e3-f405-4c00-eb13-4f8c-3322
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) (`--accept-tip` is given)
a Coldcard signs as the first registered wallet with the same keys unless you start from the member's own wallet (Settings > Multisig/Miniscript > <wallet> > Sign PSBT, then load the PSBT from microSD, Virtual Disk, NFC or QR) or a host sends that wallet's name over USB; if it refuses ('spk mismatch') or shows another member's name, sign that way; one member per PSBT
"#),
    ("address", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) (`--accept-tip` is given)
before the first deposit to this shape, check this address on a signer's screen
"#),
];
const MR_FOREIGN_PARENT: [(&str, &str); 4] = [
    ("verify", r#"warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
warning: key plate 1 names another wallet (7cb27ebf), not one that these keys make. Compare the first two addresses with ones you know before you trust it.
"#),
    ("export", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
warning: key plate 1 names another wallet (7cb27ebf), not one that these keys make. Compare the first two addresses with ones you know before you trust it.
"#),
    ("member", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
compare seat checks: @0 sc:4923-f7dc-f523-15fb-271c-abf0-70d4-9dfc, @1 sc:1080-ef94-3f88-81c7-0efa-9dd0-db6c-0411, @2 sc:5647-5dbf-06e3-f405-4c00-eb13-4f8c-3322
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) (`--accept-tip` is given)
warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
warning: key plate 1 names another wallet (7cb27ebf), not one that these keys make. Compare the first two addresses with ones you know before you trust it.
a Coldcard signs as the first registered wallet with the same keys unless you start from the member's own wallet (Settings > Multisig/Miniscript > <wallet> > Sign PSBT, then load the PSBT from microSD, Virtual Disk, NFC or QR) or a host sends that wallet's name over USB; if it refuses ('spk mismatch') or shows another member's name, sign that way; one member per PSBT
"#),
    ("address", r#"this set may have addenda: 4 slots of room are free; an addendum card, if one exists, names set c29b61b0cb778af6; keep every card of this set together in every kit and give each to `mr` with `--card`
warning: tip height 270,000 and time 1,790,000,000 disagree by 336 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days
warning: this release's anchor is 2,211 days old at this tip, which does not explain a gap of 336 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) (`--accept-tip` is given)
warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
warning: key plate 1 names another wallet (7cb27ebf), not one that these keys make. Compare the first two addresses with ones you know before you trust it.
before the first deposit to this shape, check this address on a signer's screen
"#),
];
/// Two seats at once: one line for each.
const MR_TWO_SEATS: &str = r#"warning: seat @0: plate 1 states the parent fingerprint 0badcafe, the card states 39a602d9: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 1's is used
warning: seat @1: plate 2 states the parent fingerprint 0badcafe, the card states afd78d1f: the key and the addresses are the same, but only one of the two xpub texts is the signer's own: compare them with the signer; plate 2's is used
"#;
/// The first line of stdout of each of these runs.
const MR_STDOUT: &str = "set id: c29b61b0cb778af6\n";
const TWO_PARENTS: &str = "of the two xpub texts is the signer's own";

fn two_parents(err: &str) -> Vec<&str> {
    err.lines().filter(|l| l.contains(TWO_PARENTS)).collect()
}

/// `mr`: two xpub texts of one key state different parent fingerprints. A
/// warning on the key cards: its line stands above the output, whole.
#[test]
fn gui_two_parents_warning_is_on_the_screen() {
    let runs = MR_OTHER_PARENT.into_iter().chain([("verify", MR_TWO_SEATS)]);
    for (name, err) in runs {
        let h = after(CliTab::Mr, name, 0, MR_STDOUT, err);
        assert!(h.query_by_label(WARNED).is_some(), "{name}");
        assert!(h.query_by_label(DONE).is_none(), "{name}");
        let lines = two_parents(err);
        assert!(!lines.is_empty(), "{name}");
        for line in lines {
            assert!(h.query_by_label_contains(line).is_some(), "{name}, not on the screen: {line}");
        }
    }
}

/// That line says that the addresses are the same: it asks for no comparison, so
/// "show stdout" off stays off. Another warning beside it still asks.
#[test]
fn gui_two_parents_asks_for_no_addresses() {
    // `mr` writes this note (`ties.rs`); it is no warning, and names addresses.
    let note = "note: the wallet that the key plates name was not compared: its addresses cannot be worked out from public keys";
    for (name, err) in MR_OTHER_PARENT {
        for err in [err.to_string(), format!("{err}{note}\n")] {
            let h = after(CliTab::Mr, name, 0, MR_STDOUT, &err);
            assert!(h.query_by_label(WARNED).is_some(), "{name}");
            assert!(h.query_by_label_contains(MR_STDOUT.trim_end()).is_none(), "{name}: {err}");
        }
    }
    for (name, err) in MR_FOREIGN_PARENT {
        let h = after(CliTab::Mr, name, 0, MR_STDOUT, err);
        assert!(h.query_by_label(WARNED).is_some(), "{name}");
        assert!(h.query_by_label_contains(MR_STDOUT.trim_end()).is_some(), "{name}");
        let other = err.lines().find(|l| l.contains("names another wallet (")).expect("a tie warning");
        for line in two_parents(err).into_iter().chain([other]) {
            assert!(h.query_by_label_contains(line).is_some(), "{name}, not on the screen: {line}");
        }
    }
}

/// Beside another exit code than 0 the line is shown, and the exit line is that
/// code's own.
#[test]
fn gui_two_parents_beside_another_exit_code() {
    for code in [1, 4] {
        let h = after(CliTab::Mr, "verify", code, MR_STDOUT, MR_OTHER_PARENT[0].1);
        assert!(h.query_by_label(WARNED).is_none() && h.query_by_label(DONE).is_none(), "{code}");
        assert!(h.query_by_label_contains(&format!("exit: {code}")).is_some(), "{code}");
        let line = two_parents(MR_OTHER_PARENT[0].1)[0];
        assert!(h.query_by_label_contains(line).is_some(), "{code}");
    }
}

/// Equal parent fingerprints: a plain "done".
#[test]
fn gui_equal_parents_read_done() {
    for (name, err) in MR_OWN_PARENT {
        assert!(two_parents(err).is_empty(), "{name}");
        let h = after(CliTab::Mr, name, 0, MR_STDOUT, err);
        assert!(h.query_by_label(DONE).is_some(), "{name}");
        assert!(h.query_by_label(WARNED).is_none(), "{name}");
    }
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
    ] {
        let h = after(tab, name, 0, "x\n", &format!("{line}\n"));
        assert!(h.query_by_label(DONE).is_some(), "{line}");
        assert!(h.query_by_label_contains(line).is_some(), "not on the screen: {line}");
    }
    let line = "note: the card also names 4bb3aabd";
    let h = after_args(CliTab::Mk, "verify", &["--tie", "7cb27ebf"], OK_ALL, &format!("{line}\n"));
    assert!(h.query_by_label(DONE).is_some() && h.query_by_label_contains(line).is_some());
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
        (CliTab::Md, "address", 2, "md: seating refused: the keys make wallet 4ecb83de, and no key card names it: 1c2f4 names 4bb3aabd; 75d4f names 7cb27ebf. A card of another wallet may be among them. If you know that these keys belong together, add --accept-tie-mismatch, and compare the first two addresses before you trust it."),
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

/// The run's own command, where it matters what was asked.
fn after_args(tab: CliTab, name: &str, args: &[&str], out: &str, err: &str) -> Harness<'static, MnemonicGuiApp> {
    let quiet = PersistedState { show_stdout: false, show_stderr: false, ..Default::default() };
    let argv: Vec<String> = [tab.bin_name(), name].iter().chain(args).map(|a| a.to_string()).collect();
    let run = RunResult {
        mask: vec![false; argv.len()],
        argv,
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: out.as_bytes().to_vec(),
        stderr: err.as_bytes().to_vec(),
        notes: Vec::new(),
    };
    harness(tab, name, quiet, FormState::default(), Some(run))
}

const SILENT: &str = "The program said nothing of a key card's wallet tie that this window can read: take the tie as not compared.";
const NOT_ASKED: &str = "The card names a wallet, and no wallet was given to compare it with: --tie, --from-md1 or --from-md1-set.";
const JSON_UNTIED: &str = "The card names no wallet, so there was no tie to compare.";
const OK_ALL: &str = "OK: mk1 string(s) decode cleanly (and any --xpub / --origin-* / --tie / --untied / --from-md1 inputs match)\n";

/// `mk verify --json`, as mk prints it, with these ties and memberships.
fn verify_json(rest: &str) -> String {
    format!(r#"{{"chunk_set_id":{{"declared":"a3782","derived":"a3782","matches":true}},"chunks":2,"corrected":false,"ok":true,"schema_version":1{rest}}}"#)
}

/// A tie counts as compared only where the program says so. An untied card, a card
/// that was compared with nothing, an empty output and a form not known here are all
/// "not compared", each with its line, in text and in JSON.
#[test]
fn gui_silence_is_never_compared() {
    let policy: &[&str] = &["--from-md1", "md1x"];
    let tie: &[&str] = &["--tie", "24ce9718"];
    let cards: &[&str] = &["--from-mk1", "mk1x"];
    let cosigner: &[&str] = &["--cosigner", "@1=MK1X"];
    let verify = (CliTab::Mk, "verify");
    let bundle = (CliTab::Mnemonic, "verify-bundle");
    let me = (CliTab::Me, "bundle");
    let tied = r#","wallet_ties":["24ce9718"]"#;
    let me_json = r#"{"tool":"me","sets":[{"kind":"mk1","total":2}],"plates":[{"kind":"md1"},{"kind":"mk1-chunk"}]}"#;
    for ((tab, name), args, out, err, line) in [
        // An untied card, with nothing given, with a policy, and with a tie list that is empty.
        (verify, &[][..], verify_json(r#","wallet_ties":[]"#), "", JSON_UNTIED),
        (verify, policy, verify_json(r#","membership":[{"result":"key_only","wallet_tie":"24ce9718"}],"wallet_ties":[]"#), "", JSON_UNTIED),
        // A tied card, and nothing to compare it with.
        (verify, &[][..], verify_json(tied), "", NOT_ASKED),
        (verify, &[][..], OK_ALL.to_string(), "", NOT_ASKED),
        // No word, a list that is none, an unknown answer, other shapes.
        (verify, tie, verify_json(""), "", SILENT),
        (verify, tie, verify_json(r#","wallet_ties":null"#), "", SILENT),
        (verify, tie, verify_json(r#","wallet_ties":"24ce9718""#), "", SILENT),
        (verify, tie, verify_json(r#","wallet_ties":[1]"#), "", SILENT),
        (verify, policy, verify_json(tied), "", SILENT),
        (verify, policy, verify_json(&format!(r#","membership":[]{tied}"#)), "", SILENT),
        (verify, policy, verify_json(&format!(r#","membership":[{{"result":"checked"}},{{"result":"other"}}]{tied}"#)), "", SILENT),
        (verify, tie, "[]\n".into(), "", SILENT),
        (verify, tie, "OK\n".into(), "", SILENT),
        (verify, tie, String::new(), "", SILENT),
        (bundle, &[][..], String::new(), "", SILENT),
        (bundle, &[][..], "result: ok\n".into(), "", SILENT),
        (bundle, &[][..], r#"{"schema_version":"9","result":"ok","ties":{"0":"ok"}}"#.into(), "", SILENT),
        (bundle, &[][..], r#"{"result":"ok","checks":"none"}"#.into(), "", SILENT),
        (bundle, &[][..], r#"{"result":"ok","checks":[{"name":"mk1_wallet_tie","passed":true,"status":"ok","detail":""}]}"#.into(), "", SILENT),
        // One card has its row, the other has none.
        (bundle, &[][..], "mk1_xpub_match[0]: ok x\nmk1_wallet_tie[0]: ok the card names this wallet (7cb27ebf)\nmk1_xpub_match[1]: ok x\nresult: ok\n".into(), "", SILENT),
        // Key cards were given, and stderr says nothing of them.
        ((CliTab::Md, "address"), cards, "tb1qxyz\n".into(), "note: stdout is watch-only\n", SILENT),
        ((CliTab::Md, "descriptor"), &["--from-mk1-file", "/x"][..], "wpkh(x)\n".into(), "", SILENT),
        ((CliTab::Mnemonic, "restore"), cosigner, "first recv: tb1qxyz\n".into(), "", SILENT),
        (me, &[][..], me_json.into(), "me: backup needs 3 public plates\n", SILENT),
        (me, &[][..], String::new(), "", SILENT),
        (me, &["--manifest", "/x"][..], String::new(), "  plate 2/3  mk1 [73c5da0a/84'/0'/0'] chunk 1/2\n", SILENT),
    ] {
        let h = after_args(tab, name, args, &out, err);
        assert!(h.query_by_label(NOT_COMPARED).is_some(), "{name} {args:?}, no word on it: {out}{err}");
        assert!(h.query_by_label(DONE).is_none(), "{name} {args:?}, reads as compared: {out}{err}");
        assert!(h.query_by_label_contains(line).is_some(), "{name} {args:?}, the line is not there: {out}{err}");
    }
}

/// What the programs print when a tie was compared, or when there is none to compare.
#[test]
fn gui_a_compared_tie_reads_done() {
    let v1 = "note: the keys make wallet 24ce9718, and 2 of 2 key cards name it: 0b359, 0b35a\n";
    let one = "note: the key makes wallet 24ce9718, and the key card names it: 0b359\n";
    let row = "mk1_xpub_match: ok xpub matches\nmk1_wallet_tie: ok the card names this wallet (24ce9718)\nresult: ok\n";
    let tied = r#","wallet_ties":["24ce9718"]"#;
    for (tab, name, args, out, err) in [
        (CliTab::Mk, "verify", &["--tie", "24ce9718"][..], OK_ALL.to_string(), String::new()),
        (CliTab::Mk, "verify", &["--from-md1", "md1x"][..], OK_ALL.to_string(), String::new()),
        (CliTab::Mk, "verify", &["--untied"][..], OK_ALL.to_string(), String::new()),
        (CliTab::Mk, "verify", &["--tie", "24ce9718"][..], verify_json(tied), String::new()),
        (CliTab::Mk, "verify", &["--from-md1-set", "/x"][..], verify_json(&format!(r#","membership":[{{"result":"checked","wallet_tie":"24ce9718"}}]{tied}"#)), String::new()),
        // It was asked that the card names none, and it does not.
        (CliTab::Mk, "verify", &["--untied"][..], verify_json(r#","wallet_ties":[]"#), String::new()),
        (CliTab::Mnemonic, "verify-bundle", &[][..], row.into(), String::new()),
        (CliTab::Mnemonic, "restore", &["--cosigner", "mk1x"][..], "x\n".into(), v1.into()),
        (CliTab::Md, "address", &["--from-mk1", "mk1x"][..], "{}\n".into(), one.into()),
        (CliTab::Me, "bundle", &[][..], r#"{"sets":[{"kind":"mk1"}]}"#.into(), format!("me: {v1}")),
        // No key card at all.
        (CliTab::Me, "bundle", &[][..], r#"{"sets":[],"plates":[{"kind":"md1"}]}"#.into(), String::new()),
        (CliTab::Md, "address", &[][..], "tb1qxyz\n".into(), String::new()),
        (CliTab::Mnemonic, "restore", &["--cosigner", "xpub6x"][..], "x\n".into(), String::new()),
    ] {
        let h = after_args(tab, name, args, &out, &err);
        assert!(h.query_by_label(DONE).is_some(), "{name} {args:?}: {out}{err}");
        assert!(h.query_by_label_contains(SILENT).is_none(), "{name} {args:?}");
    }
}

/// Every box of every form is either a consent, or one of these, which give nothing
/// up. A box that a program gains is in neither, and this row asks which it is.
const NO_CONSENT: [&str; 48] = [
    "--all-script-types", "--base64", "--bip38-passphrase-stdin", "--bsms-verify-strict", "--change",
    "--change-address", "--compromised", "--decode", "--decrypt-password-stdin", "--deterministic-from-master",
    "--echo", "--elide-prefix", "--emit-record", "--emit-spec", "--exhaustive", "--external-only",
    "--force-chunked", "--hashlock-phrase-stdin", "--hex", "--history", "--independent-paths", "--json",
    "--md-only", "--message-stdin", "--ms1-stdin", "--mt1", "--name-with-passphrase-fp", "--no-auto-repair",
    "--no-child-discovery", "--no-engraving-card", "--no-explain", "--no-now", "--now", "--offline",
    "--passphrase-stdin", "--path-stdin", "--phrase-stdin", "--png", "--policy-id-fingerprint", "--pretty",
    "--privacy-preserving", "--qr", "--quiet", "--random", "--random-phrase", "--recalibrate-threads",
    "--refugium-seats", "--region",
];
const NO_CONSENT_2: [&str; 6] =
    ["--search-cosigner-subset", "--secret-stdin", "--self-check", "--spec-schema", "--stdout", "--xpub-stdin"];

/// `mt encode --offline` makes strings though nobody checked the signatures, so
/// it is never kept. In the other verbs of `mt` it stays: dropping it there would
/// ask a node that the holder said not to ask.
#[test]
fn gui_mt_encode_offline_is_never_kept() {
    for (verb, stays) in [("encode", false), ("decode", true), ("inspect", true), ("verify", true)] {
        let key = format!("mt:{verb}");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
        st.form_state_per_subcommand.insert(key.clone(), FormState::from_pairs(vec![("--offline", TICK)]));
        let kept = |path: &std::path::Path| {
            let loaded = persistence::load(path).expect("load");
            let form = loaded.form_state_per_subcommand.get(&key);
            form.is_some_and(|f| f.values.iter().any(|(k, _)| k == "--offline"))
        };
        persistence::save(&st, &path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap().contains("\"--offline\""), stays, "{verb}: saved");
        assert_eq!(kept(&path), stays, "{verb}: after a save and a load");
        // An old draft that holds it.
        std::fs::write(&path, serde_json::to_string(&st).unwrap()).unwrap();
        assert_eq!(kept(&path), stays, "{verb}: from an old draft");
    }
}

/// The unticked box of `mt encode --offline` says what a Run then does: it is not
/// kept, so it comes back unticked although the holder had ticked it.
#[test]
fn gui_mt_encode_says_when_offline_is_not_ticked() {
    const LINE: &str = "Not ticked: Run gives the whole signed transaction to your Bitcoin node to check it. The node does not send it on. This tick is never saved, so set it again each time you open the window.";
    let lines = |h: &Harness<'static, MnemonicGuiApp>| h.query_all_by_label(LINE).count();
    let ticked = || FormState::from_pairs(vec![("--offline", TICK)]);
    assert_eq!(lines(&form(CliTab::Mt, "encode", FormState::default())), 1, "unticked");
    assert_eq!(lines(&form(CliTab::Mt, "encode", ticked())), 0, "ticked");

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    st.form_state_per_subcommand.insert("mt:encode".into(), ticked());
    persistence::save(&st, &path).unwrap();
    let mut back = persistence::load(&path).expect("load");
    let restored = back.form_state_per_subcommand.remove("mt:encode").unwrap_or_default();
    assert_eq!(lines(&harness(CliTab::Mt, "encode", back, restored, None)), 1, "after a save and a load");

    for verb in ["verify", "decode", "inspect"] {
        assert_eq!(lines(&form(CliTab::Mt, verb, FormState::default())), 0, "{verb}");
    }
}

/// No consent is kept in a draft or comes back from one, in any form of any program.
/// The flags are read from the schema, so a new one cannot be missed.
#[test]
fn gui_no_consent_is_ever_kept() {
    use mnemonic_gui::form::invocation::{is_gui_managed_flag, is_never_saved_flag};
    use mnemonic_gui::schema::FlagKind;
    let schemas: [&'static Schema; 7] = [
        &schema::mnemonic::SCHEMA, &schema::md::SCHEMA, &schema::ms::SCHEMA, &schema::mk::SCHEMA,
        &schema::mr::SCHEMA, &schema::mt::SCHEMA, &schema::me::SCHEMA,
    ];
    // One box is a consent in one form only: `mt encode --offline`.
    let plain = |key: &str, name: &str| {
        (NO_CONSENT.contains(&name) || NO_CONSENT_2.contains(&name)) && (key, name) != ("mt:encode", "--offline")
    };
    let (mut consents, mut seen, mut bad) = (0, std::collections::BTreeSet::new(), Vec::new());
    for sch in schemas {
        for s in sch.subcommands {
            let key = format!("{}:{}", sch.cli_name, s.name);
            for f in s.flags.iter().filter(|f| !is_gui_managed_flag(f.name)) {
                let is_box = matches!(f.kind, FlagKind::Boolean);
                let named_so = f.name.starts_with("--accept") || f.name.starts_with("--allow");
                if is_box {
                    seen.insert(f.name);
                    if is_never_saved_flag(sch.cli_name, s.name, f.name) == plain(&key, f.name) {
                        bad.push(format!("{key} {}: a consent, or not?", f.name));
                    }
                }
                if !(named_so || is_box && !plain(&key, f.name)) {
                    continue;
                }
                consents += 1;
                let value = match f.kind {
                    FlagKind::Boolean => TICK,
                    FlagKind::Dropdown(o) => FlagValue::Dropdown(o.last().unwrap().to_string()),
                    FlagKind::SeatRow(_) => FlagValue::NodeValueComposite { node: "3".into(), value: String::new() },
                    _ => text("2h"),
                };
                let kept = |st: &PersistedState| {
                    let form = st.form_state_per_subcommand.get(&key);
                    form.is_some_and(|st| st.values.iter().any(|(k, _)| k == f.name))
                };
                let dir = tempfile::tempdir().unwrap();
                let path = dir.path().join("state.json");
                let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
                st.form_state_per_subcommand.insert(key.clone(), FormState::from_pairs(vec![(f.name, value)]));
                persistence::save(&st, &path).unwrap();
                if std::fs::read_to_string(&path).unwrap().contains(&format!("\"{}\"", f.name)) {
                    bad.push(format!("{key} {}: saved", f.name));
                }
                std::fs::write(&path, serde_json::to_string(&st).unwrap()).unwrap();
                if kept(&persistence::load(&path).expect("load")) {
                    bad.push(format!("{key} {}: came back", f.name));
                }
            }
        }
    }
    for name in NO_CONSENT.iter().chain(&NO_CONSENT_2) {
        if !seen.contains(name) {
            bad.push(format!("{name}: no form has it"));
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    assert!(consents >= 50, "{consents}");
}

// A real `mr` tie warning that names no address, beside the two-parents line.
#[test]
fn h308_no_address_warning_beside() {
    let np = "warning: key plates of another wallet may be among these: the keys make 7cb27ebf, and no plate names it: 1. Compare each plate with the person who holds its seed.";
    let err = format!("{}{np}\n", MR_OTHER_PARENT[0].1);
    let h = after(CliTab::Mr, "verify", 0, MR_STDOUT, &err);
    assert!(h.query_by_label(WARNED).is_some());
    assert!(h.query_by_label_contains(MR_STDOUT.trim_end()).is_none(), "asked");
}
