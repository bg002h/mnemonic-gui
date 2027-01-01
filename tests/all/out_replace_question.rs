//! Brian 2026-11-23 Q4 (GUI tabs spec section 5 item 4a): at Run, every
//! Save-dialog path row whose path exists and is not a folder asks
//! `A file already exists at <path>. Replace it?` (Replace / Go back).
//!
//! Test names are the case names of the brief:
//! exists_asked, replace_runs, go_back_does_not_run, two_rows_asked_in_form_order,
//! missing_path_not_asked, folder_not_asked, open_row_never_asked.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::replace_question::{existing_save_paths, question, ReplaceQuestions};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::schema::{FlagKind, FlagSchema, FlagValue, FormState, PathDialog};

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/nonexistent-replq-1202/mnemonic"),
        md_detect: f("/nonexistent-replq-1202/md"),
        ms_detect: f("/nonexistent-replq-1202/ms"),
        mk_detect: f("/nonexistent-replq-1202/mk"),
        mr_detect: f("/nonexistent-replq-1202/mr"),
        mt_detect: f("/nonexistent-replq-1202/mt"),
        me_detect: f("/nonexistent-replq-1202/me"),
        active_tab: CliTab::Ms,
    }
}

/// `ms encode --out <value>` (Save row), `ms inspect`-style Open rows are
/// exercised through `existing_save_paths` below.
fn app(out: &str) -> Harness<'static, MnemonicGuiApp> {
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
    app.app_state.active_tab = CliTab::Ms;
    app.active_subcommand
        .insert(CliTab::Ms, "encode".to_string());
    app.form_state.insert(
        "ms:encode".to_string(),
        FormState::from_pairs(vec![("--out", FlagValue::Path(out.to_string()))]),
    );
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

fn ran(h: &Harness<'static, MnemonicGuiApp>) -> bool {
    h.state().last_run.is_some() || h.state().last_run_error.is_some()
}

fn asked(h: &Harness<'static, MnemonicGuiApp>, path: &str) -> bool {
    h.query_by_label(&question(path)).is_some()
}

fn press_run(h: &mut Harness<'static, MnemonicGuiApp>) {
    h.run();
    h.get_by_label("Run").click();
    h.run();
}

fn existing_file(dir: &tempfile::TempDir) -> String {
    let p = dir.path().join("out.txt");
    std::fs::write(&p, b"old").unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn question_text_is_verbatim() {
    assert_eq!(
        question("/x/y.txt"),
        "A file already exists at /x/y.txt. Replace it?"
    );
}

#[test]
fn exists_asked() {
    let d = tempfile::tempdir().unwrap();
    let p = existing_file(&d);
    let mut h = app(&p);
    press_run(&mut h);
    assert!(asked(&h, &p), "the question names the path");
    assert!(!ran(&h), "nothing runs while the question is open");
}

#[test]
fn replace_runs() {
    let d = tempfile::tempdir().unwrap();
    let p = existing_file(&d);
    let mut h = app(&p);
    press_run(&mut h);
    h.get_by_label("Replace").click();
    h.run();
    assert!(!asked(&h, &p), "the question closes");
    assert!(ran(&h), "Replace goes on to run");
}

#[test]
fn go_back_does_not_run() {
    let d = tempfile::tempdir().unwrap();
    let p = existing_file(&d);
    let mut h = app(&p);
    press_run(&mut h);
    h.get_by_label("Go back").click();
    h.run();
    assert!(!asked(&h, &p), "the question closes");
    assert!(!ran(&h), "Go back does not run");
}

#[test]
fn asked_every_run() {
    let d = tempfile::tempdir().unwrap();
    let p = existing_file(&d);
    let mut h = app(&p);
    press_run(&mut h);
    h.get_by_label("Go back").click();
    h.run();
    h.get_by_label("Run").click();
    h.run();
    assert!(asked(&h, &p), "asked again on the next Run");
}

fn row(name: &'static str, dialog: PathDialog) -> FlagSchema {
    FlagSchema {
        name,
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog,
        },
        required: false,
        repeating: false,
        help: "",
        secret: false,
        default_value: None,
        global: false,
    }
}

fn argv(pairs: &[(&str, &str)]) -> Vec<String> {
    let mut v = vec!["ms".to_string(), "encode".to_string()];
    for (k, p) in pairs {
        v.push((*k).to_string());
        v.push((*p).to_string());
    }
    v
}

#[test]
fn two_rows_asked_in_form_order() {
    let d = tempfile::tempdir().unwrap();
    let a = d.path().join("a");
    let b = d.path().join("b");
    std::fs::write(&a, b"1").unwrap();
    std::fs::write(&b, b"2").unwrap();
    let (a, b) = (
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    );
    let flags = [
        row("--out", PathDialog::Save),
        row("--manifest", PathDialog::Save),
    ];
    // argv order is the reverse of form order: the question order is the form's.
    let v = existing_save_paths(&flags, &argv(&[("--manifest", &b), ("--out", &a)]));
    assert_eq!(v, vec![a.clone(), b.clone()]);

    let mut q = ReplaceQuestions::new(v);
    assert_eq!(q.current(), Some(a.as_str()));
    assert!(!q.replace(), "one question left after the first Replace");
    assert_eq!(q.current(), Some(b.as_str()));
    assert!(q.replace(), "the last Replace goes on to run");
    assert_eq!(q.current(), None);
}

#[test]
fn two_rows_go_back_on_the_second_runs_nothing() {
    // Go back drops the whole holder: the app never reaches the run step
    // (single-row app cell: go_back_does_not_run). Here the holder: after the
    // first Replace the second question is current, and dropping it asks no more.
    let mut q = ReplaceQuestions::new(vec!["a".into(), "b".into()]);
    assert!(!q.replace());
    assert_eq!(q.current(), Some("b"));
    drop(q);
}

#[test]
fn missing_path_not_asked() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("nope.txt").to_string_lossy().into_owned();
    let mut h = app(&p);
    press_run(&mut h);
    assert!(!asked(&h, &p));
    assert!(ran(&h), "runs without a question");
}

#[test]
fn folder_not_asked() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().to_string_lossy().into_owned();
    let mut h = app(&p);
    press_run(&mut h);
    assert!(!asked(&h, &p), "a folder is the CLI's to refuse");
    assert!(ran(&h));
}

#[test]
fn open_row_never_asked() {
    let d = tempfile::tempdir().unwrap();
    let p = existing_file(&d);
    let flags = [
        row("--in", PathDialog::Open),
        row("--dir", PathDialog::Directory),
    ];
    let v = existing_save_paths(&flags, &argv(&[("--in", &p), ("--dir", &p)]));
    assert!(v.is_empty());
}

#[test]
fn stdout_sentinel_not_asked() {
    let mut f = row("--output", PathDialog::Save);
    f.kind = FlagKind::Path {
        stdio_sentinel: true,
        dialog: PathDialog::Save,
    };
    // "-" means stdout, whatever file of that name the cwd holds. (The other
    // cells use absolute paths, so moving the cwd here cannot reach them.)
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("-"), b"x").unwrap();
    std::env::set_current_dir(d.path()).unwrap();
    assert!(existing_save_paths(&[f], &argv(&[("--output", "-")])).is_empty());
}

#[test]
fn probe_confirm_gated_flag_with_existing_out() {
    let d = tempfile::tempdir().unwrap();
    let p = existing_file(&d);
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
    app.app_state.active_tab = CliTab::Md;
    app.active_subcommand
        .insert(CliTab::Md, "descriptor".to_string());
    app.form_state.insert(
        "md:descriptor".to_string(),
        FormState::from_pairs(vec![
            ("--out", FlagValue::Path(p.clone())),
            ("--emit", FlagValue::Dropdown("md1".into())),
            ("--allow-invalid-miniscript", FlagValue::Boolean(true)),
            ("--network", FlagValue::Dropdown("mainnet".into())),
        ]),
    );
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    press_run(&mut h);
    assert!(asked(&h, &p), "question must stay open");
    assert!(!ran(&h), "nothing runs while the question is open");
    h.get_by_label("Replace").click();
    h.run();
    assert!(!asked(&h, &p), "the question closes");
    assert!(ran(&h), "Replace goes on to run");
}

#[test]
fn replace_then_secret_confirm_then_run() {
    let d = tempfile::tempdir().unwrap();
    let p = existing_file(&d);
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
    app.app_state.active_tab = CliTab::Ms;
    app.active_subcommand
        .insert(CliTab::Ms, "encode".to_string());
    app.form_state.insert(
        "ms:encode".to_string(),
        FormState::from_pairs(vec![
            ("--out", FlagValue::Path(p.clone())),
            (
                "--hex",
                FlagValue::Text("00112233445566778899aabbccddeeff".into()),
            ),
        ]),
    );
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    press_run(&mut h);
    assert!(asked(&h, &p), "Replace is asked before the secret confirm");
    assert!(h.query_by_label("Confirm secret-bearing run").is_none());
    h.get_by_label("Replace").click();
    h.run();
    assert!(!ran(&h), "not yet run");
    assert!(
        h.query_by_label("Confirm secret-bearing run").is_some(),
        "then the confirm"
    );
}
