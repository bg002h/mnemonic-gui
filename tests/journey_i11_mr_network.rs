//! Journey 2026-12-23 i11: the mr tab has no network until the holder chooses
//! one. The choice holds for every mr form, is saved, and always stands in the
//! command, `main` too.

use std::path::PathBuf;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::{self, PersistedState};
use mnemonic_gui::schema::{self, FlagValue, FormState};

const ASK: &str = "Choose the network this Refugium is on.";
const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";

type Window = Harness<'static, MnemonicGuiApp>;

fn app(sub: &str, saved: Option<PersistedState>) -> MnemonicGuiApp {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let state = AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Mr,
    };
    let mut app = MnemonicGuiApp::new_headless(state, saved, None);
    app.app_state.active_tab = CliTab::Mr;
    show(&mut app, sub);
    app
}

fn show(app: &mut MnemonicGuiApp, sub: &str) {
    app.active_subcommand.insert(CliTab::Mr, sub.to_string());
    let form = app.form_state.entry(format!("mr:{sub}")).or_default();
    if sub != "procedure" {
        form.positionals = vec![CARD.into()];
    }
}

fn window(app: MnemonicGuiApp) -> Window {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

/// Choose `net` in the open form's own list.
fn choose(h: &mut Window, net: &str) {
    // A list has no name of its own: it is the one on the row of its label.
    let row = h.query_all_by_label_contains("--network").next().expect("the label").raw_bounds().unwrap().y0;
    // A driven click leaves the list open, also into the next form.
    if h.query_by_label(net).is_none() {
        h.query_all_by_role(Role::ComboBox)
            .find(|n| (n.raw_bounds().unwrap().y0 - row).abs() < 12.0)
            .expect("the network list")
            .click();
        h.run();
    }
    h.query_all_by_label(net).last().unwrap().click();
    h.run();
}

fn network(h: &Window, sub: &str) -> String {
    h.state().form_state[&format!("mr:{sub}")].dropdown_value("--network").unwrap_or("").to_string()
}

fn preview(h: &Window) -> String {
    let n = h.get_by_label_contains("Preview: ");
    n.label().or(n.value()).unwrap()
}

#[test]
fn i11_no_form_starts_on_a_network_and_run_waits_for_the_choice() {
    for s in schema::mr::SCHEMA.subcommands {
        let h = window(app(s.name, None));
        assert_eq!(network(&h, s.name), "", "mr {}", s.name);
        assert!(!preview(&h).contains("--network"), "mr {}", s.name);
        // Measured on the pinned mr: these two print the same on any network.
        let same = ["procedure", "units"].contains(&s.name);
        assert_eq!(h.query_by_label_contains(ASK).is_none(), same, "mr {}", s.name);
        if !same {
            assert!(h.get_by_label("Run").is_disabled(), "mr {}", s.name);
        }
    }
}

#[test]
fn i11_one_choice_holds_for_every_mr_form_and_stands_in_the_command() {
    for net in ["signet", "main"] {
        let mut h = window(app("decode", None));
        choose(&mut h, net);
        assert_eq!(network(&h, "decode"), net);
        assert!(h.query_by_label_contains(ASK).is_none());
        assert!(!h.get_by_label("Run").is_disabled(), "{}", preview(&h));
        for s in schema::mr::SCHEMA.subcommands {
            show(h.state_mut(), s.name);
            h.run();
            assert_eq!(network(&h, s.name), net, "mr {}", s.name);
            assert!(preview(&h).contains(&format!("--network {net}")), "mr {}: {}", s.name, preview(&h));
        }
        // A new choice in another form replaces it everywhere.
        show(h.state_mut(), "verify");
        h.run();
        choose(&mut h, "regtest");
        show(h.state_mut(), "decode");
        h.run();
        assert_eq!(network(&h, "decode"), "regtest");
    }
}

#[test]
fn i11_the_choice_is_saved_and_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    st.mr_network = "signet".into();
    persistence::save(&st, &path).unwrap();
    let h = window(app("verify", Some(persistence::load(&path).unwrap())));
    assert_eq!(network(&h, "verify"), "signet");
    // The app writes the choice it was given.
    let mut a = MnemonicGuiApp::new_headless(h.state().app_state.clone(), None, Some(dir.path().join("new.json")));
    a.app_state.active_tab = CliTab::Mr;
    show(&mut a, "decode");
    let mut h = window(a);
    choose(&mut h, "testnet");
    eframe::App::on_exit(h.state_mut());
    let back = persistence::load(&dir.path().join("new.json")).unwrap();
    assert_eq!(back.mr_network, "testnet");
}

/// An earlier version saved its preset `main` in every form the holder opened:
/// that was no choice.
#[test]
fn i11_the_old_preset_is_no_choice() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    let form = FormState::from_pairs(vec![
        ("--network", FlagValue::Dropdown("main".into())),
        ("--json", FlagValue::Boolean(true)),
    ]);
    st.form_state_per_subcommand.insert("mr:decode".into(), form);
    let other = FormState::from_pairs(vec![("--network", FlagValue::Dropdown("signet".into()))]);
    st.form_state_per_subcommand.insert("mnemonic:addresses".into(), other);
    std::fs::write(&path, serde_json::to_vec(&st).unwrap()).unwrap();
    let back = persistence::load(&path).unwrap();
    assert_eq!(back.mr_network, "");
    assert_eq!(back.form_state_per_subcommand["mr:decode"].dropdown_value("--network"), None);
    assert!(back.form_state_per_subcommand["mr:decode"].has_value("--json"));
    assert_eq!(back.form_state_per_subcommand["mnemonic:addresses"].dropdown_value("--network"), Some("signet"));
    // A file with a name that is no network chooses nothing.
    st.mr_network = "main; rm".into();
    std::fs::write(&path, serde_json::to_vec(&st).unwrap()).unwrap();
    assert_eq!(persistence::load(&path).unwrap().mr_network, "");
}
