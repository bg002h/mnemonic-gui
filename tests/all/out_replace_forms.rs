//! "A file already exists at PATH. Replace it?" does what it says, form by
//! form: a program that replaces only with `--replace` gets the flag for that
//! run; a program that never replaces stops the run before it starts; a program
//! that replaces without a flag keeps the question.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::conditional::ms_hashlock;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::replace_question::{before_run, never_replaces, question, BeforeRun};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence;
use mnemonic_gui::schema::out_existing::OUTPUT_ON_EXISTING;
use mnemonic_gui::schema::{
    self, FlagKind, FlagValue, FormState, PathDialog, Schema, Visibility,
};

const SCHEMAS: [&Schema; 7] = [
    &schema::mnemonic::SCHEMA,
    &schema::md::SCHEMA,
    &schema::ms::SCHEMA,
    &schema::mk::SCHEMA,
    &schema::mr::SCHEMA,
    &schema::mt::SCHEMA,
    &schema::me::SCHEMA,
];

const HEX: &str = "00112233445566778899aabbccddeeff";

fn harness(
    tab: CliTab,
    sub: &str,
    values: Vec<(&str, FlagValue)>,
) -> Harness<'static, MnemonicGuiApp> {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let state = AppState {
        mnemonic_detect: f("/nonexistent-outq-1223/mnemonic"),
        md_detect: f("/nonexistent-outq-1223/md"),
        ms_detect: f("/nonexistent-outq-1223/ms"),
        mk_detect: f("/nonexistent-outq-1223/mk"),
        mr_detect: f("/nonexistent-outq-1223/mr"),
        mt_detect: f("/nonexistent-outq-1223/mt"),
        me_detect: f("/nonexistent-outq-1223/me"),
        active_tab: tab,
    };
    let mut app = MnemonicGuiApp::new_headless(state, None, None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    app.form_state.insert(
        format!("{}:{sub}", tab.bin_name()),
        FormState::from_pairs(values),
    );
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

fn path(p: &str) -> FlagValue {
    FlagValue::Path(p.to_string())
}

fn existing(dir: &tempfile::TempDir) -> String {
    let p = dir.path().join("out.txt");
    std::fs::write(&p, b"old").unwrap();
    p.to_string_lossy().into_owned()
}

fn press(h: &mut Harness<'static, MnemonicGuiApp>, button: &str) {
    h.run();
    h.get_by_label(button).click();
    h.run();
}

fn ran(h: &Harness<'static, MnemonicGuiApp>) -> bool {
    h.state().last_run.is_some() || h.state().last_run_error.is_some()
}

fn confirm_open(h: &Harness<'static, MnemonicGuiApp>) -> bool {
    h.query_by_label("Confirm secret-bearing run").is_some()
}

fn preview_has_replace(h: &Harness<'static, MnemonicGuiApp>) -> bool {
    let n = h.get_by_label_contains("Preview: ");
    format!("{n:?}").contains("--replace")
}

fn copied(h: &mut Harness<'static, MnemonicGuiApp>, button: &str) -> String {
    h.get_by_label(button).click();
    h.step();
    h.output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn box_ticked(h: &Harness<'static, MnemonicGuiApp>, key: &str) -> bool {
    h.state().form_state[key]
        .values
        .iter()
        .any(|(n, v)| n == "--replace" && matches!(v, FlagValue::Boolean(true)))
}

fn encode(out: &str) -> Vec<(&'static str, FlagValue)> {
    vec![("--out", path(out)), ("--hex", FlagValue::Text(HEX.into()))]
}

#[test]
fn every_save_row_has_one_table_entry() {
    let mut want = Vec::new();
    for s in SCHEMAS {
        for sub in s.subcommands {
            for f in sub.flags {
                if matches!(
                    f.kind,
                    FlagKind::Path {
                        dialog: PathDialog::Save,
                        ..
                    }
                ) {
                    want.push(format!("{} {} {}", s.cli_name, sub.name, f.name));
                }
            }
        }
    }
    let mut got: Vec<String> = OUTPUT_ON_EXISTING
        .iter()
        .map(|r| format!("{} {} {}", r.cli, r.sub, r.flag))
        .collect();
    want.sort();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn never_text_is_verbatim() {
    assert_eq!(
        never_replaces("/x/y.txt"),
        "A file already exists at /x/y.txt. This command never replaces a file. \
         Choose another file name."
    );
}

/// `before_run` of one form whose flag `flag` names an existing file.
fn decide(s: &Schema, sub: &str, flag: &str, extra: &[&str], p: &str) -> BeforeRun {
    let flags = s
        .subcommands
        .iter()
        .find(|c| c.name == sub)
        .unwrap()
        .flags;
    let mut argv = vec![flag.to_string(), p.to_string()];
    argv.extend(extra.iter().map(|t| t.to_string()));
    before_run(s.cli_name, sub, flags, &argv)
}

#[test]
fn each_form_is_decided_by_its_program() {
    let d = tempfile::tempdir().unwrap();
    let p = existing(&d);
    let ask = |pass_replace| BeforeRun::Ask {
        paths: vec![p.clone()],
        pass_replace,
    };
    let quiet = BeforeRun::Ask {
        paths: Vec::new(),
        pass_replace: false,
    };
    let stop = BeforeRun::Stop(p.clone());
    let (mn, ms) = (&schema::mnemonic::SCHEMA, &schema::ms::SCHEMA);
    for (sub, flag) in [
        ("export-wallet", "--out"),
        ("restore", "--out"),
        ("seed-xor-split", "--json-out"),
        ("slip39-split", "--json-out"),
    ] {
        assert_eq!(decide(mn, sub, flag, &[], &p), stop, "{sub}");
    }
    assert_eq!(decide(ms, "split", "--out", &[], &p), stop);
    for random in ["--random", "--random-phrase"] {
        assert_eq!(decide(ms, "hashlock", "--out", &[random], &p), stop, "{random}");
        assert_eq!(
            decide(ms, "hashlock", "--out", &[random, "--replace"], &p),
            stop,
            "{random}"
        );
    }
    for sub in ["encode", "decode", "repair", "combine", "hashlock"] {
        assert_eq!(decide(ms, sub, "--out", &[], &p), ask(true), "{sub}");
        assert_eq!(decide(ms, sub, "--out", &["--replace"], &p), quiet, "{sub}");
    }
    assert_eq!(decide(mn, "repair", "--out", &[], &p), ask(false));
    assert_eq!(
        decide(&schema::mt::SCHEMA, "encode", "--out", &[], &p),
        ask(false)
    );
    assert_eq!(
        decide(&schema::me::SCHEMA, "bundle", "--manifest", &[], &p),
        ask(false)
    );
}

#[test]
fn never_replacing_form_stops_before_the_run() {
    let d = tempfile::tempdir().unwrap();
    let p = existing(&d);
    let mut h = harness(CliTab::Ms, "split", {
        let mut v = encode(&p);
        v.push(("--threshold", FlagValue::Number(2.0 as _)));
        v.push(("--shares", FlagValue::Number(3.0 as _)));
        v
    });
    press(&mut h, "Run");
    assert!(h.query_by_label(&never_replaces(&p)).is_some(), "the text");
    assert!(h.query_by_label("Replace").is_none(), "no Replace button");
    assert!(h.query_by_label(&question(&p)).is_none());
    assert!(!confirm_open(&h), "no secret confirm for a stopped run");
    assert!(!ran(&h), "stopped before it starts");
    press(&mut h, "Go back");
    assert!(h.query_by_label(&never_replaces(&p)).is_none());
    assert!(!ran(&h));
    press(&mut h, "Run");
    assert!(h.query_by_label(&never_replaces(&p)).is_some(), "every Run");
}

#[test]
fn replace_passes_the_flag_for_that_run() {
    let d = tempfile::tempdir().unwrap();
    let p = existing(&d);
    let mut h = harness(CliTab::Ms, "encode", encode(&p));
    press(&mut h, "Run");
    assert!(!preview_has_replace(&h), "not before the answer");
    press(&mut h, "Replace");
    assert!(confirm_open(&h), "the secret confirm still comes");
    assert!(h.query_by_label("  --replace").is_some(), "in the confirm");
    assert!(preview_has_replace(&h), "in the preview");
    assert!(copied(&mut h, "Copy command (POSIX)").contains("--replace"));
    assert!(copied(&mut h, "Copy command (Windows)").contains("--replace"));
    assert!(!box_ticked(&h, "ms:encode"), "the box stays as it was");
}

#[test]
fn replace_is_for_one_run_only() {
    let d = tempfile::tempdir().unwrap();
    let p = existing(&d);
    let mut h = harness(CliTab::Ms, "encode", encode(&p));
    press(&mut h, "Run");
    press(&mut h, "Replace");
    press(&mut h, "Cancel");
    assert!(!preview_has_replace(&h), "Cancel drops it");
    assert!(!copied(&mut h, "Copy command (POSIX)").contains("--replace"));
    press(&mut h, "Run");
    assert!(h.query_by_label(&question(&p)).is_some(), "asked again");
    assert!(!ran(&h));
}

#[test]
fn ticked_box_asks_nothing() {
    let d = tempfile::tempdir().unwrap();
    let p = existing(&d);
    let mut v = encode(&p);
    v.push(("--replace", FlagValue::Boolean(true)));
    let mut h = harness(CliTab::Ms, "encode", v);
    press(&mut h, "Run");
    assert!(h.query_by_label(&question(&p)).is_none());
    assert!(confirm_open(&h), "straight to the secret confirm");
}

/// A session on the `ms encode` form over `saved`, the settings file.
fn session(saved: &std::path::Path) -> Harness<'static, MnemonicGuiApp> {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let state = AppState {
        mnemonic_detect: f("/nonexistent-outq-1223/mnemonic"),
        md_detect: f("/nonexistent-outq-1223/md"),
        ms_detect: f("/nonexistent-outq-1223/ms"),
        mk_detect: f("/nonexistent-outq-1223/mk"),
        mr_detect: f("/nonexistent-outq-1223/mr"),
        mt_detect: f("/nonexistent-outq-1223/mt"),
        me_detect: f("/nonexistent-outq-1223/me"),
        active_tab: CliTab::Ms,
    };
    let loaded = persistence::load(saved);
    let mut app = MnemonicGuiApp::new_headless(state, loaded, Some(saved.to_path_buf()));
    app.app_state.active_tab = CliTab::Ms;
    app.active_subcommand.insert(CliTab::Ms, "encode".into());
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

/// In the session `h`, name another existing file and press Run: the box is
/// unticked and the question comes.
fn asks_for_another_file(mut h: Harness<'static, MnemonicGuiApp>, dir: &tempfile::TempDir) {
    let other = dir.path().join("other.txt");
    std::fs::write(&other, b"old").unwrap();
    let other = other.to_string_lossy().into_owned();
    assert!(!box_ticked(&h, "ms:encode"), "loads unticked");
    let form = h.state_mut().form_state.get_mut("ms:encode").unwrap();
    form.values.retain(|(n, _)| n != "--out" && n != "--hex");
    for (n, v) in encode(&other) {
        form.values.push((n.to_string(), v));
    }
    press(&mut h, "Run");
    assert!(h.query_by_label(&question(&other)).is_some(), "the question");
    assert!(!ran(&h));
}

#[test]
fn replace_tick_is_not_kept_between_sessions() {
    let d = tempfile::tempdir().unwrap();
    let p = existing(&d);
    let saved = d.path().join("state.json");
    let mut h = session(&saved);
    let mut v = encode(&p);
    v.push(("--replace", FlagValue::Boolean(true)));
    h.state_mut()
        .form_state
        .insert("ms:encode".into(), FormState::from_pairs(v));
    press(&mut h, "Run");
    press(&mut h, "Cancel");
    assert!(box_ticked(&h, "ms:encode"), "stays within the session");
    eframe::App::on_exit(h.state_mut());
    let written = std::fs::read_to_string(&saved).unwrap();
    assert!(!written.contains("--replace"), "not saved");
    asks_for_another_file(session(&saved), &d);
}

#[test]
fn replace_tick_in_a_state_file_loads_unticked() {
    let d = tempfile::tempdir().unwrap();
    let saved = d.path().join("state.json");
    let mut p = persistence::PersistedState {
        schema_version: persistence::SCHEMA_VERSION,
        ..Default::default()
    };
    p.form_state_per_subcommand.insert(
        "ms:encode".into(),
        FormState::from_pairs(vec![("--replace", FlagValue::Boolean(true))]),
    );
    // Written directly, bypassing what `save` leaves out.
    std::fs::write(&saved, serde_json::to_string(&p).unwrap()).unwrap();
    asks_for_another_file(session(&saved), &d);
}

#[test]
fn random_never_sends_replace() {
    let d = tempfile::tempdir().unwrap();
    let out = d.path().join("new.txt").to_string_lossy().into_owned();
    let values = || {
        vec![
            ("--kind", FlagValue::Dropdown("sha256".into())),
            ("--random", FlagValue::Boolean(true)),
            ("--out", path(&out)),
            ("--replace", FlagValue::Boolean(true)),
        ]
    };
    let ms = &schema::ms::SCHEMA;
    let sub = ms.subcommands.iter().find(|c| c.name == "hashlock").unwrap();
    let st = FormState::from_pairs(values());
    let argv = assemble_argv(ms, sub, &st);
    assert!(argv.iter().any(|t| t == "--random"), "{argv:?}");
    assert!(!argv.iter().any(|t| t == "--replace"), "{argv:?}");
    assert!(
        ms_hashlock(&st).contains(&("--replace", Visibility::Disabled)),
        "greyed"
    );
    let mut h = harness(CliTab::Ms, "hashlock", values());
    h.run();
    assert!(!preview_has_replace(&h), "the preview agrees");
    assert!(box_ticked(&h, "ms:hashlock"), "the tick itself is kept");
}

/// A `--random` that another source greys out does not run, so the box and
/// the flag work as usual.
#[test]
fn greyed_random_leaves_replace_alone() {
    let ms = &schema::ms::SCHEMA;
    let sub = ms.subcommands.iter().find(|c| c.name == "hashlock").unwrap();
    let st = FormState::from_pairs(vec![
        ("--hex", FlagValue::Text(HEX.into())),
        ("--random", FlagValue::Boolean(true)),
        ("--out", path("/nonexistent-outq-1223/o")),
        ("--replace", FlagValue::Boolean(true)),
    ]);
    let argv = assemble_argv(ms, sub, &st);
    assert!(!argv.iter().any(|t| t == "--random"), "{argv:?}");
    assert!(argv.iter().any(|t| t == "--replace"), "{argv:?}");
}

/// With the pinned `ms` (MS_BIN, first on PATH): Replace runs it with
/// `--replace` and the file is replaced.
#[test]
fn replace_runs_the_program_and_the_file_changes() {
    if std::env::var_os("MS_BIN").is_none() {
        eprintln!("out_replace_forms: SKIP real-binary leg: MS_BIN unset");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let p = existing(&d);
    let card = d.path().join("card.ms1");
    std::fs::write(&card, "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f\n").unwrap();
    let mut h = harness(
        CliTab::Ms,
        "decode",
        vec![("--in", path(&card.to_string_lossy())), ("--out", path(&p))],
    );
    press(&mut h, "Run");
    press(&mut h, "Replace");
    let run = h.state().last_run.as_ref().expect("ran");
    assert!(run.argv.iter().any(|t| t == "--replace"), "{:?}", run.argv);
    assert_eq!(run.exit_code, Some(0));
    assert_ne!(std::fs::read(&p).unwrap(), b"old");
    assert!(preview_has_replace(&h), "the shown command of that run");
    assert!(copied(&mut h, "Copy command (POSIX)").contains("--replace"));
    assert!(!box_ticked(&h, "ms:decode"));
}

#[test]
fn stopped_notice_follows_only_the_current_form() {
    for tab in [CliTab::Ms, CliTab::Md] {
        let d = tempfile::tempdir().unwrap();
        let p = existing(&d);
        let mut h = harness(CliTab::Ms, "split", {
            let mut v = encode(&p);
            v.push(("--threshold", FlagValue::Number(2)));
            v.push(("--shares", FlagValue::Number(3)));
            v
        });
        press(&mut h, "Run");
        assert!(h.query_by_label(&never_replaces(&p)).is_some());
        h.state_mut().app_state.active_tab = tab;
        h.state_mut().active_subcommand.insert(tab, "encode".into());
        h.run();
        assert!(h.query_by_label(&never_replaces(&p)).is_none());
    }
}

#[cfg(unix)]
#[test]
fn stop_on_output_links_even_with_replace() {
    let d = tempfile::tempdir().unwrap();
    let link = d.path().join("link");
    let target = d.path().join("target");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let p = link.to_str().unwrap();
    for dangling in [true, false] {
        if !dangling {
            std::fs::write(&target, b"existing").unwrap();
        }
        let stop = BeforeRun::Stop(p.into());
        assert_eq!(decide(&schema::mr::SCHEMA, "export", "--heir-file", &[], p), stop);
        assert_eq!(decide(&schema::mt::SCHEMA, "encode", "--out", &["--replace"], p), stop);
    }
}
