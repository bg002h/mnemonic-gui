//! Brian 2026-11-30 (binding): md 0.22.1's `--allow-invalid-miniscript` on
//! `md address` and `md descriptor` is a checkbox behind a confirm dialog
//! naming the risk (architect-gui-miniscript-checkbox-1130).
//!
//! - A1: mirrored on exactly `address` and `descriptor`, Boolean, last.
//! - A2..A6: ticking opens the dialog; only "Allow invalid miniscript" sets
//!   the box; Cancel, Escape, Enter (Cancel is the default) and the backdrop
//!   leave it unchecked and unsent; unticking needs no dialog.
//! - A7: the dialog text names md's risk.
//! - A8/A9: never persisted (save and load).
//! - A10: Run clears it on the form it ran from.
//! - A11: md's warning shows even with "show stderr" off.

use std::path::PathBuf;

use egui::Key;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::widget;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence;
use mnemonic_gui::schema::{self, FlagKind, FlagSchema, FlagValue, FormState, SubcommandSchema};

const FLAG: &str = "--allow-invalid-miniscript";
const TITLE: &str = "Allow invalid miniscript?";
const ALLOW: &str = "Allow invalid miniscript";
const CANCEL: &str = "Cancel";
const RISK: &str = "Funds sent to such a wallet may be UNSPENDABLE, or spendable WITHOUT A \
                    SIGNATURE by anyone.";

fn sub(name: &str) -> &'static SubcommandSchema {
    schema::md::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap()
}

fn flag(sub_name: &str) -> &'static FlagSchema {
    sub(sub_name)
        .flags
        .iter()
        .find(|f| f.name == FLAG)
        .expect("flag mirrored")
}

fn harness(sub_name: &'static str, st: FormState) -> Harness<'static, FormState> {
    let f = flag(sub_name);
    Harness::builder()
        .with_size(egui::Vec2::new(900.0, 700.0))
        .build_ui_state(
            move |ui, state: &mut FormState| {
                widget::render_with_dispatch(ui, CliTab::Md, sub_name, f, state, &[]);
            },
            st,
        )
}

fn emitted(sub_name: &str, st: &FormState) -> bool {
    assemble_argv(&schema::md::SCHEMA, sub(sub_name), st)
        .iter()
        .any(|t| t == FLAG)
}

fn checked(st: &FormState) -> bool {
    st.values
        .iter()
        .any(|(k, v)| k == FLAG && matches!(v, FlagValue::Boolean(true)))
}

fn dialog_open<S>(h: &Harness<'static, S>) -> bool {
    h.query_by_label(TITLE).is_some()
}

fn tick(h: &mut Harness<'static, FormState>) {
    h.get_by_label(FLAG).click();
    h.run();
}

#[test]
fn a1_mirrored_on_exactly_address_and_descriptor() {
    let mut declaring = Vec::new();
    for s in schema::md::SCHEMA.subcommands {
        if let Some(i) = s.flags.iter().position(|f| f.name == FLAG) {
            let f = &s.flags[i];
            assert!(matches!(f.kind, FlagKind::Boolean), "{}", s.name);
            assert!(!f.secret && !f.required && !f.repeating && !f.global);
            assert!(f.default_value.is_none(), "{}: default unchecked", s.name);
            // The GUI-managed coin-type override and the box on ties stand below it in md --help.
            assert_eq!(s.flags[i + 1].name, "--accept-coin-type-mismatch", "{}", s.name);
            assert_eq!(s.flags[i + 2].name, "--accept-tie-mismatch", "{}", s.name);
            assert_eq!(i + 3, s.flags.len(), "{}: last, as md --help lists it", s.name);
            assert_eq!(s.flags[i - 1].name, "--experimental", "{}", s.name);
            declaring.push(s.name);
        }
    }
    assert_eq!(declaring, ["address", "descriptor"]);
}

#[test]
fn a2_ticking_opens_the_dialog_and_leaves_the_box_unchecked() {
    for s in ["address", "descriptor"] {
        let mut h = harness(s, FormState::default());
        h.run();
        assert!(!dialog_open(&h), "{s}: no dialog before the tick");
        tick(&mut h);
        assert!(dialog_open(&h), "{s}: ticking opens the dialog");
        assert!(!checked(h.state()) && !emitted(s, h.state()), "{s}: not yet");
    }
}

#[test]
fn a3_only_allow_sets_and_emits_it() {
    for s in ["address", "descriptor"] {
        let mut h = harness(s, FormState::default());
        h.run();
        tick(&mut h);
        h.get_by_label(ALLOW).click();
        h.run();
        assert!(!dialog_open(&h), "{s}: dialog closes");
        assert!(checked(h.state()) && emitted(s, h.state()), "{s}");
    }
}

#[test]
fn a4_cancel_escape_and_enter_leave_it_unchecked_and_unsent() {
    for s in ["address", "descriptor"] {
        for how in ["cancel", "escape", "enter"] {
            let mut h = harness(s, FormState::default());
            h.run();
            tick(&mut h);
            match how {
                "cancel" => h.get_by_label(CANCEL).click(),
                "escape" => h.press_key(Key::Escape),
                _ => h.press_key(Key::Enter),
            }
            h.run();
            assert!(!dialog_open(&h), "{s}/{how}: dialog closes");
            assert!(!checked(h.state()) && !emitted(s, h.state()), "{s}/{how}");
        }
    }
}

#[test]
fn a5_cancel_then_tick_again_reopens_the_dialog() {
    let mut h = harness("address", FormState::default());
    h.run();
    tick(&mut h);
    h.get_by_label(CANCEL).click();
    h.run();
    tick(&mut h);
    assert!(dialog_open(&h));
    assert!(!checked(h.state()));
}

#[test]
fn a6_unticking_needs_no_dialog() {
    let st = FormState::from_pairs(vec![(FLAG, FlagValue::Boolean(true))]);
    let mut h = harness("descriptor", st);
    h.run();
    tick(&mut h);
    assert!(!dialog_open(&h));
    assert!(!checked(h.state()) && !emitted("descriptor", h.state()));
}

#[test]
fn a7_the_dialog_names_mds_risk() {
    let mut h = harness("address", FormState::default());
    h.run();
    tick(&mut h);
    let all: Vec<String> = h
        .query_all(egui_kittest::kittest::By::new())
        .filter_map(|n| n.label().or_else(|| n.value()))
        .collect();
    let all = all.join("\n");
    assert!(all.contains(RISK), "dialog text: {all}");
    assert!(all.contains("Do not fund it unless you have checked the script yourself."));
    assert!(all.contains("never saved"));
}

#[test]
fn a8_never_persisted_on_save() {
    let st = FormState::from_pairs(vec![
        (FLAG, FlagValue::Boolean(true)),
        ("--json", FlagValue::Boolean(true)),
    ]);
    let red = persistence::redact_for_persistence(&st);
    assert!(!red.values.iter().any(|(k, _)| k == FLAG), "{:?}", red.values);
    assert!(red.values.iter().any(|(k, _)| k == "--json"), "others kept");
}

#[test]
fn a9_never_restored_on_load() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut p = persistence::PersistedState {
        schema_version: persistence::SCHEMA_VERSION,
        ..Default::default()
    };
    for s in ["address", "descriptor"] {
        p.form_state_per_subcommand.insert(
            format!("md:{s}"),
            FormState::from_pairs(vec![(FLAG, FlagValue::Boolean(true))]),
        );
    }
    // A hand-edited file: write the JSON directly, bypassing save's redaction.
    std::fs::write(&path, serde_json::to_string(&p).unwrap()).unwrap();
    let back = persistence::load(&path).expect("loads");
    for (k, st) in &back.form_state_per_subcommand {
        assert!(!checked(st), "{k}: a saved tick must not come back");
    }
}

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/nonexistent-arch-1130/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Md,
    }
}

const CARD: [&str; 2] = [
    "md1ferkvqspqpm66zzqqvp6v623p2sg4z52329g4z52329g4z52329g4z52329g4z52329g4ze6y2gmx0r9xpr",
    "md1ferkvqs2329g4z52sqjdfdkdzdssxt9fh54wh8vsp2jdghv74kq2e9prxaxy2xnj2ng8vcrq7u7r9c0yhs2",
];

fn app(sub_name: &str, st: FormState) -> Harness<'static, MnemonicGuiApp> {
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
    app.app_state.active_tab = CliTab::Md;
    app.active_subcommand.insert(CliTab::Md, sub_name.to_string());
    app.form_state.insert(format!("md:{sub_name}"), st);
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

#[test]
fn a10_run_clears_it_on_the_form_it_ran_from() {
    for s in ["address", "descriptor"] {
        let mut st = FormState::from_pairs(vec![
            (FLAG, FlagValue::Boolean(true)),
            ("--network", FlagValue::Dropdown("mainnet".into())),
        ]);
        st.positionals = vec![CARD[0].to_string(), CARD[1].to_string()];
        let mut h = app(s, st);
        h.run();
        let key = format!("md:{s}");
        assert!(checked(&h.state().form_state[&key]), "{s}: precondition");
        h.get_by_label("Run").click();
        h.run();
        assert!(
            !checked(&h.state().form_state[&key]),
            "{s}: a Run that carried the flag clears the box"
        );
    }
}

#[test]
fn a11_mds_warning_shows_with_show_stderr_off() {
    let warning = "WARNING: --allow-invalid-miniscript: this policy is NOT valid miniscript.";
    let mut h = app("address", FormState::default());
    h.run();
    h.get_by_label("show stderr").click();
    h.run();
    let result = |argv: Vec<&str>| mnemonic_gui::runner::RunResult {
        argv: argv.into_iter().map(String::from).collect(),
        mask: Vec::new(),
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: b"bc1pexample\n".to_vec(),
        stderr: warning.as_bytes().to_vec(),
        notes: Vec::new(),
    };
    h.state_mut().last_run = Some(result(vec!["md", "address", FLAG, CARD[0], CARD[1]]));
    h.run();
    assert!(
        h.query_by_label_contains(warning).is_some(),
        "the override run's stderr shows although show stderr is off"
    );
    h.state_mut().last_run = Some(result(vec!["md", "address", CARD[0], CARD[1]]));
    h.run();
    assert!(
        h.query_by_label_contains(warning).is_none(),
        "show stderr off still hides an ordinary run's stderr"
    );
}
