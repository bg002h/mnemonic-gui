//! Journey 2026-12-24 (second GUI journey): no network, scheme or restore
//! format is preset; the holder chooses. And the exit line never claims a
//! check that the tool says it did not make.

use std::path::PathBuf;
use std::process::Command;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::exit_badge::CodeScheme;
use mnemonic_gui::form::channels;
use mnemonic_gui::form::slot_model::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::{self, PersistedState};
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState};

const ASK_NETWORK: &str = "Choose the network first.";
const ASK_BUNDLE: &str = "Choose the wallet's scheme first.";
const ASK_VERIFY: &str = "Choose the scheme the bundle was made with or supply its descriptor.";

/// Every form whose `--network` list begins with `mainnet`.
const FORMS: [(CliTab, &str); 22] = [
    (CliTab::Mnemonic, "addresses"),
    (CliTab::Mnemonic, "build-descriptor"),
    (CliTab::Mnemonic, "bundle"),
    (CliTab::Mnemonic, "convert"),
    (CliTab::Mnemonic, "derive-child"),
    (CliTab::Mnemonic, "export-wallet"),
    (CliTab::Mnemonic, "import-wallet"),
    (CliTab::Mnemonic, "nostr"),
    (CliTab::Mnemonic, "restore"),
    (CliTab::Mnemonic, "silent-payment"),
    (CliTab::Mnemonic, "verify-bundle"),
    (CliTab::Mnemonic, "xpub-search-account-of-descriptor"),
    (CliTab::Mnemonic, "xpub-search-address-of-seed"),
    (CliTab::Mnemonic, "xpub-search-passphrase-of-xpub"),
    (CliTab::Mnemonic, "xpub-search-path-of-xpub"),
    (CliTab::Md, "encode"),
    (CliTab::Md, "verify"),
    (CliTab::Md, "descriptor"),
    (CliTab::Md, "address"),
    (CliTab::Md, "decompose"),
    (CliTab::Ms, "derive"),
    (CliTab::Mk, "address"),
];

type Window = Harness<'static, MnemonicGuiApp>;

fn app_state(tab: CliTab) -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: tab,
    }
}

fn open(tab: CliTab, sub: &str, saved: Option<PersistedState>) -> Window {
    let mut app = MnemonicGuiApp::new_headless(app_state(tab), saved, None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 6000.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

fn key(tab: CliTab, sub: &str) -> String {
    format!("{}:{sub}", tab.bin_name())
}

fn value(h: &Window, tab: CliTab, sub: &str, flag: &str) -> String {
    h.state().form_state[&key(tab, sub)].dropdown_value(flag).unwrap_or("").to_string()
}

fn preview(h: &Window) -> String {
    let n = h.get_by_label_contains("Preview: ");
    n.label().or(n.value()).unwrap()
}

/// The y of the list on the row of `flag`'s label. A list has no name of its own.
fn list_y(h: &Window, flag: &str) -> f64 {
    let rows: Vec<f64> = h
        .query_all_by_label_contains(flag)
        .filter_map(|n| n.raw_bounds().map(|b| b.y0))
        .collect();
    h.query_all_by_role(Role::ComboBox)
        .map(|n| n.raw_bounds().unwrap().y0)
        .find(|y| rows.iter().any(|r| (r - y).abs() < 12.0))
        .unwrap_or_else(|| panic!("no list beside {flag}"))
}

/// What the closed list of `flag` shows: the text painted inside its box.
fn shown(h: &Window, flag: &str) -> String {
    fn find(shape: &egui::Shape, inside: egui::Rect) -> Option<String> {
        match shape {
            egui::Shape::Text(t) if inside.contains(t.galley.rect.translate(t.pos.to_vec2()).center()) => {
                Some(t.galley.text().to_string())
            }
            egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, inside)),
            _ => None,
        }
    }
    let y = list_y(h, flag);
    let b = h
        .query_all_by_role(Role::ComboBox)
        .find(|n| n.raw_bounds().unwrap().y0 == y)
        .unwrap()
        .raw_bounds()
        .unwrap();
    let rect = egui::Rect::from_min_max(
        egui::pos2(b.x0 as f32, b.y0 as f32),
        egui::pos2(b.x1 as f32, b.y1 as f32),
    );
    h.output().shapes.iter().find_map(|c| find(&c.shape, rect)).unwrap_or_default()
}

fn choose(h: &mut Window, flag: &str, option: &str) {
    let y = list_y(h, flag);
    h.query_all_by_role(Role::ComboBox)
        .find(|n| n.raw_bounds().unwrap().y0 == y)
        .unwrap()
        .click();
    h.run();
    h.query_all_by_label(option).last().unwrap().click();
    h.run();
}

fn set(h: &mut Window, tab: CliTab, sub: &str, flag: &str, v: FlagValue) {
    let form = h.state_mut().form_state.get_mut(&key(tab, sub)).unwrap();
    form.values.retain(|(k, _)| k != flag);
    form.values.push((flag.to_string(), v));
    h.run();
}

fn run_disabled(h: &Window) -> bool {
    h.get_by_label("Run").is_disabled()
}

fn says(h: &Window, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

#[test]
fn a7_row1_the_22_forms_start_with_no_network_and_run_waits() {
    // The 22 are exactly the schemas' `mainnet` lists.
    let mut census = Vec::new();
    for (tab, sch) in [
        (CliTab::Mnemonic, &schema::mnemonic::SCHEMA),
        (CliTab::Md, &schema::md::SCHEMA),
        (CliTab::Ms, &schema::ms::SCHEMA),
        (CliTab::Mk, &schema::mk::SCHEMA),
        (CliTab::Mr, &schema::mr::SCHEMA),
        (CliTab::Mt, &schema::mt::SCHEMA),
        (CliTab::Me, &schema::me::SCHEMA),
    ] {
        for s in sch.subcommands {
            if s.flags.iter().any(|f| {
                f.name == "--network"
                    && matches!(f.kind, FlagKind::Dropdown(o) if o.first() == Some(&"mainnet"))
            }) {
                census.push((tab, s.name));
            }
        }
    }
    let mut want = FORMS.to_vec();
    census.sort_by_key(|(t, s)| (t.bin_name(), *s));
    want.sort_by_key(|(t, s)| (t.bin_name(), *s));
    assert_eq!(census, want);

    let mut wrong = Vec::new();
    for (tab, sub) in FORMS {
        let h = open(tab, sub, None);
        let got = (
            value(&h, tab, sub, "--network"),
            shown(&h, "--network"),
            preview(&h).contains("--network"),
            run_disabled(&h),
            says(&h, ASK_NETWORK),
        );
        if got != (String::new(), "(choose)".to_string(), false, true, true) {
            wrong.push(format!("{} {sub}: {got:?}", tab.bin_name()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

const COPIES: [&str; 2] = ["Copy command (POSIX)", "Copy command (Windows)"];

fn disabled(h: &Window, label: &str) -> bool {
    h.get_by_label(label).is_disabled()
}

/// Both copy commands of an ordinary form, as `channels` gives them.
fn copy_states(h: &Window, tab: CliTab, sub: &str) -> Vec<channels::copy::CopyState> {
    let sch = match tab {
        CliTab::Mnemonic => &schema::mnemonic::SCHEMA,
        CliTab::Md => &schema::md::SCHEMA,
        CliTab::Ms => &schema::ms::SCHEMA,
        CliTab::Mk => &schema::mk::SCHEMA,
        _ => panic!("no network form on this tab"),
    };
    let s = sch.subcommands.iter().find(|s| s.name == sub).unwrap();
    let (posix, windows) =
        channels::copy::copy_commands(sch, s, &h.state().form_state[&key(tab, sub)], &|_| None);
    vec![posix, windows]
}

/// A copied command never leaves out a choice Run waits for.
#[test]
fn a3_no_copy_leaves_out_a_choice_run_waits_for() {
    let off = |text: &str| {
        let state = channels::copy::CopyState::Disabled(format!("Copy disabled — {text}"));
        vec![state.clone(), state]
    };
    for (tab, sub) in FORMS {
        let h = open(tab, sub, None);
        assert_eq!(copy_states(&h, tab, sub), off(ASK_NETWORK), "{sub}");
        for b in COPIES {
            assert!(disabled(&h, b), "{sub}: {b}");
        }
    }
    for (sub, ask) in [("bundle", ASK_BUNDLE), ("verify-bundle", ASK_VERIFY)] {
        let tab = CliTab::Mnemonic;
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "testnet");
        assert_eq!(copy_states(&h, tab, sub), off(ask), "{sub}");
        for b in COPIES {
            assert!(disabled(&h, b), "{sub}: {b}");
        }
    }
}

/// Tree mode builds its copy texts apart from the other forms.
#[test]
fn a3_tree_mode_copies_wait_for_the_network() {
    use mnemonic_gui::form::tree_model::{TreeNode, TreeState};

    let (tab, sub) = (CliTab::Mnemonic, "build-descriptor");
    let mut h = open(tab, sub, None);
    let mut tree = TreeState::fresh();
    tree.enabled = true;
    tree.root = TreeNode {
        kind: "pk".into(),
        key: "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V".into(),
        ..Default::default()
    };
    tree.recompute_next_id();
    h.state_mut().form_state.get_mut(&key(tab, sub)).unwrap().tree = Some(tree);
    h.run();

    assert!(run_disabled(&h));
    for b in COPIES {
        assert!(disabled(&h, b), "no network: {b}");
    }
    // The spec JSON carries no network.
    assert!(!disabled(&h, "Copy spec JSON"));
    h.get_by_label(COPIES[0]).hover();
    h.run();
    assert!(says(&h, &format!("Copy disabled — {ASK_NETWORK}")));

    choose(&mut h, "--network", "testnet");
    for b in COPIES {
        assert!(!disabled(&h, b), "network chosen: {b}");
    }
}

#[test]
fn a7_row2_a_chosen_mainnet_stands_in_the_command() {
    let mut h = open(CliTab::Md, "address", None);
    choose(&mut h, "--network", "mainnet");
    assert_eq!(value(&h, CliTab::Md, "address", "--network"), "mainnet");
    assert!(preview(&h).contains("--network mainnet"), "{}", preview(&h));
    assert!(!says(&h, ASK_NETWORK));
    // These two declare mainnet as the tool's default; the command says it too.
    for sub in ["descriptor", "decompose"] {
        let mut h = open(CliTab::Md, sub, None);
        choose(&mut h, "--network", "mainnet");
        assert!(preview(&h).contains("--network mainnet"), "md {sub}: {}", preview(&h));
    }
}

#[test]
fn a7_row3_bundle_and_verify_bundle_wait_for_the_scheme() {
    for (sub, ask) in [("verify-bundle", ASK_VERIFY), ("bundle", ASK_BUNDLE)] {
        let mut h = open(CliTab::Mnemonic, sub, None);
        // The network is asked for first.
        assert!(!says(&h, ask), "{sub}");
        choose(&mut h, "--network", "testnet");
        assert!(run_disabled(&h), "{sub}");
        assert!(says(&h, &format!("Run disabled — {ask}")), "{sub}");
        assert_eq!(value(&h, CliTab::Mnemonic, sub, "--scheme"), "", "{sub}");
        assert_eq!(shown(&h, "--scheme"), "(choose)", "{sub}");
        set(&mut h, CliTab::Mnemonic, sub, "--descriptor", FlagValue::Text("wpkh(@0)".into()));
        assert!(!says(&h, ask), "{sub}: --descriptor stands in for the scheme");
        set(&mut h, CliTab::Mnemonic, sub, "--descriptor", FlagValue::Text(String::new()));
        set(&mut h, CliTab::Mnemonic, sub, "--descriptor-file", FlagValue::Path("/tmp/d".into()));
        assert!(!says(&h, ask), "{sub}: --descriptor-file stands in for the scheme");
    }
}

#[test]
fn a7_row4_restore_starts_with_no_scheme_and_no_format() {
    let h = open(CliTab::Mnemonic, "restore", None);
    for flag in ["--scheme", "--format"] {
        assert_eq!(value(&h, CliTab::Mnemonic, "restore", flag), "", "{flag}");
        assert_eq!(shown(&h, flag), "(none)", "{flag}");
        assert!(!preview(&h).contains(flag), "{}", preview(&h));
    }
    for sub in ["export-wallet", "convert"] {
        let h = open(CliTab::Mnemonic, sub, None);
        assert_eq!(value(&h, CliTab::Mnemonic, sub, "--scheme"), "", "{sub}");
        let unset = if sub == "convert" { "(choose)" } else { "(none)" };
        assert_eq!(shown(&h, "--scheme"), unset, "{sub}");
        // Not greyed for the scheme: a path or a descriptor can stand in.
        assert!(!says(&h, "scheme first") && !says(&h, "made with first"), "{sub}");
    }
    let h = open(CliTab::Mnemonic, "export-wallet", None);
    assert_eq!(value(&h, CliTab::Mnemonic, "export-wallet", "--format"), "bitcoin-core");
}

/// A guard, not a red row: this list has the tool infer the network.
#[test]
fn a7_row5_address_of_xpub_still_infers_the_network() {
    let sub = "xpub-search-address-of-xpub";
    let h = open(CliTab::Mnemonic, sub, None);
    assert_eq!(value(&h, CliTab::Mnemonic, sub, "--network"), "");
    assert_eq!(shown(&h, "--network"), "(none)");
    assert!(!says(&h, ASK_NETWORK));
}

#[test]
fn a7_row6_the_presets_an_earlier_version_saved_are_dropped_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let d = |s: &str| FlagValue::Dropdown(s.into());
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    for (tab, sub) in FORMS {
        st.form_state_per_subcommand.insert(key(tab, sub), FormState::from_pairs(vec![("--network", d("mainnet"))]));
    }
    let mut add = |form: &str, pairs: Vec<(&str, FlagValue)>| {
        let f = st.form_state_per_subcommand.entry(form.to_string()).or_default();
        f.values.extend(pairs.into_iter().map(|(k, v)| (k.to_string(), v)));
    };
    add("mnemonic:bundle", vec![("--scheme", d("bip84"))]);
    add("mnemonic:verify-bundle", vec![("--scheme", d("bip44"))]);
    add("mnemonic:convert", vec![("--scheme", d("bip44"))]);
    add("mnemonic:export-wallet", vec![("--scheme", d("bip44")), ("--format", d("bitcoin-core"))]);
    // An old `--template` is the scheme.
    add("mnemonic:restore", vec![("--template", d("bip44")), ("--format", d("bitcoin-core"))]);
    // Values that were no preset stay.
    add("mk:vectors", vec![]);
    st.form_state_per_subcommand.insert(
        "mnemonic:kept".into(),
        FormState::from_pairs(vec![("--network", d("signet")), ("--scheme", d("bip86"))]),
    );
    st.form_state_per_subcommand
        .insert("ms:derive".into(), FormState::from_pairs(vec![("--network", d("testnet"))]));
    // An earlier version's file has no `presets_are_choices`.
    let mut json = serde_json::to_value(&st).unwrap();
    json.as_object_mut().unwrap().remove("presets_are_choices");
    std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();

    let mut back = persistence::load(&path).unwrap();
    let got = |st: &PersistedState, form: &str, flag: &str| {
        st.form_state_per_subcommand[form].dropdown_value(flag).map(str::to_string)
    };
    for (tab, sub) in FORMS {
        let k = key(tab, sub);
        if k != "ms:derive" {
            assert_eq!(got(&back, &k, "--network"), None, "{k}");
        }
    }
    for k in ["bundle", "verify-bundle", "convert", "export-wallet", "restore"] {
        assert_eq!(got(&back, &format!("mnemonic:{k}"), "--scheme"), None, "{k}");
    }
    assert_eq!(got(&back, "mnemonic:restore", "--format"), None);
    assert_eq!(got(&back, "mnemonic:export-wallet", "--format").as_deref(), Some("bitcoin-core"));
    assert_eq!(got(&back, "mnemonic:kept", "--network").as_deref(), Some("signet"));
    assert_eq!(got(&back, "mnemonic:kept", "--scheme").as_deref(), Some("bip86"));
    assert_eq!(got(&back, "ms:derive", "--network").as_deref(), Some("testnet"));

    // From now on a saved value is a choice.
    let form = back.form_state_per_subcommand.get_mut("mnemonic:bundle").unwrap();
    form.values.push(("--network".into(), d("mainnet")));
    form.values.push(("--scheme".into(), d("bip84")));
    persistence::save(&back, &path).unwrap();
    let written: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(written["presets_are_choices"], serde_json::json!(true));
    let again = persistence::load(&path).unwrap();
    assert_eq!(got(&again, "mnemonic:bundle", "--network").as_deref(), Some("mainnet"));
    assert_eq!(got(&again, "mnemonic:bundle", "--scheme").as_deref(), Some("bip84"));
}

#[test]
fn a7_row7_no_path_notice_without_a_network() {
    const DESC: &str = "wsh(andor(pkh(@0),after(12000000),pk(@1)))";
    for sub in ["bundle", "verify-bundle"] {
        let mut h = open(CliTab::Mnemonic, sub, None);
        set(&mut h, CliTab::Mnemonic, sub, "--descriptor", FlagValue::Text(DESC.into()));
        assert!(!says(&h, "m/48'"), "{sub}: no network, no path");
        choose(&mut h, "--network", "testnet");
        assert!(says(&h, "m/48'/1'/0'/2'"), "{sub}: the notice comes with the network");
    }
}

fn ran(exit: i32, stderr: &str, scheme: CodeScheme, show_stderr: bool) -> Window {
    let saved = PersistedState { show_stdout: true, show_stderr, ..Default::default() };
    let mut h = open(CliTab::Mnemonic, "restore", Some(saved));
    h.state_mut().set_last_run(RunResult {
        argv: vec!["mnemonic".into(), "restore".into()],
        mask: vec![false, false],
        exit_code: Some(exit),
        signal: None,
        exit_scheme: scheme,
        stdout: Vec::new(),
        stderr: stderr.as_bytes().to_vec(),
        notes: Vec::new(),
    });
    h.run();
    h
}

/// The colour the line `text` is drawn in.
fn colour_of(h: &Window, text: &str) -> Option<egui::Color32> {
    fn find(shape: &egui::Shape, text: &str) -> Option<egui::Color32> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => {
                Some(t.galley.job.sections[0].format.color)
            }
            egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, text)),
            _ => None,
        }
    }
    h.output().shapes.iter().find_map(|c| find(&c.shape, text))
}

#[test]
fn a7_row8_the_exit_line_does_not_claim_what_was_not_checked() {
    const DONE: &str = "exit: 0 — done";
    const PART: &str =
        "exit: 0 — done, but not everything was checked: read the UNVERIFIED line in stderr";
    const LINE: &str = "note: x\nUNVERIFIED: no --expect-fingerprint/--expect-xpub supplied; ...\n";
    let amber = egui::Color32::from_rgb(220, 165, 0);

    let h = ran(0, "", CodeScheme::Bits, true);
    assert!(h.query_by_label(DONE).is_some(), "plain exit 0");
    assert_ne!(colour_of(&h, DONE), Some(amber));
    assert!(h.query_by_label_contains("every check passed").is_none());

    for scheme in [CodeScheme::Bits, CodeScheme::Undecoded("why".into())] {
        // Stderr is shown even with "show stderr" off.
        let h = ran(0, LINE, scheme.clone(), false);
        assert!(h.query_by_label(PART).is_some(), "{scheme:?}");
        assert_eq!(colour_of(&h, PART), Some(amber), "{scheme:?}");
        assert!(h.query_by_label_contains("no --expect-fingerprint").is_some(), "{scheme:?}");
    }

    let h = ran(4, LINE, CodeScheme::Bits, false);
    assert!(h.query_by_label_contains("exit: 4").is_some());
    assert!(h.query_by_label_contains("not everything was checked").is_none());
    assert!(h.query_by_label_contains("no --expect-fingerprint").is_none());

    // The word must begin its line.
    let h = ran(0, "md: repair: UNVERIFIED: x\n", CodeScheme::Bits, false);
    assert!(h.query_by_label(DONE).is_some());
}

/// Lists whose first entry went to the tool unasked and changed its answer:
/// `(tab, form, flag, the earlier preset, another entry)`.
const UNPRESET: [(CliTab, &str, &str, &str, &str); 5] = [
    (CliTab::Mk, "address", "--address-type", "p2pkh", "p2tr"),
    (CliTab::Mnemonic, "convert", "--script-type", "p2wpkh", "p2tr"),
    (CliTab::Ms, "derive", "--origin-path", "bip44", "bip84"),
    (CliTab::Mnemonic, "import-wallet", "--format", "bitcoin-core", "bsms"),
    (CliTab::Me, "sysw-pack", "--as", "descriptor", "md1"),
];

/// A fresh form, with what makes `flag` live.
fn open_live(tab: CliTab, sub: &str) -> Window {
    let mut h = open(tab, sub, None);
    if sub == "convert" {
        set(&mut h, tab, sub, "--to", FlagValue::Dropdown("address".into()));
    }
    h
}

#[test]
fn a9_row1_these_lists_start_empty_and_send_nothing() {
    let mut wrong = Vec::new();
    for (tab, sub, flag, _, _) in UNPRESET {
        let h = open_live(tab, sub);
        let got = (value(&h, tab, sub, flag), shown(&h, flag), preview(&h).contains(flag));
        if got != (String::new(), "(none)".to_string(), false) {
            wrong.push(format!("{sub} {flag}: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a9_row2_a_chosen_entry_is_sent() {
    for (tab, sub, flag, preset, other) in UNPRESET {
        for pick in [preset, other] {
            let mut h = open_live(tab, sub);
            choose(&mut h, flag, pick);
            assert!(preview(&h).contains(&format!("{flag} {pick}")), "{sub}: {}", preview(&h));
        }
    }
}

#[test]
fn a9_row3_the_saved_presets_of_these_lists_are_dropped_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let got = |st: &PersistedState, tab, sub, flag: &str| {
        st.form_state_per_subcommand[&key(tab, sub)].dropdown_value(flag).map(str::to_string)
    };
    for old in [true, false] {
        for first in [true, false] {
            let mut st = PersistedState {
                schema_version: persistence::SCHEMA_VERSION,
                presets_are_choices: true,
                ..Default::default()
            };
            for (tab, sub, flag, preset, other) in UNPRESET {
                let v = FlagValue::Dropdown(if first { preset } else { other }.into());
                st.form_state_per_subcommand
                    .insert(key(tab, sub), FormState::from_pairs(vec![(flag, v)]));
            }
            let mut json = serde_json::to_value(&st).unwrap();
            if old {
                json.as_object_mut().unwrap().remove("presets_are_choices");
            }
            std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
            let back = persistence::load(&path).unwrap();
            for (tab, sub, flag, preset, other) in UNPRESET {
                let want = match (old, first) {
                    (true, true) => None,
                    (false, true) => Some(preset.to_string()),
                    (_, false) => Some(other.to_string()),
                };
                assert_eq!(got(&back, tab, sub, flag), want, "{sub} {flag} old={old}");
            }
        }
    }
}

/// Needs the released `mk` (`MK_BIN`): a bip84 key card, no type chosen.
#[test]
#[ignore = "requires the pinned MK_BIN binary"]
fn a9_row4_a_bip84_key_card_gives_its_bc1q_address() {
    let bin = std::env::var("MK_BIN")
        .ok()
        .filter(|p| !p.trim().is_empty())
        .expect("set MK_BIN to the pinned binary for this journey");
    // The published BIP-84 account key, m/84'/0'/0'.
    const CARD: &str = "mk1ppcuyppqpsqqqqqqqvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8q7nzlkkvysg7ngehf8zkta3x\n\
                        mk1ppcuypppd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6n0rssx00pznhu3txdl07w\n";
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.mk1");
    std::fs::write(&file, CARD).unwrap();
    let (tab, sub) = (CliTab::Mk, "address");
    let mut h = open(tab, sub, None);
    choose(&mut h, "--network", "mainnet");
    set(&mut h, tab, sub, "--in", FlagValue::Path(file.display().to_string()));
    let sch = &schema::mk::SCHEMA;
    let cmd = sch.subcommands.iter().find(|s| s.name == sub).unwrap();
    let mut plan = channels::plan(sch, cmd, &h.state().form_state["mk:address"], &|_: &str| None, "linux")
        .unwrap_or_else(|r| panic!("plan refused: {}", r.code));
    plan.argv[0] = bin;
    let r = mnemonic_gui::runner::run_plan(&plan).expect("runner");
    assert_eq!(r.exit_code, Some(0), "{}", String::from_utf8_lossy(&r.stderr));
    let out = String::from_utf8_lossy(&r.stdout);
    assert!(out.contains("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"), "{out}");
}

#[test]
fn a9_row5_bundle_from_an_import_envelope_asks_for_no_scheme() {
    let (tab, sub) = (CliTab::Mnemonic, "bundle");
    for chosen_before in [false, true] {
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "testnet");
        if chosen_before {
            choose(&mut h, "--scheme", "bip84");
        }
        set(&mut h, tab, sub, "--import-json", FlagValue::Path("/tmp/envelope.json".into()));
        assert!(!says(&h, ASK_BUNDLE), "chosen_before={chosen_before}");
        assert!(!run_disabled(&h), "chosen_before={chosen_before}");
        assert!(!preview(&h).contains("--scheme"), "{}", preview(&h));
        for b in COPIES {
            assert!(!disabled(&h, b), "{b}");
        }
    }
}

/// Script types that `md` refuses to guess and a preset answered with taproot:
/// `(form, flag, the earlier preset, another entry, what Run asks for)`.
const SCRIPT_TYPE: [(&str, &str, &str, &str, &str); 3] = [
    ("compose", "--wrapper", "tr", "wsh", "Choose the script wrapper first."),
    ("compile", "--context", "tap", "segwitv0", "Choose the script context first."),
    ("encode", "--context", "tap", "segwitv0", "Choose the script context first."),
];

/// A fresh md form, with what makes `flag` live.
fn open_script_type(sub: &str) -> Window {
    let mut h = open(CliTab::Md, sub, None);
    if sub == "encode" {
        choose(&mut h, "--network", "signet");
        set(&mut h, CliTab::Md, sub, "--from-policy", FlagValue::Text("pk(@0)".into()));
    }
    h
}

#[test]
fn a11_row1_md_asks_for_the_script_type_and_never_answers_taproot() {
    for (sub, flag, preset, other, ask) in SCRIPT_TYPE {
        let h = open_script_type(sub);
        assert_eq!(value(&h, CliTab::Md, sub, flag), "", "{sub}");
        assert_eq!(shown(&h, flag), "(choose)", "{sub}");
        assert!(!preview(&h).contains(flag), "{sub}: {}", preview(&h));
        assert!(run_disabled(&h) && says(&h, ask), "{sub}");
        for b in COPIES {
            assert!(disabled(&h, b), "{sub}: {b}");
        }
        for pick in [preset, other] {
            let mut h = open_script_type(sub);
            choose(&mut h, flag, pick);
            assert!(preview(&h).contains(&format!("{flag} {pick}")), "{sub}: {}", preview(&h));
            assert!(!run_disabled(&h) && !says(&h, ask), "{sub}");
        }
    }
    // `md encode` from a template takes no context.
    let mut h = open(CliTab::Md, "encode", None);
    choose(&mut h, "--network", "signet");
    assert!(!run_disabled(&h) && !says(&h, SCRIPT_TYPE[2].4));
}

#[test]
fn a11_row2_the_saved_taproot_presets_are_dropped_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    for (sub, flag, preset, other, _) in SCRIPT_TYPE {
        for (old, saved, want) in [
            (true, preset, None),
            (true, other, Some(other)),
            (false, preset, Some(preset)),
        ] {
            let mut st = PersistedState {
                schema_version: persistence::SCHEMA_VERSION,
                presets_are_choices: true,
                ..Default::default()
            };
            st.form_state_per_subcommand.insert(
                key(CliTab::Md, sub),
                FormState::from_pairs(vec![(flag, FlagValue::Dropdown(saved.into()))]),
            );
            let mut json = serde_json::to_value(&st).unwrap();
            if old {
                json.as_object_mut().unwrap().remove("presets_are_choices");
            }
            std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
            let back = persistence::load(&path).unwrap();
            let got = back.form_state_per_subcommand[&key(CliTab::Md, sub)].dropdown_value(flag);
            assert_eq!(got, want, "{sub} {flag} {saved} old={old}");
        }
    }
}

/// The tool refuses `--descriptor-file` with a scheme (and, on bundle, with a
/// threshold or path family), and a chosen scheme cannot be unchosen.
#[test]
fn a11_row3_a_descriptor_file_replaces_a_scheme_chosen_before() {
    let tab = CliTab::Mnemonic;
    for sub in ["bundle", "verify-bundle"] {
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "signet");
        choose(&mut h, "--scheme", "wsh-sortedmulti");
        choose(&mut h, "--multisig-path-family", "bip87");
        set(&mut h, tab, sub, "--threshold", FlagValue::Number(2));
        set(&mut h, tab, sub, "--descriptor-file", FlagValue::Path("/tmp/d.txt".into()));
        let cmd = preview(&h);
        assert!(cmd.contains("--descriptor-file /tmp/d.txt"), "{cmd}");
        for flag in ["--scheme", "--threshold", "--multisig-path-family"] {
            assert!(!cmd.contains(flag), "{sub} {flag}: {cmd}");
        }
        assert!(!run_disabled(&h), "{sub}");
    }
}

/// The holder's threshold is never lowered to the number of slot rows: a 3
/// entered before the slots were added became 1, a 1-of-3 wallet, and one row
/// taken out and put back made 3-of-3 into 2-of-3.
#[test]
fn a11_row4_the_threshold_stays_what_the_holder_entered() {
    const FEW: &str = "More signatures than keys: add the missing keys or lower the threshold.";
    let tab = CliTab::Mnemonic;
    for sub in MULTI_FORMS {
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "signet");
        choose(&mut h, "--scheme", "wsh-sortedmulti");
        set(&mut h, tab, sub, "--threshold", FlagValue::Number(3));
        assert!(preview(&h).contains("--threshold 3"), "{sub}: {}", preview(&h));
        assert!(says(&h, FEW), "{sub}");
        three_slots(&mut h, sub, SlotSubkey::Xpub, KEYS);
        assert!(preview(&h).contains("--threshold 3"), "{sub}: {}", preview(&h));
        assert!(!says(&h, FEW), "{sub}");
        let row = h.state_mut().form_state.get_mut(&key(tab, sub)).unwrap().slots.rows.pop();
        h.run();
        let form = h.state_mut().form_state.get_mut(&key(tab, sub)).unwrap();
        form.slots.rows.extend(row);
        h.run();
        assert!(preview(&h).contains("--threshold 3"), "{sub}: {}", preview(&h));
    }
}

/// The same with the mouse and keyboard: "Set", then 3 typed into the number
/// while `bundle` holds its one starting row.
#[test]
fn a11_row5_a_typed_threshold_is_kept_with_one_slot_row() {
    let mut h = open(CliTab::Mnemonic, "bundle", None);
    choose(&mut h, "--network", "signet");
    choose(&mut h, "--scheme", "wsh-sortedmulti");
    let y = h.query_all_by_label_contains("--threshold").next().unwrap().raw_bounds().unwrap().y0;
    h.query_all_by_label("Set")
        .min_by_key(|n| (n.raw_bounds().unwrap().y0 - y).abs() as i64)
        .unwrap()
        .click();
    h.run();
    assert!(preview(&h).contains("--threshold 1"), "{}", preview(&h));
    let near = |h: &Window| {
        h.query_all_by_role(Role::SpinButton)
            .min_by_key(|n| (n.raw_bounds().unwrap().y0 - y).abs() as i64)
            .unwrap()
            .click()
    };
    near(&h);
    h.run();
    h.input_mut().events.push(egui::Event::Text("3".into()));
    h.run();
    h.press_key(egui::Key::Enter);
    h.run();
    assert!(preview(&h).contains("--threshold 3"), "{}", preview(&h));
}

/// A threshold of 1 over several keys is named: "Set" puts 1 there and turns
/// Run on. Not on verify-bundle, which checks a wallet that is already made.
#[test]
fn a11_row6_a_threshold_of_1_over_two_keys_says_any_one_can_spend() {
    const ANY: &str = "Any one of these keys alone can spend.";
    let tab = CliTab::Mnemonic;
    let row = |index: u8, subkey, value: &str| SlotRow { index, subkey, value: value.into() };
    let slots = |h: &mut Window, sub: &str, rows: Vec<SlotRow>| {
        h.state_mut().form_state.get_mut(&key(tab, sub)).unwrap().slots = SlotState { rows };
        h.run();
    };
    let one = || vec![row(0, SlotSubkey::Xpub, KEYS[0])];
    let two = || vec![row(0, SlotSubkey::Xpub, KEYS[0]), row(1, SlotSubkey::Xpub, KEYS[1])];
    for sub in MULTI_FORMS {
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "signet");
        choose(&mut h, "--scheme", "wsh-sortedmulti");
        set(&mut h, tab, sub, "--threshold", FlagValue::Number(1));
        slots(&mut h, sub, two());
        assert_eq!(says(&h, ANY), sub != "verify-bundle", "{sub}: 1 of 2");
        set(&mut h, tab, sub, "--threshold", FlagValue::Number(2));
        assert!(!says(&h, ANY), "{sub}: 2 of 2");
        set(&mut h, tab, sub, "--threshold", FlagValue::Number(1));
        slots(&mut h, sub, one());
        assert!(!says(&h, ANY), "{sub}: one key");
        // Two rows of one key are still one key.
        let mut rows = one();
        rows.push(row(0, SlotSubkey::Fingerprint, "73c5da0a"));
        slots(&mut h, sub, rows);
        assert!(!says(&h, ANY), "{sub}: one key in two rows");
        // A greyed threshold is not sent, so it says nothing.
        if sub != "verify-bundle" {
            slots(&mut h, sub, two());
            assert!(says(&h, ANY), "{sub}");
            set(&mut h, tab, sub, "--descriptor-file", FlagValue::Path("/tmp/d.txt".into()));
            if !preview(&h).contains("--threshold") {
                assert!(!says(&h, ANY), "{sub}: greyed");
            }
        }
    }
}

/// Needs the released `mnemonic` (`MNEMONIC_BIN`): a7_row9 is the walk a holder
/// takes to check a bip84 testnet bundle.
#[test]
#[ignore = "requires the pinned MNEMONIC_BIN binary"]
fn a7_row9_a_bip84_testnet_bundle_checked_with_bip84_is_ok() {
    let bin = std::env::var("MNEMONIC_BIN")
        .ok()
        .filter(|p| !p.trim().is_empty())
        .expect("set MNEMONIC_BIN to the pinned binary for this journey");
    const PHRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let slot = format!("@0.phrase={PHRASE}");
    let made = Command::new(&bin)
        .args(["bundle", "--allow-argv-secret", "--network", "testnet", "--scheme", "bip84"])
        .args(["--slot", &slot, "--json", "--no-engraving-card"])
        .output()
        .unwrap();
    assert!(made.status.success(), "bundle: {:?}", made.status.code());
    let json: serde_json::Value = serde_json::from_slice(&made.stdout).unwrap();

    let sub = "verify-bundle";
    let mut h = open(CliTab::Mnemonic, sub, None);
    choose(&mut h, "--network", "testnet");
    assert!(says(&h, ASK_VERIFY));
    assert!(run_disabled(&h));
    choose(&mut h, "--scheme", "bip84");
    assert!(!says(&h, ASK_VERIFY) && !says(&h, ASK_NETWORK));
    let form = h.state_mut().form_state.get_mut("mnemonic:verify-bundle").unwrap();
    form.values.retain(|(k, _)| k != "--mk1" && k != "--md1");
    for (flag, field) in [("--mk1", "mk1"), ("--md1", "md1")] {
        for card in json[field].as_array().unwrap() {
            form.values.push((flag.into(), FlagValue::Text(card.as_str().unwrap().into())));
        }
    }
    form.slots = SlotState {
        rows: vec![SlotRow { index: 0, subkey: SlotSubkey::Phrase, value: PHRASE.into() }],
    };
    form.secret_widgets.insert(
        "--ms1".into(),
        vec![mnemonic_gui::form::secret_model::SecretLineEdit::from_text(
            json["ms1"][0].as_str().unwrap(),
        )],
    );
    h.run();
    assert!(!run_disabled(&h), "{}", preview(&h));

    let sch = &schema::mnemonic::SCHEMA;
    let cmd = sch.subcommands.iter().find(|s| s.name == sub).unwrap();
    let mut plan = channels::plan(sch, cmd, &h.state().form_state["mnemonic:verify-bundle"], &|_: &str| None, "linux")
        .unwrap_or_else(|r| panic!("plan refused: {}", r.code));
    plan.argv[0] = bin;
    let r = mnemonic_gui::runner::run_plan(&plan).expect("runner");
    assert_eq!(r.exit_code, Some(0));
    assert!(String::from_utf8_lossy(&r.stdout).lines().any(|l| l == "result: ok"));
}

const FAMILY: &str = "--multisig-path-family";
const MULTI_FORMS: [&str; 3] = ["bundle", "verify-bundle", "export-wallet"];
const ASK_FAMILY: &str = "Choose the multisig path family first.";
const ASK_FAMILY_VERIFY: &str = "Choose the multisig path family the bundle was made with first.";
const ASK_THRESHOLD: &str = "Enter the number of signatures the wallet needs (threshold) first.";

fn three_slots(h: &mut Window, sub: &str, subkey: SlotSubkey, values: [&str; 3]) {
    let form = h.state_mut().form_state.get_mut(&key(CliTab::Mnemonic, sub)).unwrap();
    form.slots = SlotState {
        rows: values
            .iter()
            .enumerate()
            .map(|(i, v)| SlotRow { index: i as u8, subkey, value: (*v).into() })
            .collect(),
    };
    h.run();
}

/// Public keys of the published test words, m/87'/1'/0'.
const KEYS: [&str; 3] = [
    "tpubDCChhoz5Qdrkn7Z7KXawq6Ad6r3A4MUkCoVTqeWxfTkA6bHNJ3CHUEtALQdkNeixNz4446PcAmw4WKcj3mV2vb29H7sg9EPzbyCU1y2merw",
    "tpubDC2ji5AZnYmXs3g3QeA5UEuN5na7z1z96GRRrRhtwKyxUGrtjgoHXNvzsjZ4AMNs91x92jQN4qhFUwZWNfvteyHMuXsma8D6dFmoe7im9kN",
    "tpubDC44ZFebbFm5ZXnG5Xt8k9PpdSZXUQ4HyuU8e8u5zfutYuu8EW4MLKS54EFTfGYgeqt7P2jEEd1iCF5kSPi7Xrj6EZcsStCcAjPy97DSiLb",
];

/// A multisig form on testnet with three slot rows.
fn open_multisig(sub: &str) -> Window {
    let mut h = open(CliTab::Mnemonic, sub, None);
    choose(&mut h, "--network", "testnet");
    choose(&mut h, "--scheme", "wsh-sortedmulti");
    three_slots(&mut h, sub, SlotSubkey::Xpub, KEYS);
    h
}

fn has(h: &Window, sub: &str, flag: &str) -> bool {
    h.state().form_state[&key(CliTab::Mnemonic, sub)].has_value(flag)
}

#[test]
fn a10_row1_a_multisig_scheme_seeds_nothing_and_run_waits() {
    for sub in MULTI_FORMS {
        let tab = CliTab::Mnemonic;
        let mut h = open_multisig(sub);
        assert_eq!(value(&h, tab, sub, FAMILY), "", "{sub}");
        assert_eq!(shown(&h, FAMILY), "(choose)", "{sub}");
        assert!(!has(&h, sub, "--threshold"), "{sub}");
        let p = preview(&h);
        assert!(!p.contains(FAMILY) && !p.contains("--threshold"), "{p}");
        let ask = if sub == "verify-bundle" { ASK_FAMILY_VERIFY } else { ASK_FAMILY };
        assert!(says(&h, ask), "{sub}");
        assert!(!says(&h, "(threshold) first."), "{sub}: the path family is asked first");
        assert!(run_disabled(&h), "{sub}");
        for b in COPIES {
            assert!(disabled(&h, b), "{sub}: {b}");
        }
        choose(&mut h, FAMILY, "bip87");
        assert!(!says(&h, ask), "{sub}");
        // The tool refuses `verify-bundle` by name without a threshold.
        let waits = sub != "verify-bundle";
        assert_eq!(says(&h, ASK_THRESHOLD), waits, "{sub}");
        assert!(!says(&h, "the bundle was made with (threshold)"), "{sub}");
        assert_eq!(run_disabled(&h), waits, "{sub}");
        for b in COPIES {
            assert_eq!(disabled(&h, b), waits, "{sub}: {b}");
        }
    }
}

#[test]
fn a10_row2_a_chosen_path_family_and_threshold_are_sent() {
    for sub in MULTI_FORMS {
        for family in ["bip48", "bip87"] {
            let mut h = open_multisig(sub);
            choose(&mut h, FAMILY, family);
            set(&mut h, CliTab::Mnemonic, sub, "--threshold", FlagValue::Number(2));
            let p = preview(&h);
            assert!(p.contains(&format!("{FAMILY} {family}")), "{sub}: {p}");
            assert!(p.contains("--threshold 2"), "{sub}: {p}");
            assert!(!run_disabled(&h), "{sub}");
        }
    }
}

#[test]
fn a10_row3_a_single_key_scheme_a_descriptor_and_an_envelope_ask_neither() {
    let quiet = |h: &Window, what: &str| {
        assert!(!says(h, "multisig path family") && !says(h, "(threshold) first."), "{what}");
        let p = preview(h);
        assert!(!p.contains(FAMILY) && !p.contains("--threshold"), "{what}: {p}");
    };
    let tab = CliTab::Mnemonic;
    for sub in MULTI_FORMS {
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "testnet");
        choose(&mut h, "--scheme", "bip84");
        assert!(!has(&h, sub, "--threshold"), "{sub}");
        quiet(&h, sub);
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "testnet");
        set(
            &mut h,
            tab,
            sub,
            "--descriptor",
            FlagValue::Text("wpkh(@0)".into()),
        );
        quiet(&h, sub);
        let mut h = open_multisig(sub);
        choose(&mut h, FAMILY, "bip48");
        assert!(preview(&h).contains("--multisig-path-family bip48"));
        set(
            &mut h,
            tab,
            sub,
            "--descriptor",
            FlagValue::Text("wpkh(@0)".into()),
        );
        quiet(&h, sub);
    }
    let mut h = open_multisig("bundle");
    set(&mut h, tab, "bundle", "--import-json", FlagValue::Path("/tmp/envelope.json".into()));
    quiet(&h, "import-json");
    assert!(!run_disabled(&h));
}

#[test]
fn a10_row4_the_saved_seeds_of_path_family_and_threshold_are_dropped_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    for old in [true, false] {
        for seeded in [true, false] {
            let (family, k) = if seeded { ("bip48", 2) } else { ("bip87", 3) };
            let mut st = PersistedState {
                schema_version: persistence::SCHEMA_VERSION,
                presets_are_choices: true,
                ..Default::default()
            };
            for sub in MULTI_FORMS {
                st.form_state_per_subcommand.insert(
                    key(CliTab::Mnemonic, sub),
                    FormState::from_pairs(vec![
                        (FAMILY, FlagValue::Dropdown(family.into())),
                        ("--threshold", FlagValue::Number(k)),
                    ]),
                );
            }
            let mut json = serde_json::to_value(&st).unwrap();
            if old {
                json.as_object_mut().unwrap().remove("presets_are_choices");
            }
            std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
            let back = persistence::load(&path).unwrap();
            for sub in MULTI_FORMS {
                let form = &back.form_state_per_subcommand[&key(CliTab::Mnemonic, sub)];
                let kept = !(old && seeded);
                assert_eq!(
                    form.dropdown_value(FAMILY),
                    kept.then_some(family),
                    "{sub} old={old} {family}"
                );
                assert_eq!(form.has_value("--threshold"), kept, "{sub} old={old} {k}");
            }
        }
    }
}

#[test]
fn a10_row5_the_path_family_help_says_it_changes_the_wallet() {
    const SENTENCE: &str = "The path family decides which keys the wallet uses: bip48 and bip87 \
                            give different wallets from the same seeds.";
    for (sub, want) in [("bundle", true), ("verify-bundle", true), ("export-wallet", false)] {
        let s = schema::mnemonic::SCHEMA.subcommands.iter().find(|s| s.name == sub).unwrap();
        let f = s.flags.iter().find(|f| f.name == FAMILY).unwrap();
        assert_eq!(f.help.contains(SENTENCE), want, "{sub}: {}", f.help);
        assert!(!f.help.contains("default"), "{sub}: {}", f.help);
    }
}

/// Run what the form would run, with the released tool.
fn run_form(h: &Window, sub: &str, bin: &str) -> RunResult {
    let sch = &schema::mnemonic::SCHEMA;
    let cmd = sch.subcommands.iter().find(|s| s.name == sub).unwrap();
    let form = &h.state().form_state[&key(CliTab::Mnemonic, sub)];
    let mut plan = channels::plan(sch, cmd, form, &|_: &str| None, "linux")
        .unwrap_or_else(|r| panic!("plan refused: {}", r.code));
    plan.argv[0] = bin.to_string();
    mnemonic_gui::runner::run_plan(&plan).expect("runner")
}

/// Needs the released `mnemonic` (`MNEMONIC_BIN`): a 2-of-3 bundle of each path
/// family, made on the Bundle form and checked on the Verify bundle form.
#[test]
#[ignore = "requires the pinned MNEMONIC_BIN binary"]
fn a10_row6_a_2_of_3_bundle_of_each_path_family_is_ok() {
    let bin = std::env::var("MNEMONIC_BIN")
        .ok()
        .filter(|p| !p.trim().is_empty())
        .expect("set MNEMONIC_BIN to the pinned binary for this journey");
    // Published BIP-39 test words.
    const PHRASES: [&str; 3] = [
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
        "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
        "legal winner thank year wave sausage worth useful legal winner thank yellow",
    ];
    let tab = CliTab::Mnemonic;
    let fill = |sub: &str, family: &str| {
        let mut h = open(tab, sub, None);
        choose(&mut h, "--network", "testnet");
        choose(&mut h, "--scheme", "wsh-sortedmulti");
        three_slots(&mut h, sub, SlotSubkey::Phrase, PHRASES);
        choose(&mut h, FAMILY, family);
        set(&mut h, tab, sub, "--threshold", FlagValue::Number(2));
        h
    };
    for (family, origin) in [("bip87", "m/87'/1'/0'"), ("bip48", "m/48'/1'/0'/2'")] {
        let mut h = fill("bundle", family);
        set(&mut h, tab, "bundle", "--json", FlagValue::Boolean(true));
        set(&mut h, tab, "bundle", "--no-engraving-card", FlagValue::Boolean(true));
        assert!(!run_disabled(&h), "{}", preview(&h));
        let made = run_form(&h, "bundle", &bin);
        assert_eq!(made.exit_code, Some(0), "{}", String::from_utf8_lossy(&made.stderr));
        let json: serde_json::Value = serde_json::from_slice(&made.stdout).unwrap();
        assert_eq!(json["multisig"]["cosigners"][0]["origin_path"], origin);

        let mut h = fill("verify-bundle", family);
        let form = h.state_mut().form_state.get_mut("mnemonic:verify-bundle").unwrap();
        form.values.retain(|(k, _)| k != "--mk1" && k != "--md1");
        let strings = |v: &serde_json::Value| -> Vec<String> {
            v.as_array()
                .unwrap()
                .iter()
                .flat_map(|x| match x.as_array() {
                    Some(a) => a.clone(),
                    None => vec![x.clone()],
                })
                .map(|x| x.as_str().unwrap().to_string())
                .collect()
        };
        for (flag, field) in [("--mk1", "mk1"), ("--md1", "md1")] {
            for card in strings(&json[field]) {
                form.values.push((flag.into(), FlagValue::Text(card)));
            }
        }
        form.secret_widgets.insert(
            "--ms1".into(),
            strings(&json["ms1"])
                .iter()
                .map(|s| mnemonic_gui::form::secret_model::SecretLineEdit::from_text(s))
                .collect(),
        );
        h.run();
        assert!(!run_disabled(&h), "{}", preview(&h));
        let r = run_form(&h, "verify-bundle", &bin);
        let out = String::from_utf8_lossy(&r.stdout);
        assert!(
            r.exit_code == Some(0) && out.lines().any(|l| l == "result: ok"),
            "{family}: {out}{}",
            String::from_utf8_lossy(&r.stderr)
        );
    }
}

#[test]
fn threshold_warning_counts_slot_indices_not_rows() {
    let sub = "bundle";
    let mut h = open_multisig(sub);
    let tab = CliTab::Mnemonic;
    let mut rows = Vec::new();
    for (index, xpub) in KEYS.iter().take(2).enumerate() {
        rows.push(SlotRow {
            index: index as u8,
            subkey: SlotSubkey::Xpub,
            value: xpub.to_string(),
        });
        rows.push(SlotRow {
            index: index as u8,
            subkey: SlotSubkey::Fingerprint,
            value: "73c5da0a".into(),
        });
    }
    h.state_mut()
        .form_state
        .get_mut(&key(tab, sub))
        .unwrap()
        .slots = SlotState { rows };
    set(&mut h, tab, sub, "--threshold", FlagValue::Number(3));
    assert!(says(&h, "More signatures than keys"));
    assert!(preview(&h).contains("--threshold 3"));
    set(&mut h, tab, sub, "--threshold", FlagValue::Number(2));
    assert!(!says(&h, "More signatures than keys"));
}

#[test]
fn window_wait_note_tracks_the_offline_switch() {
    use mnemonic_gui::run_note::WAIT_NOTE;
    let mut h = open(CliTab::Mt, "decode", None);
    assert!(says(&h, WAIT_NOTE));
    set(
        &mut h,
        CliTab::Mt,
        "decode",
        "--offline",
        FlagValue::Boolean(true),
    );
    assert!(!says(&h, WAIT_NOTE));
}
