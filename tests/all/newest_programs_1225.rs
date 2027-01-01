//! What the forms take from the programs of 2026-12-25: mnemonic 0.115.0,
//! md 0.27.0, ms 0.28.0, mk 0.23.0, mt 0.6.0, me 0.17.0, mr 0.1.0-alpha.7.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::output_secrecy::{classify, WRITE_IT_DOWN_NOTE, WRITE_PHRASE_DOWN_NOTE};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::{self, PersistedState};
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState, Schema, SubcommandSchema};

fn sub(schema: &'static Schema, name: &str) -> &'static SubcommandSchema {
    schema.subcommands.iter().find(|s| s.name == name).unwrap()
}

/// Every form that can preserve a path or passphrase exactly.
/// Depending on the command, an unchecked passphrase is trimmed or refused.
const EXACT: &[(&Schema, &str, &str)] = &[
    (&schema::mnemonic::SCHEMA, "addresses", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "bundle", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "bundle", "--path-exact"),
    (&schema::mnemonic::SCHEMA, "convert", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "convert", "--path-exact"),
    (&schema::mnemonic::SCHEMA, "export-wallet", "--path-exact"),
    (&schema::mnemonic::SCHEMA, "derive-child", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "silent-payment", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "slip39-split", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "restore", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "slip39-combine", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "verify-bundle", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "verify-nonce", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "xpub-search-account-of-descriptor", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "xpub-search-address-of-seed", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "xpub-search-passphrase-of-xpub", "--passphrase-exact"),
    (&schema::mnemonic::SCHEMA, "xpub-search-path-of-xpub", "--passphrase-exact"),
    (&schema::mr::SCHEMA, "verify", "--passphrase-exact"),
    (&schema::mr::SCHEMA, "member", "--passphrase-exact"),
    (&schema::mr::SCHEMA, "address", "--passphrase-exact"),
    (&schema::mr::SCHEMA, "export", "--passphrase-exact"),
    (&schema::mk::SCHEMA, "encode", "--path-exact"),
    (&schema::ms::SCHEMA, "derive", "--passphrase-exact"),
    (&schema::me::SCHEMA, "sysw-pack", "--passphrase-exact"),
];

#[test]
fn an_exact_box_is_sent_when_ticked_and_never_otherwise() {
    let mut found = 0;
    for schema in [
        &schema::mnemonic::SCHEMA,
        &schema::md::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mk::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::mt::SCHEMA,
        &schema::me::SCHEMA,
    ] {
        for s in schema.subcommands {
            found += s.flags.iter().filter(|f| f.name.ends_with("-exact")).count();
        }
    }
    assert_eq!(found, EXACT.len(), "a form gained or lost a box");
    for &(schema, form, flag) in EXACT {
        let s = sub(schema, form);
        assert!(s.flags.iter().any(|f| f.name == flag && matches!(f.kind, FlagKind::Boolean)));
        assert!(!assemble_argv(schema, s, &FormState::default()).iter().any(|t| t == flag));
        for ticked in [false, true] {
            let st = FormState::from_pairs(vec![(flag, FlagValue::Boolean(ticked))]);
            let argv = assemble_argv(schema, s, &st);
            assert_eq!(argv.iter().filter(|t| *t == flag).count(), usize::from(ticked), "{form} {flag}");
        }
    }
}

/// The CLI decides whether to trim a passphrase. Even when the box is
/// clear, the GUI must send both spaces and keep the text off argv.
#[test]
fn exact_passphrase_uses_the_private_input_without_trimming() {
    for &(schema, form, flag) in EXACT {
        if schema.cli_name != "mnemonic" || flag != "--passphrase-exact" {
            continue;
        }
        for ticked in [false, true] {
            let mut st = FormState::from_pairs(vec![(flag, FlagValue::Boolean(ticked))]);
            st.secret_widgets
                .insert("--passphrase".into(), vec![SecretLineEdit::from_text(" padded ")]);
            let plan = mnemonic_gui::form::channels::plan(schema, sub(schema, form), &st, &|_| None, "linux")
                .unwrap_or_else(|_| panic!("no private input plan for {form}"));
            assert_eq!(plan.argv.iter().any(|t| t == flag), ticked, "{form}");
            assert!(!plan.argv.iter().any(|t| t.contains("padded")), "{form}");
            assert_eq!(plan.stdin.as_ref().map(|s| s.as_slice()), Some(&b" padded \r\n"[..]), "{form}");
        }
    }
}

/// The passphrase is not saved, and the next one or the next path was not
/// looked at: a box that came back ticked would let it through unseen.
#[test]
fn an_exact_box_is_not_kept_between_sessions() {
    for &(schema, form, flag) in EXACT {
        let key = format!("{}:{form}", schema.cli_name);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
        st.form_state_per_subcommand
            .insert(key.clone(), FormState::from_pairs(vec![(flag, FlagValue::Boolean(true))]));
        let kept = |path: &std::path::Path| {
            let loaded = persistence::load(path).expect("load");
            let form = loaded.form_state_per_subcommand.get(&key);
            form.is_some_and(|f| f.values.iter().any(|(k, _)| k == flag))
        };
        persistence::save(&st, &path).unwrap();
        assert!(!std::fs::read_to_string(&path).unwrap().contains(flag), "{key} {flag}: saved");
        assert!(!kept(&path), "{key} {flag}");
        // A file written some other way loads unticked too.
        std::fs::write(&path, serde_json::to_string(&st).unwrap()).unwrap();
        assert!(!kept(&path), "{key} {flag}: came back ticked");
    }
}

fn pane(tab: CliTab, form: &str, argv: &[&str], err: &str) -> Harness<'static, MnemonicGuiApp> {
    let f = || Detected::Found(PathBuf::from("/nonexistent-n1225/tool"));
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
    let mut app = MnemonicGuiApp::new_headless(state, Some(PersistedState::default()), None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, form.to_string());
    app.set_last_run(RunResult {
        argv: argv.iter().map(|a| a.to_string()).collect(),
        mask: vec![false; argv.len()],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: b"hash:00".to_vec(),
        stderr: err.as_bytes().to_vec(),
        notes: Vec::new(),
    });
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

/// `ms hashlock --random-phrase` shows the new phrase once, on stderr: with
/// "show stderr" off it would be lost, and it is a secret.
#[test]
fn a_new_hashlock_phrase_is_shown_masked_even_with_show_stderr_off() {
    let run = ["ms", "hashlock", "--kind", "sha256", "--random-phrase", "--out", "f"];
    let mut h = pane(CliTab::Ms, "hashlock", &run, "new phrase: NEEDLE");
    assert!(h.query_by_label_contains(WRITE_PHRASE_DOWN_NOTE).is_some(), "the note is missing");
    assert!(h.query_by_label_contains(WRITE_IT_DOWN_NOTE).is_none(), "it is no passphrase");
    assert!(h.query_by_label_contains("NEEDLE").is_none(), "in clear");
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.query_by_label_contains("NEEDLE").is_some(), "reveal shows it");

    let run = ["ms", "hashlock", "--kind", "sha256", "--random", "--out", "f"];
    let argv: Vec<String> = run.iter().map(|a| a.to_string()).collect();
    let o = classify(&argv);
    assert!(o.mask_stdout && o.mask_stderr && !o.force_stderr, "{o:?}");
}

#[test]
fn a_form_names_the_coldcard_choices_and_sends_them() {
    let s = sub(&schema::mnemonic::SCHEMA, "import-wallet");
    let flag = s.flags.iter().find(|f| f.name == "--select-descriptor").unwrap();
    for choice in ["active-receive", "active-change", "all", "bip44", "bip49", "bip84", "bip86"] {
        assert!(flag.help.contains(&format!("`{choice}`")), "{choice}");
    }
    let st = FormState::from_pairs(vec![("--select-descriptor", FlagValue::Text("bip84".into()))]);
    let argv = assemble_argv(&schema::mnemonic::SCHEMA, s, &st);
    assert!(argv.windows(2).any(|w| w == ["--select-descriptor", "bip84"]), "{argv:?}");
}

#[test]
fn mr_member_sends_the_window_of_a_spend() {
    let s = sub(&schema::mr::SCHEMA, "member");
    let st = FormState::from_pairs(vec![
        ("--for-spend", FlagValue::Boolean(true)),
        ("--next", FlagValue::Number(3)),
    ]);
    let argv = assemble_argv(&schema::mr::SCHEMA, s, &st);
    assert!(argv.windows(2).any(|w| w == ["--next", "3"]), "{argv:?}");
}

/// mt 0.6.0 no longer lists the flags that a verb only refused. A saved value
/// of one is not sent.
#[test]
fn flags_that_mt_dropped_are_not_sent() {
    for (form, flag, value) in [
        ("decode", "--transaction", FlagValue::Path("/tmp/t".into())),
        ("encode", "--json", FlagValue::Boolean(true)),
        ("inspect", "--quiet", FlagValue::Boolean(true)),
    ] {
        let s = sub(&schema::mt::SCHEMA, form);
        let argv = assemble_argv(&schema::mt::SCHEMA, s, &FormState::from_pairs(vec![(flag, value)]));
        assert!(!argv.iter().any(|t| t == flag), "{form}: {argv:?}");
    }
}

/// `mk encode --short-path` makes a card that older programs refuse: the box is
/// sent when ticked, and it never comes back ticked in a later session.
#[test]
fn gui_short_path() {
    let (schema, flag) = (&schema::mk::SCHEMA, "--short-path");
    let s = sub(schema, "encode");
    for ticked in [false, true] {
        let st = FormState::from_pairs(vec![(flag, FlagValue::Boolean(ticked))]);
        let argv = assemble_argv(schema, s, &st);
        assert_eq!(argv.iter().any(|t| t == flag), ticked, "{argv:?}");
    }
    let key = "mk:encode";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    st.form_state_per_subcommand
        .insert(key.into(), FormState::from_pairs(vec![(flag, FlagValue::Boolean(true))]));
    let kept = || {
        let loaded = persistence::load(&path).expect("load");
        let form = loaded.form_state_per_subcommand.get(key);
        form.is_some_and(|f| f.values.iter().any(|(k, _)| k == flag))
    };
    persistence::save(&st, &path).unwrap();
    assert!(!std::fs::read_to_string(&path).unwrap().contains(flag), "saved");
    assert!(!kept());
    std::fs::write(&path, serde_json::to_string(&st).unwrap()).unwrap();
    assert!(!kept(), "came back ticked");
}

#[test]
fn recovery_exact_boxes_are_visible_and_clickable() {
    use egui::accesskit::Role;
    use mnemonic_gui::form::invocation::PASSPHRASE_EXACT;
    for (tab, sch) in [(CliTab::Mnemonic, &schema::mnemonic::SCHEMA), (CliTab::Mr, &schema::mr::SCHEMA)] {
        for sub in sch.subcommands.iter().filter(|s| s.flags.iter().any(|f| f.name == PASSPHRASE_EXACT)) {
            let key = format!("{}:{}", sch.cli_name, sub.name);
            let mut h = pane(tab, sub.name, &[sch.cli_name, sub.name], "");
            let row = h.query_all_by_label(PASSPHRASE_EXACT).next()
                .unwrap_or_else(|| panic!("no passphrase box on {key}")).raw_bounds().unwrap();
            assert!(!h.state().form_state[&key].has_value(PASSPHRASE_EXACT), "{key}");
            h.query_all_by_role(Role::CheckBox)
                .find(|n| n.raw_bounds().is_some_and(|r| r.x0 >= row.x0 && r.y0 < row.y1 && r.y1 > row.y0))
                .unwrap_or_else(|| panic!("no checkbox on {key}"))
                .click();
            h.run();
            assert!(h.state().form_state[&key].has_value(PASSPHRASE_EXACT), "{key}");
        }
    }
}
