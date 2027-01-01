//! The one-click wallet in the window (design/SPEC_gui_one_click_wallet.md
//! §8, §9, §10). The stand-in `mnemonic` is on the `PATH` of this test
//! process only, for one test function. Published test words only.

#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::path_picker::{install_path_picker, PathPicker, PickReply, PickRequest};
use mnemonic_gui::form::secret_file::install_os_override;
use mnemonic_gui::help::seed_in_ram::{Part, PARTS};
use mnemonic_gui::one_click::{run, Job, Outcome};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::{FlagValue, FormState, PathDialog};
use mnemonic_gui::seed_place::{look, SeedStatus};
use serde_json::Value;

mod one_click_common;
use mnemonic_gui::form::slot_editor::{SlotRow, SlotState, SlotSubkey};
use one_click_common::*;

const BUTTON: &str = "Make the wallet";
const HELP: &str = "How to keep the seed file in RAM";
const CHANGE: &str = "Change folder…";
const PASSPHRASE: &str =
    "If your seed has a passphrase, don't use this button: it would make a different wallet.";
const DONE: &str = "Done. The cards are made and checked, and the wallet files are written.";
const USE_SPARROW: &str = "To use it, choose File > Import Wallet in Sparrow. Scroll down to \"Sparrow\" and press its \"Import File...\" button.";
const KEPT: &str = "The result of the earlier run is still below.";
const LINUX_ONLY: &str = "This button works on Linux only for now.";
const NO_SEED: &str = "There is no seed file yet. The ? button says how to make one.";
const SEED_IN_RAM: &str = "The seed file is there, in RAM only.";
const SWAP_NOTICE: &str = "This program could not switch swap off for itself. When memory runs short, the seed could reach the disk from its memory. To prevent that, run: sudo swapoff -a";
const CONFIRM: &str = "Confirm secret-bearing run";
const COPY_WARNING: &str = mnemonic_gui::output_secrecy::COPY_BEARER_WARNING;

type Window = Harness<'static, MnemonicGuiApp>;

fn app(state_path: Option<PathBuf>) -> MnemonicGuiApp {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let found = AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Mnemonic,
    };
    MnemonicGuiApp::new_headless(found, Some(PersistedState::default()), state_path)
}

/// The window on `bundle`, with its seed file and folder under `dir`.
fn window_of(mut app: MnemonicGuiApp, dir: &Path) -> Window {
    app.active_subcommand.insert(CliTab::Mnemonic, "bundle".into());
    app.one_click.seed_file = dir.join("seed.txt");
    app.one_click.folder = Some(dir.join("out"));
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1000.0, 1600.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

fn window(dir: &Path) -> Window {
    window_of(app(None), dir)
}

fn has(h: &Window, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

fn click(h: &mut Window, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

fn copied(h: &Window) -> Option<String> {
    h.output().platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(t) => Some(t.clone()),
        _ => None,
    })
}

/// Click and look at the clipboard in the frame the click lands.
fn click_copy(h: &mut Window, label: &str) -> Option<String> {
    h.get_by_label(label).click();
    h.step();
    let text = copied(h);
    h.run();
    text
}

fn enabled(h: &Window, label: &str) -> bool {
    !h.get_by_label(label).is_disabled()
}

fn line_2(dir: &Path) -> String {
    format!(
        "Mainnet, native segwit, one signature, account 0, no passphrase. Seed from {}.",
        dir.join("seed.txt").display()
    )
}

fn line_4(dir: &Path) -> String {
    format!(
        "The two wallet files go to {}. They hold no seed. An existing file is never replaced. The form below is not used.",
        dir.join("out").display()
    )
}

#[test]
fn the_group_stands_on_the_bundle_form_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = window(dir.path());
    for text in ["One-click wallet", BUTTON, HELP, CHANGE, &line_2(dir.path()), PASSPHRASE, &line_4(dir.path())] {
        assert!(has(&h, text), "{text}");
    }
    assert!(has(&h, "There is no seed file yet. The ? button says how to make one."));
    for sub in mnemonic_gui::schema::mnemonic::SCHEMA.subcommands {
        if sub.name != "bundle" {
            h.state_mut().active_subcommand.insert(CliTab::Mnemonic, sub.name.into());
            h.run();
            assert!(!has(&h, BUTTON), "on {}", sub.name);
        }
    }
    h.state_mut().active_subcommand.insert(CliTab::Mnemonic, "bundle".into());
    for tab in CliTab::ALL.iter().filter(|t| **t != CliTab::Mnemonic) {
        h.state_mut().app_state.active_tab = *tab;
        h.run();
        assert!(!has(&h, BUTTON), "on the {} tab", tab.bin_name());
    }
}

#[test]
fn each_status_of_the_seed_file_has_its_line() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("seed.txt");
    let h = window(dir.path());
    assert!(has(&h, NO_SEED));

    fs::write(&file, format!("{ABANDON}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    let SeedStatus::Ready(place) = look(&file) else {
        panic!("{:?}", look(&file));
    };
    let warning = place.warning().expect("a temporary folder is not an encrypted RAM folder");
    let h = window(dir.path());
    assert!(has(&h, warning), "{warning}");
    assert!(!has(&h, SEED_IN_RAM) && !has(&h, NO_SEED));

    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    let SeedStatus::Refused(why) = look(&file) else {
        panic!("{:?}", look(&file));
    };
    let h = window(dir.path());
    assert!(has(&h, &why), "{why}");
    assert!(!has(&h, SEED_IN_RAM) && !has(&h, NO_SEED));
}

#[test]
fn the_swap_notice_shows_when_it_should() {
    let dir = tempfile::tempdir().unwrap();
    let notices: [(fn() -> bool, bool); 2] = [(|| true, true), (|| false, false)];
    for (notice, shown) in notices {
        let mut app = app(None);
        app.one_click.check_swap = true;
        app.one_click.notice = notice;
        let h = window_of(app, dir.path());
        assert_eq!(has(&h, SWAP_NOTICE), shown);
    }
}

#[test]
fn without_a_folder_the_button_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app(None);
    app.one_click.folder = None;
    let mut h = window_of(app, dir.path());
    h.state_mut().one_click.folder = None;
    h.run();
    assert!(has(&h, "Choose a folder for the two wallet files first."));
    assert!(!enabled(&h, BUTTON));
    assert!(enabled(&h, CHANGE));
}

#[test]
fn off_linux_the_button_is_off_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = window(dir.path());
    assert!(enabled(&h, BUTTON));
    assert!(!has(&h, LINUX_ONLY));
    install_os_override(&h.ctx, "windows");
    h.run();
    assert!(!enabled(&h, BUTTON));
    assert!(!enabled(&h, CHANGE));
    assert!(has(&h, LINUX_ONLY));
    assert!(!has(&h, "There is no seed file yet. The ? button says how to make one."));
}

struct Stub {
    asked: Mutex<Vec<PickRequest>>,
    held: Mutex<Option<PickReply>>,
}

impl PathPicker for Stub {
    fn pick(&self, req: PickRequest, reply: PickReply) {
        self.asked.lock().unwrap().push(req);
        *self.held.lock().unwrap() = Some(reply);
    }
}

#[test]
fn change_folder_asks_for_a_directory() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = window(dir.path());
    let stub = Arc::new(Stub { asked: Mutex::default(), held: Mutex::default() });
    install_path_picker(&h.ctx, stub.clone());
    let answer = |h: &mut Window, a: Option<PathBuf>| {
        let reply = stub.held.lock().unwrap().take().expect("a question is open");
        reply(a);
        h.run();
    };
    click(&mut h, CHANGE);
    let asked = stub.asked.lock().unwrap()[0].clone();
    assert_eq!(asked.dialog, PathDialog::Directory);
    assert_eq!(asked.flag, "wallet files");
    assert_eq!(asked.start_dir, Some(dir.path().join("out")));
    assert!(!enabled(&h, CHANGE), "one question at a time");
    answer(&mut h, None);
    assert!(enabled(&h, CHANGE));
    assert_eq!(h.state().one_click.folder, Some(dir.path().join("out")));
    click(&mut h, CHANGE);
    answer(&mut h, Some(dir.path().to_path_buf()));
    assert_eq!(h.state().one_click.folder.as_deref(), Some(dir.path()));
}

#[test]
fn the_help_window_holds_every_part() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = window(dir.path());
    assert!(!has(&h, "Keep the seed file in RAM"));
    click(&mut h, HELP);
    assert!(has(&h, "Keep the seed file in RAM"));
    let mut blocks = 0;
    for part in PARTS {
        match part {
            Part::Text(t) => assert!(has(&h, t), "{t}"),
            Part::Commands(c) => {
                assert!(has(&h, c), "{c}");
                blocks += 1;
            }
        }
    }
    let copies: Vec<_> = h.query_all_by_label("Copy").collect();
    assert_eq!(copies.len(), blocks);
    copies[0].click();
    h.step();
    let first = PARTS.iter().find_map(|p| match p {
        Part::Commands(c) => Some(c.to_string()),
        Part::Text(_) => None,
    });
    assert_eq!(copied(&h), first);
    // It goes when the form is left.
    h.state_mut().active_subcommand.insert(CliTab::Mnemonic, "restore".into());
    h.run();
    assert!(!h.state().one_click.help_open);
    assert!(!has(&h, "Keep the seed file in RAM"));
}

/// A good stand-in in `dir`, first on this process's `PATH`.
fn fake(dir: &Path) {
    std::os::unix::fs::symlink(script(), dir.join("mnemonic")).unwrap();
    fs::create_dir(dir.join("out")).unwrap();
    fs::write(dir.join("seed.txt"), format!("{ABANDON}\n")).unwrap();
    fs::set_permissions(dir.join("seed.txt"), fs::Permissions::from_mode(0o600)).unwrap();
    let put = |name: &str, text: String| fs::write(dir.join(name), text).unwrap();
    put("version.out", format!("{}\n", pinned()));
    put("bundle.out", bundle().to_string());
    put("verify.out", checks().to_string());
    put("core.out", restore(XPUB, core_payload(XPUB)).to_string());
    put("sparrow.out", restore(XPUB, sparrow_payload(XPUB)).to_string());
    put("verify.err", "warning: look at this\n".into());
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut all = vec![dir.to_path_buf()];
    all.extend(std::env::split_paths(&path));
    std::env::set_var("PATH", std::env::join_paths(all).unwrap());
}

/// Longer than the button stays deaf after a run.
fn wait() {
    std::thread::sleep(Duration::from_millis(1100));
}

fn take_files_away(dir: &Path) {
    let _ = fs::remove_file(dir.join("out/one-click-wallet-bitcoin-core.json"));
    let _ = fs::remove_file(dir.join("out/one-click-wallet-sparrow.json"));
}

/// How many runs reached the tool.
fn runs(dir: &Path) -> usize {
    let calls = fs::read_to_string(dir.join("calls")).unwrap_or_default();
    calls.lines().filter(|l| *l == "bundle").count()
}

/// The second click of a double-click comes a frame after the run.
fn a_double_click_runs_once(dir: &Path) {
    take_files_away(dir);
    let mut h = window(dir);
    let before = runs(dir);
    for _ in 0..2 {
        h.get_by_label(BUTTON).click();
        h.step();
    }
    h.run();
    assert!(has(&h, DONE), "{:?}", h.state().one_click.outcome.as_ref().and_then(|o| o.error.as_deref()));
    assert_eq!(runs(dir), before + 1);
    make(&mut h, dir);
    assert_eq!(runs(dir), before + 2);
}

/// A click while the question of Run is open: the question goes with it.
fn the_button_closes_the_run_question(dir: &Path) {
    take_files_away(dir);
    let mut app = app(None);
    let slots = SlotState {
        rows: vec![SlotRow { index: 0, subkey: SlotSubkey::Phrase, value: ABANDON.into() }],
    };
    let form = FormState::from_pairs(vec![
        ("--network", FlagValue::Dropdown("mainnet".into())),
        ("--scheme", FlagValue::Dropdown("bip84".into())),
    ]);
    app.form_state.insert("mnemonic:bundle".into(), form.with_slots(slots));
    let mut h = window_of(app, dir);
    let before = runs(dir);
    click(&mut h, "Run");
    assert!(has(&h, CONFIRM), "no question");
    click(&mut h, BUTTON);
    h.run_steps(5);
    assert!(!has(&h, CONFIRM));
    assert!(has(&h, DONE) && h.state().last_run.is_none());
    assert_eq!(runs(dir), before + 1);
}

/// Take the files of the last run away, and click.
fn make(h: &mut Window, dir: &Path) {
    take_files_away(dir);
    press(h);
    assert!(has(h, DONE), "{:?}", h.state().one_click.outcome.as_ref().and_then(|o| o.error.as_deref()));
    assert!(!has(h, KEPT), "the result is of an earlier press");
}

/// A press after the button's deaf time.
fn press(h: &mut Window) {
    wait();
    click(h, BUTTON);
}

fn exists(dir: &Path, name: &str) -> String {
    format!(
        "{} already exists, and this button never replaces a file. Choose another folder. Nothing was run.",
        dir.join("out").join(name).display()
    )
}

/// Each of `labels` stands once, each above the next, and in that order in
/// the tree that a screen reader reads.
fn in_order(h: &Window, labels: &[&str]) {
    let tops: Vec<f64> = labels
        .iter()
        .map(|l| h.get_by_label(l).raw_bounds().expect("bounds").y0)
        .collect();
    assert!(
        tops.windows(2).all(|w| w[0] < w[1]),
        "{labels:?} stand at {tops:?}"
    );
    let mut read: Vec<String> = h
        .query_all(egui_kittest::kittest::By::new().predicate(|_| true))
        .filter_map(|n| n.label().or_else(|| n.value()))
        .filter(|t| labels.contains(&t.as_str()))
        .collect();
    read.dedup(); // the query gives a node more than once
    assert_eq!(read, labels, "the order of the tree");
}

fn ms1_at(h: &Window) -> *const u8 {
    let outcome = h.state().one_click.outcome.as_ref().expect("a result");
    outcome.cards.as_ref().expect("cards").ms1.as_ptr()
}

/// Nothing of a result, kept or new, is on the screen.
fn nothing_left(h: &Window, errors: &[&str]) {
    for text in errors
        .iter()
        .copied()
        .chain([KEPT, DONE, "mk1first", "md1only", MS1])
    {
        assert!(!has(h, text), "still there: {text}");
    }
}

/// A press that makes no cards leaves an earlier result with cards on the
/// screen, under its own error.
fn a_refused_press_keeps_the_result(dir: &Path) {
    let core = "one-click-wallet-bitcoin-core.json";
    let sparrow = "one-click-wallet-sparrow.json";
    let mut h = window(dir);
    make(&mut h, dir);
    click(&mut h, "reveal");
    assert!(has(&h, MS1));
    let ms1 = ms1_at(&h);
    let calls = runs(dir);

    // The files are there now.
    press(&mut h);
    let first = exists(dir, core);
    assert_eq!(runs(dir), calls, "nothing was to be run");
    in_order(&h, &[&first, KEPT, DONE, "mk1first", "md1only"]);
    for text in [
        "warning: look at this".to_string(),
        format!("Fingerprint: {FP}"),
        format!("First address: {ADDRESS}"),
        format!(
            "Wallet file for Bitcoin Core: {}",
            dir.join("out").join(core).display()
        ),
        format!(
            "Wallet file for Sparrow: {}",
            dir.join("out").join(sparrow).display()
        ),
        USE_SPARROW.into(),
        "mk1second".into(),
        "Seed card (ms1): whoever has it can spend everything".into(),
    ] {
        assert!(has(&h, &text), "{text}");
    }
    assert!(
        !h.state().output_revealed() && !has(&h, MS1),
        "the seed card shows"
    );
    assert_eq!(ms1_at(&h), ms1, "the ms1 was copied, not moved");
    assert_eq!(
        click_copy(&mut h, "Copy mk1").as_deref(),
        Some("mk1first\nmk1second")
    );

    // A third press: the newest error only.
    fs::remove_file(dir.join("out").join(core)).unwrap();
    press(&mut h);
    let second = exists(dir, sparrow);
    assert!(!has(&h, &first), "the older error stays");
    in_order(&h, &[&second, KEPT, DONE, "mk1first"]);
    assert_eq!(ms1_at(&h), ms1);

    // Clear result takes both.
    click(&mut h, "Clear result");
    assert!(h.state().one_click.outcome.is_none());
    nothing_left(&h, &[&first, &second]);
    assert!(has(&h, "(no run yet)"));

    // Without an earlier result with cards, an error stands alone.
    press(&mut h);
    assert!(has(&h, &second) && !has(&h, KEPT) && !has(&h, DONE));
    fs::write(dir.join("out").join(core), "x").unwrap();
    press(&mut h);
    assert!(has(&h, &first) && !has(&h, &second) && !has(&h, KEPT));

    // New cards replace the earlier result and the error.
    make(&mut h, dir);
    press(&mut h);
    assert!(has(&h, KEPT));
    let good = fs::read_to_string(dir.join("bundle.out")).unwrap();
    fs::write(dir.join("bundle.out"), good.replace("mk1first", "mk1third")).unwrap();
    take_files_away(dir);
    press(&mut h);
    assert!(
        has(&h, "mk1third") && !has(&h, "mk1first"),
        "the earlier cards stay"
    );
    assert!(has(&h, DONE) && !has(&h, KEPT) && !has(&h, &first));
    fs::write(dir.join("bundle.out"), good).unwrap();

    // New cards without wallet files replace it too.
    fs::write(dir.join("core.exit"), "2").unwrap();
    take_files_away(dir);
    press(&mut h);
    let own = h
        .state()
        .one_click
        .outcome
        .as_ref()
        .unwrap()
        .error
        .clone()
        .expect("an error");
    assert!(own.starts_with("Step 3 of 3 failed"), "{own}");
    assert!(has(&h, &own) && has(&h, "mk1first") && !has(&h, "mk1third"));
    assert!(!has(&h, KEPT) && !has(&h, DONE));
    fs::remove_file(dir.join("core.exit")).unwrap();

    // Such a result stays, with its own error in its own block. Here the
    // press stops at making the cards.
    fs::write(dir.join("bundle.exit"), "2").unwrap();
    press(&mut h);
    let newer = h.state().one_click.outcome.as_ref().unwrap().error.clone();
    assert_eq!(newer.as_ref(), Some(&own), "the earlier result is gone");
    let step_1 = h
        .get_by_label_contains("Step 1 of 3 failed")
        .raw_bounds()
        .unwrap()
        .y0;
    assert!(step_1 < h.get_by_label(KEPT).raw_bounds().unwrap().y0);
    in_order(&h, &[KEPT, &own, "mk1first"]);
    fs::remove_file(dir.join("bundle.exit")).unwrap();

    // The cards are made, with a warning, and the check of them fails: the
    // warning stands with the new error, above the earlier result.
    fs::write(dir.join("bundle.err"), "warning: of the new press\n").unwrap();
    fs::write(dir.join("verify.exit"), "2").unwrap();
    press(&mut h);
    let step_2 = h
        .get_by_label_contains("Step 2 of 3 failed")
        .raw_bounds()
        .unwrap()
        .y0;
    let warning = h.get_by_label("warning: of the new press").raw_bounds().unwrap().y0;
    assert!(step_2 < warning && warning < h.get_by_label(KEPT).raw_bounds().unwrap().y0);
    in_order(&h, &[KEPT, &own, "mk1first"]);
    fs::remove_file(dir.join("bundle.err")).unwrap();
    fs::remove_file(dir.join("verify.exit")).unwrap();

    // Every other place that drops a result drops both.
    let refused = exists(dir, core);
    let kept = |h: &mut Window| {
        make(h, dir);
        press(h);
        assert!(has(h, KEPT) && has(h, &refused));
    };
    kept(&mut h);
    click(&mut h, "md");
    click(&mut h, "mnemonic");
    nothing_left(&h, &[&refused]);

    kept(&mut h);
    h.get_by_role_and_label(Role::ComboBox, "subcommand")
        .click();
    h.run();
    click(&mut h, "Restore (re-derive a wallet export from a source)");
    nothing_left(&h, &[&refused]);
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Mnemonic, "bundle".into());
    h.run();

    kept(&mut h);
    h.state_mut().set_last_run(RunResult {
        argv: vec!["md".into(), "inspect".into()],
        mask: vec![false; 2],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: b"later".to_vec(),
        stderr: Vec::new(),
        notes: Vec::new(),
    });
    h.run();
    nothing_left(&h, &[&refused]);

    kept(&mut h);
    eframe::App::on_exit(h.state_mut());
    h.run();
    nothing_left(&h, &[&refused]);
    take_files_away(dir);
}


#[test]
fn one_click_makes_the_wallet() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    fake(dir);
    let state_file = dir.join("state.json");
    let mut h = window_of(app(Some(state_file.clone())), dir);
    assert!(!has(&h, "Clear result"));

    // An earlier result of Run is replaced.
    h.state_mut().set_last_run(RunResult {
        argv: vec!["md".into(), "inspect".into()],
        mask: vec![false; 2],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: b"earlier".to_vec(),
        stderr: Vec::new(),
        notes: Vec::new(),
    });
    h.run();
    make(&mut h, dir);
    assert!(h.state().last_run.is_none());
    assert!(!has(&h, "earlier"));
    assert!(!has(&h, "Confirm secret-bearing run"));
    assert_eq!(fs::read_to_string(dir.join("calls")).unwrap().matches("bundle").count(), 1);

    let core = dir.join("out/one-click-wallet-bitcoin-core.json");
    let sparrow = dir.join("out/one-click-wallet-sparrow.json");
    for text in [
        "warning: look at this".to_string(),
        format!("Fingerprint: {FP}"),
        format!("First address: {ADDRESS}"),
        format!("Wallet file for Bitcoin Core: {}", core.display()),
        format!("Wallet file for Sparrow: {}", sparrow.display()),
        format!("To use it, make a new wallet in Bitcoin Core with private keys disabled. Then paste the copied command in Window > Console, with that wallet chosen. In a terminal it is: bitcoin-cli -rpcwallet=NAME importdescriptors \"$(cat '{}')\"", core.display()),
        USE_SPARROW.into(),
        "Neither file holds the seed. Whoever has one can see all your addresses and amounts, but cannot spend.".into(),
        "Key card (mk1)".into(),
        "mk1first".into(),
        "mk1second".into(),
        "Wallet card (md1)".into(),
        "md1only".into(),
        "Seed card (ms1): whoever has it can spend everything".into(),
        format!("This program did not change or delete the seed file {}.", dir.join("seed.txt").display()),
        PASSPHRASE.into(),
    ] {
        assert!(has(&h, &text), "{text}");
    }
    // Line 2 stands in the group and in the result.
    assert_eq!(h.query_all_by_label(&line_2(dir)).count(), 2);
    assert!(!has(&h, MS1), "ms1 shows before reveal");
    assert!(!has(&h, "(no run yet)"));

    assert_eq!(click_copy(&mut h, "Copy mk1").as_deref(), Some("mk1first\nmk1second"));
    assert_eq!(click_copy(&mut h, "Copy md1").as_deref(), Some("md1only"));
    assert_eq!(click_copy(&mut h, "Copy ms1"), None, "ms1 is copied without a question");
    assert!(has(&h, COPY_WARNING));
    assert_eq!(click_copy(&mut h, "Copy anyway").as_deref(), Some(MS1));

    click(&mut h, "reveal");
    assert!(h.state().output_revealed());
    assert!(has(&h, MS1));
    // The output switches do not change the result.
    for switch in ["show command-line", "show stdout", "show stderr"] {
        click(&mut h, switch);
    }
    assert!(has(&h, DONE) && has(&h, "mk1first"));

    click(&mut h, "Clear result");
    assert!(h.state().one_click.outcome.is_none());
    assert!(!h.state().output_revealed());
    assert!(!has(&h, DONE) && !has(&h, MS1));
    assert!(has(&h, "(no run yet)"));
    assert!(has(&h, PASSPHRASE) && has(&h, &line_2(dir)));

    // Another form, and another tab.
    make(&mut h, dir);
    assert!(!has(&h, MS1), "reveal stays for the next run");
    click(&mut h, "md");
    assert!(h.state().one_click.outcome.is_none() && !has(&h, DONE));
    click(&mut h, "mnemonic");
    make(&mut h, dir);
    h.get_by_role_and_label(Role::ComboBox, "subcommand").click();
    h.run();
    click(&mut h, "Restore (re-derive a wallet export from a source)");
    assert!(h.state().one_click.outcome.is_none() && !has(&h, DONE));
    h.state_mut().active_subcommand.insert(CliTab::Mnemonic, "bundle".into());
    h.run();

    // A run that fails says so in the same place, above the earlier result.
    make(&mut h, dir);
    wait();
    click(&mut h, BUTTON);
    let error = format!("{} already exists, and this button never replaces a file. Choose another folder. Nothing was run.", core.display());
    assert!(has(&h, &error));
    assert!(has(&h, KEPT) && has(&h, DONE) && has(&h, "Clear result"));
    assert!(has(&h, &format!("This program did not change or delete the seed file {}.", dir.join("seed.txt").display())));

    // Nothing of the button is saved, and closing wipes the result.
    make(&mut h, dir);
    eframe::App::on_exit(h.state_mut());
    assert!(h.state().one_click.outcome.is_none());
    let saved = fs::read_to_string(&state_file).unwrap();
    let folder = dir.display().to_string();
    for secret in ["abandon", MS1, "mk1first", "seed.txt", "one-click", folder.as_str()] {
        assert!(!saved.contains(secret), "saved state holds {secret}");
    }

    a_refused_press_keeps_the_result(dir);
    a_double_click_runs_once(dir);
    the_button_closes_the_run_question(dir);
}

const COPY_CORE: &str = "Copy the command for Bitcoin Core's console";

/// A good run of a stand-in under `dir`, its wallet files in `dir/<folder>`.
/// No `PATH` is changed.
fn good_run(dir: &Path, folder: &str) -> Outcome {
    let program = dir.join("mnemonic");
    std::os::unix::fs::symlink(script(), &program).unwrap();
    fs::create_dir(dir.join(folder)).unwrap();
    let seed_file = dir.join("seed.txt");
    fs::write(&seed_file, format!("{ABANDON}\n")).unwrap();
    fs::set_permissions(&seed_file, fs::Permissions::from_mode(0o600)).unwrap();
    let put = |name: &str, text: String| fs::write(dir.join(name), text).unwrap();
    let pinned = mnemonic_gui::schema::mnemonic::SCHEMA.pinned_version;
    put("version.out", format!("{pinned}\n"));
    put("bundle.out", bundle().to_string());
    put("verify.out", checks().to_string());
    put("core.out", restore(XPUB, core_payload(XPUB)).to_string());
    put("sparrow.out", restore(XPUB, sparrow_payload(XPUB)).to_string());
    let job = Job {
        shown: look(&seed_file),
        seed_file,
        folder: dir.join(folder),
    };
    let out = run(&job, Ok(program));
    assert_eq!(out.error, None);
    out
}

/// The window on `bundle`, showing that result.
fn window_with(dir: &Path, outcome: Outcome) -> Window {
    let mut h = window(dir);
    h.state_mut().one_click.outcome = Some(outcome);
    h.run();
    h
}

/// The argument of `importdescriptors` as Bitcoin Core's console reads it
/// (`RPCConsole::RPCParseCommandLine`): in double quotes `\"` is `"`, `\\` is
/// `\`, and a backslash before anything else stays.
fn console_argument(command: &str) -> String {
    let quoted = command
        .strip_prefix("importdescriptors \"")
        .unwrap_or_else(|| panic!("not the command: {command}"));
    let mut argument = String::new();
    let mut chars = quoted.chars();
    loop {
        match chars.next().expect("the quote is not closed") {
            '"' => break,
            '\\' => {
                let next = chars.next().expect("a backslash at the end");
                if next != '"' && next != '\\' {
                    argument.push('\\');
                }
                argument.push(next);
            }
            c => argument.push(c),
        }
    }
    assert_eq!(chars.as_str(), "", "text after the argument");
    argument
}

#[test]
fn the_console_button_copies_the_payload_of_the_wallet_file() {
    let dir = tempfile::tempdir().unwrap();
    let outcome = good_run(dir.path(), "out");
    let mut h = window_with(dir.path(), outcome);
    let text = click_copy(&mut h, COPY_CORE).expect("nothing was copied");
    assert!(!text.contains(['\n', '\r']), "more than one line: {text}");
    let file =
        fs::read_to_string(dir.path().join("out/one-click-wallet-bitcoin-core.json")).unwrap();
    assert!(file.trim_end().contains('\n'), "the file should be of many lines");
    let pasted: Value = serde_json::from_str(&console_argument(&text)).unwrap();
    assert_eq!(pasted, serde_json::from_str::<Value>(&file).unwrap());
    for private in ["prv", "ms1", "abandon"] {
        assert!(!text.contains(private), "{private} in {text}");
    }
}

#[test]
fn the_console_button_is_there_only_with_wallet_files() {
    let dir = tempfile::tempdir().unwrap();
    let h = window(dir.path());
    assert!(!has(&h, COPY_CORE), "before a run");
    drop(h);
    let outcome = good_run(dir.path(), "out");
    let mut h = window_with(dir.path(), outcome);
    assert!(has(&h, COPY_CORE), "after a good run");
    click(&mut h, "Clear result");
    assert!(!has(&h, COPY_CORE), "after the result is gone");
    // A run that writes no file: the two files are there already.
    let failed = run(
        &Job {
            seed_file: dir.path().join("seed.txt"),
            folder: dir.path().join("out"),
            shown: look(&dir.path().join("seed.txt")),
        },
        Ok(dir.path().join("mnemonic")),
    );
    assert!(failed.files.is_none() && failed.error.is_some());
    let h = window_with(dir.path(), failed);
    assert!(!has(&h, COPY_CORE), "after a run without files");
}

#[test]
fn the_sparrow_line_names_the_entry_and_its_button() {
    let dir = tempfile::tempdir().unwrap();
    let outcome = good_run(dir.path(), "out");
    let h = window_with(dir.path(), outcome);
    assert!(has(&h, USE_SPARROW));
}

/// The line about Bitcoin Core under a result.
fn core_line(h: &Window) -> String {
    let node = h.get_by_label_contains("In a terminal it is: ");
    node.label().or_else(|| node.value()).expect("a text")
}

#[test]
fn the_core_line_names_the_button_and_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let outcome = good_run(dir.path(), "out");
    let h = window_with(dir.path(), outcome);
    let file = dir.path().join("out/one-click-wallet-bitcoin-core.json");
    assert_eq!(
        core_line(&h),
        format!(
            "To use it, make a new wallet in Bitcoin Core with private keys disabled. Then paste the copied command in Window > Console, with that wallet chosen. In a terminal it is: bitcoin-cli -rpcwallet=NAME importdescriptors \"$(cat '{}')\"",
            file.display()
        )
    );
}

/// The terminal line, run as shown in each shell, with a `bitcoin-cli` that
/// writes down what it got.
#[test]
fn the_terminal_line_works_in_bash_zsh_and_fish() {
    let mut bad = Vec::new();
    for folder in ["plain", "My wallets", "Ann's wallets", "a\\b 'c' $HOME `id` !x"] {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let outcome = good_run(dir, folder);
        let h = window_with(dir, outcome);
        let shown = core_line(&h);
        let (_, line) = shown.split_once("In a terminal it is: ").unwrap();
        let file = fs::read_to_string(
            dir.join(folder).join("one-click-wallet-bitcoin-core.json"),
        )
        .unwrap();
        let cli = dir.join("bitcoin-cli");
        fs::write(&cli, "#!/bin/sh\nprintf '%s\\0' \"$@\" > \"$GOT\"\n").unwrap();
        fs::set_permissions(&cli, fs::Permissions::from_mode(0o700)).unwrap();
        for (shell, alone) in [("bash", "--norc"), ("zsh", "-f"), ("fish", "--no-config")] {
            let got = dir.join(format!("got-{shell}"));
            let status = std::process::Command::new(shell)
                .args([alone, "-c", line])
                .env_clear()
                .env("PATH", format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()))
                .env("HOME", dir)
                .env("XDG_CONFIG_HOME", dir)
                .env("XDG_DATA_HOME", dir)
                .env("GOT", &got)
                .status()
                .unwrap_or_else(|e| panic!("{shell} is required for this test: {e}"));
            let got = fs::read_to_string(&got).unwrap_or_default();
            let want = format!(
                "-rpcwallet=NAME\0importdescriptors\0{}\0",
                file.trim_end_matches('\n')
            );
            if !status.success() || got != want {
                bad.push(format!("{shell} in {folder:?}: {line} gave {got:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn help_step_5_clears_the_result_before_the_folder_is_closed() {
    let texts: Vec<&str> = PARTS
        .iter()
        .map(|p| match p {
            Part::Text(t) => *t,
            Part::Commands(c) => *c,
        })
        .collect();
    let step = texts.iter().position(|t| t.starts_with("5. ")).unwrap();
    assert_eq!(
        texts[step],
        "5. Press \"Clear result\". If you copied the ms1 seed card, copy something else and delete the card from your clipboard history if you have one. Then close the folder. Everything in it is gone for good. If a command says the folder is busy, close the programs that use it and run all three again."
    );
    assert!(texts[step + 1].starts_with("sudo umount /run/seed"));
}
