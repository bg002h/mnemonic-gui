//! `design/SPEC_gui_secret_from_file.md` §7 widget tests 10-18, 23 and 24:
//! "Load from file…" driven through the production widgets inside an
//! `egui_kittest::Harness`, with a stub `PathPicker` and a ctx-installed fake
//! reader. No native dialog opens and no real file is read here.
//!
//! Public test vectors only (the BIP-39 all-`abandon` phrase, `ms vectors`
//! cards, the BIP-32 test-vector xprv). Failure messages carry no field text.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::accesskit::Role;
use egui_kittest::kittest::{by, Node, Queryable};
use egui_kittest::Harness;

use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::card_intake::{self, INTAKE_KEY};
use mnemonic_gui::form::path_picker::{
    dialog_title, install_path_picker, PathPicker, PickPurpose, PickReply, PickRequest,
};
use mnemonic_gui::form::secret_file::{
    off_linux_line, install_os_override, install_reader_start_hook, install_secret_reader, is_pending,
    shown_note, LoadKey, CANCEL_ALL_LABEL, CANCEL_LABEL, CONFIRM_CLOSED_NOTE,
    LOADED_NOTE, LOAD_LABEL, PARKED_CAP, PENDING_BLOCK, STALE_NOTE,
};
use mnemonic_gui::form::secret_file_read::LoadError;
use mnemonic_gui::form::secret_widget::{reveal_field_key, revealed_field, SecretLineEdit};
use mnemonic_gui::form::slot_model::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::form::{card_intake_widget, channels, slot_editor};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::redact_for_persistence;
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema, SubcommandSchema};
use zeroize::Zeroizing;

use crate::ui_harness;

const PHRASE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const MS_A: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MS_C: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqke34pjrgn5p6k";
const XPRV: &str = "xprv9s21ZrQH143K3GJpoapnV8SFfukcVBSfeCficPSGfubmSFDxo1kuHnLisriDvSnRRuL2Qrg5ggqHKNVpxR86QEC8w35uxmGoggxtQTPvfUu";
/// The path the stub picker answers: never a real file (the fake reader
/// ignores it), and its parts must never be persisted.
const PICKED: &str = "/stub-dir-secretload/secret-file-name.txt";

// ─── the stub picker and fake readers ────────────────────────────────────────

/// Records each request; answers `PICKED` at once, or holds the reply.
#[derive(Default)]
struct Stub {
    hold: bool,
    requests: Mutex<Vec<PickRequest>>,
    held: Mutex<Option<PickReply>>,
}

impl Stub {
    fn answering() -> Arc<Stub> {
        Arc::new(Stub::default())
    }
    fn holding() -> Arc<Stub> {
        Arc::new(Stub {
            hold: true,
            ..Default::default()
        })
    }
    fn release(&self) {
        let reply = self.held.lock().unwrap().take().expect("no dialog held");
        reply(Some(PathBuf::from(PICKED)));
    }
}

impl PathPicker for Stub {
    fn pick(&self, req: PickRequest, reply: PickReply) {
        self.requests.lock().unwrap().push(req);
        if self.hold {
            *self.held.lock().unwrap() = Some(reply);
        } else {
            reply(Some(PathBuf::from(PICKED)));
        }
    }
}

/// A reader returning `bytes`, counting its calls; with `gate`, it blocks
/// until the test sends on the gate.
struct Fake {
    bytes: Vec<u8>,
    calls: AtomicUsize,
    gate: Option<Mutex<Receiver<()>>>,
}

impl Fake {
    fn returning(bytes: &[u8]) -> Arc<Fake> {
        Arc::new(Fake {
            bytes: bytes.to_vec(),
            calls: AtomicUsize::new(0),
            gate: None,
        })
    }
    fn blocking(bytes: &[u8]) -> (Arc<Fake>, Sender<()>) {
        let (tx, rx) = channel();
        (
            Arc::new(Fake {
                bytes: bytes.to_vec(),
                calls: AtomicUsize::new(0),
                gate: Some(Mutex::new(rx)),
            }),
            tx,
        )
    }
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

fn install<S>(h: &Harness<'_, S>, picker: Arc<Stub>, reader: Arc<Fake>) {
    install_path_picker(&h.ctx, picker);
    install_secret_reader(
        &h.ctx,
        Arc::new(move |_path: PathBuf| {
            reader.calls.fetch_add(1, Ordering::SeqCst);
            if let Some(g) = &reader.gate {
                let _ = g.lock().unwrap().recv_timeout(Duration::from_secs(20));
            }
            Ok::<_, LoadError>(Zeroizing::new(reader.bytes.clone()))
        }),
    );
}

/// Step frames until `done` holds (the reader runs on its own thread).
fn settle<S>(h: &mut Harness<'_, S>, what: &str, mut done: impl FnMut(&Harness<'_, S>) -> bool) {
    let t = Instant::now();
    loop {
        h.step();
        if done(h) {
            h.run();
            return;
        }
        assert!(t.elapsed() < Duration::from_secs(10), "{what}: timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn click_load<S>(h: &mut Harness<'_, S>) {
    h.get_by_label(LOAD_LABEL).click();
    // A fixed number of frames: the reader thread's repaint may land in any.
    h.run_steps(3);
}

// ─── form helpers ────────────────────────────────────────────────────────────

fn sub(schema: &'static Schema, name: &str) -> &'static SubcommandSchema {
    schema.subcommands.iter().find(|s| s.name == name).unwrap()
}

fn rows_of(st: &FormState, key: &str) -> Vec<String> {
    st.secret_widgets
        .get(key)
        .map(|r| r.iter().map(|w| w.as_string().to_string()).collect())
        .unwrap_or_default()
}

fn composite(st: &FormState, flag: &str) -> (String, String) {
    st.values
        .iter()
        .find(|(k, _)| k == flag)
        .map(|(_, v)| match v {
            FlagValue::NodeValueComposite { node, value } => (node.clone(), value.clone()),
            _ => panic!("{flag}: not a composite"),
        })
        .expect("composite present")
}

fn none(_: &str) -> Option<String> {
    None
}

fn plan_of(
    schema: &'static Schema,
    sub_name: &str,
    st: &FormState,
) -> Result<channels::RunPlan, channels::Refusal> {
    channels::plan(schema, sub(schema, sub_name), st, &none, "linux")
}

/// The two plans are equal. Never prints them: a plan holds the value.
fn same_plan(
    what: &str,
    a: Result<channels::RunPlan, channels::Refusal>,
    b: Result<channels::RunPlan, channels::Refusal>,
) {
    assert!(
        a == b,
        "{what}: the loaded value's plan differs from the typed value's"
    );
}

fn flag_harness(
    tab: CliTab,
    sub_name: &str,
    flag: &str,
    st: FormState,
) -> Harness<'static, FormState> {
    let s = ui_harness::sub_of(tab, sub_name);
    let f = ui_harness::flag_of(s, flag);
    ui_harness::render_flag_harness(tab, s, f, st)
}

fn slot_harness(sub_name: &'static str, st: FormState) -> Harness<'static, FormState> {
    Harness::new_ui_state(
        move |ui, st: &mut FormState| {
            slot_editor::render_keyed(ui, &mut st.slots, None, "mnemonic", sub_name)
        },
        st,
    )
}

fn intake_harness(st: FormState) -> Harness<'static, FormState> {
    let s = sub(&schema::mnemonic::SCHEMA, "inspect");
    Harness::new_ui_state(
        move |ui, st: &mut FormState| card_intake_widget::render(ui, "mnemonic", s, st),
        st,
    )
}

fn slots(rows: &[(u8, SlotSubkey, &str)]) -> FormState {
    FormState {
        slots: SlotState {
            rows: rows
                .iter()
                .map(|(i, k, v)| SlotRow {
                    index: *i,
                    subkey: *k,
                    value: v.to_string(),
                })
                .collect(),
        },
        ..FormState::default()
    }
}

fn convert_from(node: &str, value: &str) -> FormState {
    FormState::from_pairs(vec![(
        "--from",
        FlagValue::NodeValueComposite {
            node: node.into(),
            value: value.into(),
        },
    )])
}

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Mnemonic,
    }
}

fn app(tab: CliTab, sub_name: &str, st: FormState) -> Harness<'static, MnemonicGuiApp> {
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub_name.to_string());
    app.form_state
        .insert(format!("{}:{sub_name}", tab.bin_name()), st);
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

fn app_form<'a>(h: &'a Harness<'_, MnemonicGuiApp>, key: &str) -> &'a FormState {
    h.state().form_state.get(key).expect("form state")
}

fn texts<S>(h: &Harness<'_, S>) -> String {
    h.query_all(egui_kittest::kittest::By::new())
        .filter_map(|n| n.value().or_else(|| n.label()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn shown_count<S>(h: &Harness<'_, S>) -> usize {
    h.query_all_by_role(Role::TextInput).count()
}

// ─── 10 ──────────────────────────────────────────────────────────────────────

#[test]
fn load_fills_every_site_kind() {
    let file = format!("{PHRASE}\n");

    // Scalar secret Text: ms encode --phrase.
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    install(&h, Stub::answering(), Fake::returning(file.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "scalar", |h| {
        rows_of(h.state(), "--phrase") == [PHRASE]
    });
    assert_eq!(shown_count(&h), 1, "scalar: the loaded seed is visible");
    let mut typed = FormState::default();
    typed
        .secret_widgets
        .insert("--phrase".into(), vec![SecretLineEdit::from_text(PHRASE)]);
    same_plan(
        "scalar",
        plan_of(&schema::ms::SCHEMA, "encode", h.state()),
        plan_of(&schema::ms::SCHEMA, "encode", &typed),
    );
    assert_eq!(
        shown_note(&h.ctx, &LoadKey::new("ms", "encode", "--phrase", 0)).as_deref(),
        Some(LOADED_NOTE)
    );

    // Repeating secret row: slip39-combine --share (required: one row seeded).
    let mut h = flag_harness(
        CliTab::Mnemonic,
        "slip39-combine",
        "--share",
        FormState::default(),
    );
    install(&h, Stub::answering(), Fake::returning(b"share-one\r\n"));
    click_load(&mut h);
    settle(&mut h, "repeating", |h| {
        rows_of(h.state(), "--share") == ["share-one"]
    });
    assert_eq!(shown_count(&h), 1);
    let mut typed = FormState::default();
    typed.secret_widgets.insert(
        "--share".into(),
        vec![SecretLineEdit::from_text("share-one")],
    );
    same_plan(
        "repeating",
        plan_of(&schema::mnemonic::SCHEMA, "slip39-combine", h.state()),
        plan_of(&schema::mnemonic::SCHEMA, "slip39-combine", &typed),
    );

    // Positional row: ms decode's ms1 (the app window renders positionals).
    let mut h = app(CliTab::Ms, "decode", FormState::default());
    install(&h, Stub::answering(), Fake::returning(MS_A.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "positional", |h| {
        rows_of(app_form(h, "ms:decode"), "positional:ms1") == [MS_A]
    });
    let mut typed = FormState::default();
    typed.secret_widgets.insert(
        "positional:ms1".into(),
        vec![SecretLineEdit::from_text(MS_A)],
    );
    // The same value typed, through the same app window (it seeds the
    // form's defaults the same way).
    let mut ht = app(CliTab::Ms, "decode", typed);
    ht.run();
    same_plan(
        "positional",
        plan_of(&schema::ms::SCHEMA, "decode", app_form(&h, "ms:decode")),
        plan_of(&schema::ms::SCHEMA, "decode", app_form(&ht, "ms:decode")),
    );

    // Intake row: mnemonic inspect.
    let mut h = intake_harness(FormState::default());
    install(
        &h,
        Stub::answering(),
        Fake::returning(format!("{MS_A}\n").as_bytes()),
    );
    click_load(&mut h);
    settle(&mut h, "intake", |h| {
        rows_of(h.state(), INTAKE_KEY) == [MS_A]
    });
    assert_eq!(shown_count(&h), 1);
    let typed = {
        let mut st = FormState::default();
        st.secret_widgets
            .insert(INTAKE_KEY.into(), vec![SecretLineEdit::from_text(MS_A)]);
        st
    };
    same_plan(
        "intake",
        plan_of(&schema::mnemonic::SCHEMA, "inspect", h.state()),
        plan_of(&schema::mnemonic::SCHEMA, "inspect", &typed),
    );

    // Secret slot row: bundle @0.phrase.
    let mut h = slot_harness("bundle", slots(&[(0, SlotSubkey::Phrase, "")]));
    install(&h, Stub::answering(), Fake::returning(file.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "slot", |h| h.state().slots.rows[0].value == PHRASE);
    assert_eq!(shown_count(&h), 1);
    same_plan(
        "slot",
        plan_of(&schema::mnemonic::SCHEMA, "bundle", h.state()),
        plan_of(
            &schema::mnemonic::SCHEMA,
            "bundle",
            &slots(&[(0, SlotSubkey::Phrase, PHRASE)]),
        ),
    );

    // Secret composite: convert --from phrase=.
    let mut h = flag_harness(
        CliTab::Mnemonic,
        "convert",
        "--from",
        convert_from("phrase", ""),
    );
    install(&h, Stub::answering(), Fake::returning(file.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "composite", |h| {
        composite(h.state(), "--from").1 == PHRASE
    });
    assert_eq!(shown_count(&h), 1);
    same_plan(
        "composite",
        plan_of(&schema::mnemonic::SCHEMA, "convert", h.state()),
        plan_of(
            &schema::mnemonic::SCHEMA,
            "convert",
            &convert_from("phrase", PHRASE),
        ),
    );
}

// ─── 11 ──────────────────────────────────────────────────────────────────────

#[test]
fn request_carries_no_secret() {
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "--phrase".into(),
        vec![SecretLineEdit::from_text("/home/user/wallet/secret.txt")],
    );
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", st);
    let stub = Stub::holding();
    install(&h, stub.clone(), Fake::returning(b"x"));
    click_load(&mut h);
    let reqs = stub.requests.lock().unwrap().clone();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].purpose, PickPurpose::SecretLoad);
    assert_eq!(
        reqs[0].dialog,
        mnemonic_gui::schema::PathDialog::Open,
        "a secret load must ask for an existing file"
    );
    assert_eq!(
        reqs[0].start_dir, None,
        "the field's text reached the dialog"
    );
    assert_eq!(
        reqs[0].file_name, None,
        "the field's text reached the dialog"
    );
    assert_eq!(reqs[0].flag, "--phrase");
    assert_eq!(dialog_title(&reqs[0]), "Choose the file holding --phrase");

    // Composite and slot too.
    let mut h = flag_harness(
        CliTab::Mnemonic,
        "convert",
        "--from",
        convert_from("phrase", "/some/dir/name.txt"),
    );
    let stub = Stub::holding();
    install(&h, stub.clone(), Fake::returning(b"x"));
    click_load(&mut h);
    let r = stub.requests.lock().unwrap()[0].clone();
    assert_eq!(
        (r.start_dir, r.file_name, r.purpose),
        (None, None, PickPurpose::SecretLoad)
    );
}

// ─── 12 ──────────────────────────────────────────────────────────────────────

/// 12a: the field is edited while the file loads.
#[test]
fn stale_answer_is_dropped_on_edit() {
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake.clone());
    click_load(&mut h);
    let key = LoadKey::new("ms", "encode", "--phrase", 0);
    assert!(is_pending(&h.ctx, &key));
    h.state_mut().secret_widgets.get_mut("--phrase").unwrap()[0] =
        SecretLineEdit::from_text("typed meanwhile");
    h.run();
    gate.send(()).unwrap();
    settle(&mut h, "12a", |h| !is_pending(&h.ctx, &key));
    assert_eq!(rows_of(h.state(), "--phrase"), ["typed meanwhile"]);
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
    assert!(texts(&h).contains(STALE_NOTE), "the note is not shown");
}

/// 12a, same length (whole-diff review M2): an edit that keeps the length is
/// caught by the keyed hash alone.
#[test]
fn stale_answer_is_dropped_on_a_same_length_edit() {
    let mut st = FormState::default();
    st.secret_widgets
        .insert("--phrase".into(), vec![SecretLineEdit::from_text("abc")]);
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", st);
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    let key = LoadKey::new("ms", "encode", "--phrase", 0);
    assert!(is_pending(&h.ctx, &key));
    h.state_mut().secret_widgets.get_mut("--phrase").unwrap()[0] = SecretLineEdit::from_text("abd");
    h.run();
    gate.send(()).unwrap();
    settle(&mut h, "12a same length", |h| !is_pending(&h.ctx, &key));
    assert_eq!(
        rows_of(h.state(), "--phrase"),
        ["abd"],
        "the answer was applied"
    );
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
}

/// 12b: the field becomes disabled while the file loads.
#[test]
fn stale_answer_is_dropped_when_disabled() {
    struct Cell {
        st: FormState,
        enabled: bool,
    }
    let s = ui_harness::sub_of(CliTab::Ms, "encode");
    let f = ui_harness::flag_of(s, "--phrase");
    let mut h = Harness::new_ui_state(
        move |ui, c: &mut Cell| {
            ui.add_enabled_ui(c.enabled, |ui| {
                mnemonic_gui::form::widget::render_with_dispatch(
                    ui,
                    CliTab::Ms,
                    "encode",
                    f,
                    &mut c.st,
                    &[],
                )
            });
        },
        Cell {
            st: FormState::default(),
            enabled: true,
        },
    );
    let _ = s;
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    h.state_mut().enabled = false;
    h.run();
    gate.send(()).unwrap();
    let key = LoadKey::new("ms", "encode", "--phrase", 0);
    settle(&mut h, "12b", |h| !is_pending(&h.ctx, &key));
    assert_eq!(rows_of(&h.state().st, "--phrase"), [""]);
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
}

/// 12c: a slot ✖ on an earlier row, with the lock bypassed (the row is removed
/// straight from the state): the fingerprint still catches it.
#[test]
fn stale_answer_is_dropped_after_an_earlier_slot_is_removed() {
    let st = slots(&[
        (0, SlotSubkey::Phrase, ""),
        (1, SlotSubkey::Phrase, ""),
        (2, SlotSubkey::Phrase, ""),
    ]);
    let mut h = slot_harness("bundle", st);
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake);
    h.get_all_by_label(LOAD_LABEL)
        .nth(1)
        .expect("row 1's Load")
        .click();
    h.run();
    let key = LoadKey::new("mnemonic", "bundle", "slot", 1);
    assert!(is_pending(&h.ctx, &key));
    mnemonic_gui::form::slot_model::remove_row(&mut h.state_mut().slots, 0);
    h.run();
    gate.send(()).unwrap();
    settle(&mut h, "12c", |h| !is_pending(&h.ctx, &key));
    assert!(
        h.state().slots.rows.iter().all(|r| r.value.is_empty()),
        "the answer landed in a row that moved"
    );
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
}

/// 12d: the row's `@N` is changed while the file loads.
#[test]
fn stale_answer_is_dropped_after_at_n_changes() {
    let mut h = slot_harness("bundle", slots(&[(0, SlotSubkey::Phrase, "")]));
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    h.state_mut().slots.rows[0].index = 3;
    h.run();
    gate.send(()).unwrap();
    let key = LoadKey::new("mnemonic", "bundle", "slot", 0);
    settle(&mut h, "12d", |h| !is_pending(&h.ctx, &key));
    assert!(h.state().slots.rows[0].value.is_empty());
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
}

/// 12e: a secret→secret switch: phrase→ms1 on a slot, phrase→xprv on a
/// composite.
#[test]
fn stale_answer_is_dropped_after_a_secret_kind_switch() {
    let mut h = slot_harness("bundle", slots(&[(0, SlotSubkey::Phrase, "")]));
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    h.state_mut().slots.rows[0].subkey = SlotSubkey::Ms1;
    h.run();
    gate.send(()).unwrap();
    let key = LoadKey::new("mnemonic", "bundle", "slot", 0);
    settle(&mut h, "12e slot", |h| !is_pending(&h.ctx, &key));
    assert!(h.state().slots.rows[0].value.is_empty());
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));

    let mut h = flag_harness(
        CliTab::Mnemonic,
        "convert",
        "--from",
        convert_from("phrase", ""),
    );
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    for (k, v) in h.state_mut().values.iter_mut() {
        if k == "--from" {
            *v = FlagValue::NodeValueComposite {
                node: "xprv".into(),
                value: String::new(),
            };
        }
    }
    h.run();
    gate.send(()).unwrap();
    let key = LoadKey::new("mnemonic", "convert", "--from", 0);
    settle(&mut h, "12e composite", |h| !is_pending(&h.ctx, &key));
    assert_eq!(
        composite(h.state(), "--from"),
        ("xprv".into(), String::new())
    );
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
}

/// 12f: an intake sort while the file loads (the Sort button is locked, so
/// the sort runs straight on the state).
#[test]
fn stale_answer_is_dropped_after_an_intake_sort() {
    let mut st = FormState::default();
    st.secret_widgets
        .insert(INTAKE_KEY.into(), vec![SecretLineEdit::from_text(MS_C)]);
    let mut h = intake_harness(st);
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    let s = sub(&schema::mnemonic::SCHEMA, "inspect");
    card_intake::sort_into_fields("mnemonic", s, h.state_mut()).expect("sorts");
    h.run();
    gate.send(()).unwrap();
    let key = card_intake_widget::load_key("mnemonic", "inspect", 0);
    settle(&mut h, "12f", |h| !is_pending(&h.ctx, &key));
    assert_eq!(rows_of(h.state(), "--ms1"), [MS_C]);
    assert!(
        !rows_of(h.state(), INTAKE_KEY).iter().any(|r| r == MS_A),
        "the answer landed after the sort"
    );
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
}

// ─── 13 ──────────────────────────────────────────────────────────────────────

#[test]
fn load_clears_reveal_latch_and_undo_state() {
    let mut h = flag_harness(CliTab::Mnemonic, "convert", "--passphrase", FormState::default());
    install(&h, Stub::answering(), Fake::returning(PHRASE.as_bytes()));
    let key = LoadKey::new("mnemonic", "convert", "--passphrase", 0);
    let id = key.field_id();
    h.state_mut().secret_widgets.get_mut("--passphrase").unwrap()[0] =
        SecretLineEdit::from_text("old typed");
    h.run();
    h.ctx.data_mut(|d| d.insert_temp(reveal_field_key(), id));
    // `has_undo(current)` is true when an undo point differs from `current`.
    let undo_point = (
        egui::text::CCursorRange::default(),
        "earlier text".to_string(),
    );
    let before = (egui::text::CCursorRange::default(), "old typed".to_string());
    let after = (egui::text::CCursorRange::default(), PHRASE.to_string());
    {
        let mut st = egui::text_edit::TextEditState::load(&h.ctx, id).expect("field state");
        let mut u = st.undoer();
        u.add_undo(&undo_point);
        st.set_undoer(u);
        st.store(&h.ctx, id);
    }
    assert!(egui::text_edit::TextEditState::load(&h.ctx, id)
        .is_some_and(|s| s.undoer().has_undo(&before)));
    // The latch keeps the field revealed until the load.
    h.run();
    assert_eq!(revealed_field(&h.ctx), Some(id));
    click_load(&mut h);
    settle(&mut h, "13", |h| rows_of(h.state(), "--passphrase") == [PHRASE]);
    assert_eq!(revealed_field(&h.ctx), None, "the latch survived the load");
    assert!(
        !egui::text_edit::TextEditState::load(&h.ctx, id)
            .is_some_and(|s| s.undoer().has_undo(&after)),
        "the field's undo ring survived the load"
    );
    assert_eq!(
        h.query_all_by_role(Role::PasswordInput).count(),
        1,
        "the loaded passphrase is masked again"
    );
}

// ─── 14 ──────────────────────────────────────────────────────────────────────

fn assert_disabled<S>(h: &Harness<'_, S>, label: &str, what: &str) {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    assert!(!all.is_empty(), "{what}: no `{label}`");
    for n in all {
        assert!(
            n.is_disabled(),
            "{what}: `{label}` is enabled while a load is pending"
        );
    }
}

fn assert_enabled<S>(h: &Harness<'_, S>, label: &str, what: &str) {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    assert!(!all.is_empty(), "{what}: no `{label}`");
    for n in all {
        assert!(!n.is_disabled(), "{what}: `{label}` is disabled");
    }
}

#[test]
fn locks_while_pending() {
    // Secret repeating rows: + add and ✖.
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "--share".into(),
        vec![SecretLineEdit::new(), SecretLineEdit::new()],
    );
    let mut h = flag_harness(CliTab::Mnemonic, "slip39-combine", "--share", st);
    let (fake, gate) = Fake::blocking(b"s");
    install(&h, Stub::answering(), fake);
    assert_enabled(&h, "+ add", "repeating");
    h.get_all_by_label(LOAD_LABEL).nth(1).unwrap().click();
    h.run();
    assert_disabled(&h, "+ add", "repeating");
    assert_disabled(&h, "✖", "repeating");
    gate.send(()).unwrap();
    let key = LoadKey::new("mnemonic", "slip39-combine", "--share", 1);
    settle(&mut h, "14 repeating", |h| !is_pending(&h.ctx, &key));
    assert_enabled(&h, "+ add", "repeating after");
    assert_enabled(&h, "✖", "repeating after");

    // A NON-secret repeating flag on the same form is locked too.
    struct Two {
        st: FormState,
    }
    let s = ui_harness::sub_of(CliTab::Mnemonic, "import-wallet");
    let ms1 = ui_harness::flag_of(s, "--ms1");
    let other = s
        .flags
        .iter()
        .find(|f| f.repeating && !mnemonic_gui::secrets::flag_is_secret(f))
        .expect("import-wallet has a public repeating flag");
    let mut st = FormState::default();
    st.secret_widgets
        .insert("--ms1".into(), vec![SecretLineEdit::new()]);
    let mut h = Harness::new_ui_state(
        move |ui, t: &mut Two| {
            for f in [ms1, other] {
                mnemonic_gui::form::widget::render_with_dispatch(
                    ui,
                    CliTab::Mnemonic,
                    "import-wallet",
                    f,
                    &mut t.st,
                    &[],
                );
            }
        },
        Two { st },
    );
    let (fake, gate) = Fake::blocking(b"s");
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    assert_disabled(&h, "+ add", "public repeating");
    gate.send(()).unwrap();
    let key = LoadKey::new("mnemonic", "import-wallet", "--ms1", 0);
    settle(&mut h, "14 public", |h| !is_pending(&h.ctx, &key));
    assert_enabled(&h, "+ add", "public repeating after");

    // Slot editor: ✖, + Add slot and @N.
    let mut h = slot_harness(
        "bundle",
        slots(&[(0, SlotSubkey::Phrase, ""), (1, SlotSubkey::Xpub, "")]),
    );
    let (fake, gate) = Fake::blocking(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    assert_disabled(&h, "✖", "slot");
    assert_disabled(&h, "+ Add slot", "slot");
    for n in h.query_all_by_role(Role::SpinButton) {
        assert!(
            n.is_disabled(),
            "slot: @N is editable while a load is pending"
        );
    }
    gate.send(()).unwrap();
    let key = LoadKey::new("mnemonic", "bundle", "slot", 0);
    settle(&mut h, "14 slot", |h| !is_pending(&h.ctx, &key));
    assert_enabled(&h, "+ Add slot", "slot after");

    // Intake: + add, ✖ and Sort.
    let mut st = FormState::default();
    st.secret_widgets.insert(
        INTAKE_KEY.into(),
        vec![SecretLineEdit::new(), SecretLineEdit::new()],
    );
    let mut h = intake_harness(st);
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake);
    h.get_all_by_label(LOAD_LABEL).next().unwrap().click();
    h.run();
    assert_disabled(&h, "+ add", "intake");
    assert_disabled(&h, "✖", "intake");
    assert_disabled(&h, card_intake_widget::SORT_LABEL, "intake");
    gate.send(()).unwrap();
    let key = card_intake_widget::load_key("mnemonic", "inspect", 0);
    settle(&mut h, "14 intake", |h| !is_pending(&h.ctx, &key));
    assert_enabled(&h, card_intake_widget::SORT_LABEL, "intake after");

    // Positional rows (app window): ✖ and "+ add shares".
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "positional:shares".into(),
        vec![SecretLineEdit::new(), SecretLineEdit::new()],
    );
    let mut h = app(CliTab::Ms, "combine", st);
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake);
    h.get_all_by_label(LOAD_LABEL).next().unwrap().click();
    h.run();
    assert_disabled(&h, "✖", "positional");
    assert_disabled(&h, "+ add shares", "positional");
    gate.send(()).unwrap();
    let key = LoadKey::new("ms", "combine", "positional:shares", 0);
    settle(&mut h, "14 positional", |h| !is_pending(&h.ctx, &key));
    assert_enabled(&h, "+ add shares", "positional after");
}

// ─── 15 ──────────────────────────────────────────────────────────────────────

#[test]
fn cancel_before_the_dialog_answers_never_reads() {
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    let stub = Stub::holding();
    let fake = Fake::returning(PHRASE.as_bytes());
    install(&h, stub.clone(), fake.clone());
    click_load(&mut h);
    let key = LoadKey::new("ms", "encode", "--phrase", 0);
    assert!(is_pending(&h.ctx, &key));
    h.get_by_label(CANCEL_LABEL).click();
    h.run();
    assert!(!is_pending(&h.ctx, &key));
    // The dialog answers after the Cancel: nothing is read.
    stub.release();
    for _ in 0..20 {
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
    assert_eq!(fake.calls(), 0, "the file was read after Cancel");
    assert_eq!(rows_of(h.state(), "--phrase"), [""]);
    assert!(!h.get_by_label(LOAD_LABEL).is_disabled());
}

/// 15a, reader side (whole-diff review M3): a cancel that lands after the
/// dialog answered, before the reader thread opens the file, never reads.
#[test]
fn cancel_after_the_dialog_answers_never_reads() {
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    let fake = Fake::returning(PHRASE.as_bytes());
    install(&h, Stub::answering(), fake.clone());
    let reg = mnemonic_gui::form::secret_file::registry(&h.ctx);
    let hooked = Arc::new(AtomicUsize::new(0));
    let seen = hooked.clone();
    install_reader_start_hook(
        &h.ctx,
        Arc::new(move || {
            reg.cancel_on_form("ms", "encode");
            seen.fetch_add(1, Ordering::SeqCst);
        }),
    );
    click_load(&mut h);
    settle(&mut h, "15a reader", |h| {
        hooked.load(Ordering::SeqCst) == 1
            && h.query_by_label(LOAD_LABEL)
                .is_some_and(|n| !n.is_disabled())
    });
    assert_eq!(fake.calls(), 0, "the reader ran after the cancel");
    assert_eq!(rows_of(h.state(), "--phrase"), [""]);
}

#[test]
fn a_blocked_read_leaves_the_ui_live() {
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "positional:shares".into(),
        vec![SecretLineEdit::new(), SecretLineEdit::new()],
    );
    let mut h = app(CliTab::Ms, "combine", st);
    h.run();
    let before = |h: &Harness<'static, MnemonicGuiApp>| {
        [
            h.get_by_label("Run").is_disabled(),
            h.get_by_label("Copy command (POSIX)").is_disabled(),
            h.get_by_label("Copy command (Windows)").is_disabled(),
        ]
    };
    let baseline = before(&h);
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake.clone());
    h.get_all_by_label(LOAD_LABEL).next().unwrap().click();
    h.run();
    let key = LoadKey::new("ms", "combine", "positional:shares", 0);
    let t = Instant::now();
    while fake.calls() == 0 {
        assert!(
            t.elapsed() < Duration::from_secs(10),
            "the reader never ran"
        );
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    // The reader is blocked; frames keep running.
    for _ in 0..5 {
        h.step();
    }
    assert!(is_pending(&h.ctx, &key));
    assert_eq!(
        before(&h),
        [true, true, true],
        "Run/Copy enabled while pending"
    );
    h.get_by_label(CANCEL_LABEL).click();
    h.run();
    // Parked: only that field's Load stays disabled.
    assert!(!is_pending(&h.ctx, &key));
    let loads: Vec<bool> = h
        .get_all_by_label(LOAD_LABEL)
        .map(|n| n.is_disabled())
        .collect();
    assert_eq!(
        loads,
        [true, false],
        "parked: the wrong Load buttons are disabled"
    );
    assert_eq!(before(&h), baseline, "parked: Run/Copy still blocked");
    assert_enabled(&h, "+ add shares", "parked");
    assert_enabled(&h, "✖", "parked");
    assert!(!texts(&h).contains(PENDING_BLOCK));
    // The reader returns late: its answer is dropped and Load comes back.
    gate.send(()).unwrap();
    settle(&mut h, "15b", |h| {
        h.get_all_by_label(LOAD_LABEL).all(|n| !n.is_disabled())
    });
    assert_eq!(
        rows_of(app_form(&h, "ms:combine"), "positional:shares"),
        ["", ""],
        "the late answer was applied"
    );
}

// ─── 16 ──────────────────────────────────────────────────────────────────────

#[test]
fn no_paste_warn_on_load() {
    let long = "a".repeat(400);
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    install(&h, Stub::answering(), Fake::returning(long.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "16", |h| {
        rows_of(h.state(), "--phrase") == [long.clone()]
    });
    let raised = h
        .ctx
        .data(|d| d.get_temp::<bool>(mnemonic_gui::form::secret_widget::paste_warn_id()));
    assert_eq!(raised, None, "a load raised the paste warning");
}

#[test]
fn run_confirm_still_fires() {
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    install(&h, Stub::answering(), Fake::returning(PHRASE.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "16b", |h| {
        rows_of(h.state(), "--phrase") == [PHRASE]
    });
    assert!(mnemonic_gui::secrets::should_confirm_run(
        sub(&schema::ms::SCHEMA, "encode"),
        h.state()
    ));
}

// ─── 17 ──────────────────────────────────────────────────────────────────────

fn persisted(st: &FormState) -> String {
    serde_json::to_string(&redact_for_persistence(st)).expect("serializes")
}

fn assert_clean(what: &str, json: &str, value: &str) {
    assert!(!json.contains(value), "{what}: the loaded value persisted");
    for part in ["stub-dir-secretload", "secret-file-name"] {
        assert!(!json.contains(part), "{what}: the path persisted");
    }
}

#[test]
fn nothing_persists() {
    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    install(&h, Stub::answering(), Fake::returning(PHRASE.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "17 scalar", |h| {
        rows_of(h.state(), "--phrase") == [PHRASE]
    });
    assert_clean("scalar", &persisted(h.state()), PHRASE);

    let mut h = slot_harness("bundle", slots(&[(0, SlotSubkey::Phrase, "")]));
    install(&h, Stub::answering(), Fake::returning(PHRASE.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "17 slot", |h| {
        h.state().slots.rows[0].value == PHRASE
    });
    assert_clean("slot", &persisted(h.state()), PHRASE);

    let mut h = flag_harness(
        CliTab::Mnemonic,
        "convert",
        "--from",
        convert_from("phrase", ""),
    );
    install(&h, Stub::answering(), Fake::returning(PHRASE.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "17 composite", |h| {
        composite(h.state(), "--from").1 == PHRASE
    });
    assert_clean("composite", &persisted(h.state()), PHRASE);

    let mut h = intake_harness(FormState::default());
    install(&h, Stub::answering(), Fake::returning(MS_A.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "17 intake", |h| {
        rows_of(h.state(), INTAKE_KEY) == [MS_A]
    });
    assert_clean("intake", &persisted(h.state()), MS_A);

    let mut h = app(CliTab::Ms, "decode", FormState::default());
    install(&h, Stub::answering(), Fake::returning(MS_A.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "17 positional", |h| {
        rows_of(app_form(h, "ms:decode"), "positional:ms1") == [MS_A]
    });
    assert_clean("positional", &persisted(app_form(&h, "ms:decode")), MS_A);

    // Nothing in the load modules writes persisted egui memory.
    for src in [
        include_str!("../../src/form/secret_file.rs"),
        include_str!("../../src/form/secret_file_read.rs"),
    ] {
        assert!(
            !src.contains("insert_persisted"),
            "a load module persists egui data"
        );
        assert!(
            !src.contains("get_persisted_mut_or"),
            "a load module persists egui data"
        );
    }
    // eframe is built without its `persistence` feature, so egui memory is
    // never written to disk at all.
    let manifest: toml::Value = include_str!("../../Cargo.toml").parse().expect("Cargo.toml");
    let eframe = &manifest["dependencies"]["eframe"];
    assert_eq!(eframe["default-features"].as_bool(), Some(false));
    let features: Vec<&str> = eframe["features"]
        .as_array()
        .expect("eframe features")
        .iter()
        .filter_map(|f| f.as_str())
        .collect();
    assert!(
        !features.contains(&"persistence"),
        "eframe gained persistence"
    );
}

// ─── 18 ──────────────────────────────────────────────────────────────────────

#[test]
fn no_load_button_off_scope() {
    let none_shown = |n: usize, what: &str| assert_eq!(n, 0, "{what}: a Load button is shown");
    let count = |h: &Harness<'_, FormState>| h.query_all_by_label(LOAD_LABEL).count();

    // A slot on xpub.
    let mut h = slot_harness("bundle", slots(&[(0, SlotSubkey::Xpub, "")]));
    h.run();
    none_shown(count(&h), "xpub slot");
    // A composite on xpub.
    let mut h = flag_harness(
        CliTab::Mnemonic,
        "convert",
        "--from",
        convert_from("xpub", ""),
    );
    h.run();
    none_shown(count(&h), "xpub composite");
    // Every non-secret scalar Text flag of the mnemonic tab.
    for s in schema::mnemonic::SCHEMA.subcommands {
        for f in s.flags.iter().filter(|f| {
            matches!(f.kind, schema::FlagKind::Text)
                && !f.repeating
                && !mnemonic_gui::secrets::flag_is_secret(f)
        }) {
            let mut h =
                ui_harness::render_flag_harness(CliTab::Mnemonic, s, f, FormState::default());
            h.run();
            assert_eq!(
                count(&h),
                0,
                "{} {}: a Load button is shown",
                s.name,
                f.name
            );
        }
    }
    // §1.2: restore --from ms1=… (visible, handled as a secret).
    let mut h = flag_harness(
        CliTab::Mnemonic,
        "restore",
        "--from",
        FormState::from_pairs(vec![("--from", FlagValue::Text(format!("ms1={MS_A}")))]),
    );
    h.run();
    assert_eq!(
        shown_count(&h),
        1,
        "the restore --from field is not visible"
    );
    none_shown(count(&h), "restore --from ms1=");
    // §1.2: an md field holding an xprv (visible, handled as a secret).
    let mut h = flag_harness(
        CliTab::Md,
        "shape-key",
        "--descriptor",
        FormState::from_pairs(vec![(
            "--descriptor",
            FlagValue::Text(format!("wpkh({XPRV}/0/*)")),
        )]),
    );
    h.run();
    assert_eq!(shown_count(&h), 1, "the md field is not visible");
    none_shown(count(&h), "md xprv");
    // §1.2: the md positional holding an xprv, in the app window.
    let mut h = app(CliTab::Md, "decompose", FormState::default());
    h.state_mut()
        .form_state
        .get_mut("md:decompose")
        .unwrap()
        .positionals = vec![format!("wpkh({XPRV}/0/*)")];
    h.run();
    assert_eq!(
        h.query_all_by_label(LOAD_LABEL).count(),
        0,
        "md positional: a Load button is shown"
    );
    // §1.2: the tree form's key cells never draw the control.
    assert!(!include_str!("../../src/form/tree_form.rs").contains("secret_file"));
}

// ─── 23 ──────────────────────────────────────────────────────────────────────

#[test]
fn run_and_copy_wait_for_a_pending_load() {
    let mut h = app(CliTab::Ms, "decode", FormState::default());
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    let key = LoadKey::new("ms", "decode", "positional:ms1", 0);
    assert!(is_pending(&h.ctx, &key));
    for b in ["Run", "Copy command (POSIX)", "Copy command (Windows)"] {
        assert!(
            h.get_by_label(b).is_disabled(),
            "{b} is enabled while a load is pending"
        );
    }
    assert!(texts(&h).contains(&format!("Run disabled — {PENDING_BLOCK}")));
    gate.send(()).unwrap();
    settle(&mut h, "23", |h| {
        rows_of(app_form(h, "ms:decode"), "positional:ms1") == [MS_A]
    });
    // After the load the buttons are as they are for the same value typed.
    let mut typed = FormState::default();
    typed.secret_widgets.insert(
        "positional:ms1".into(),
        vec![SecretLineEdit::from_text(MS_A)],
    );
    let mut ht = app(CliTab::Ms, "decode", typed);
    ht.run();
    for b in ["Run", "Copy command (POSIX)", "Copy command (Windows)"] {
        assert_eq!(
            h.get_by_label(b).is_disabled(),
            ht.get_by_label(b).is_disabled(),
            "{b}: differs from the typed value's after the load"
        );
    }
    assert!(
        !h.get_by_label("Run").is_disabled(),
        "Run stays disabled after the load"
    );
    assert!(!texts(&h).contains(PENDING_BLOCK));

    // An answer that arrived while the form was not drawn still blocks it.
    let (fake, gate) = Fake::blocking(MS_C.as_bytes());
    install(&h, Stub::answering(), fake);
    h.state_mut()
        .form_state
        .get_mut("ms:decode")
        .unwrap()
        .secret_widgets
        .clear();
    h.run();
    click_load(&mut h);
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "encode".to_string());
    h.run();
    gate.send(()).unwrap();
    let t = Instant::now();
    while !h
        .state()
        .load_registry()
        .has_unapplied_answer("ms", "decode")
    {
        assert!(
            t.elapsed() < Duration::from_secs(10),
            "the answer never arrived"
        );
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        h.state().load_registry().pending_on_form("ms", "decode"),
        "an arrived, unapplied answer does not count as pending"
    );
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "decode".to_string());
    h.run();
    assert_eq!(rows_of(app_form(&h, "ms:decode"), "positional:ms1"), [MS_C]);
    assert!(!h.get_by_label("Run").is_disabled());
}

// ─── 24 ──────────────────────────────────────────────────────────────────────

#[test]
fn exit_drains_pending_loads() {
    let mut h = app(CliTab::Ms, "decode", FormState::default());
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake);
    click_load(&mut h);
    // Leave the form before the answer is applied.
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "encode".to_string());
    h.run();
    gate.send(()).unwrap();
    let t = Instant::now();
    while !h
        .state()
        .load_registry()
        .has_unapplied_answer("ms", "decode")
    {
        assert!(
            t.elapsed() < Duration::from_secs(10),
            "the answer never arrived"
        );
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    eframe::App::on_exit(h.state_mut());
    assert!(!h.state().load_registry().pending_on_form("ms", "decode"));
    assert!(!h
        .state()
        .load_registry()
        .has_unapplied_answer("ms", "decode"));
    // The cancelled answer is never applied afterwards.
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "decode".to_string());
    h.run();
    let rows = rows_of(app_form(&h, "ms:decode"), "positional:ms1");
    assert!(
        rows.iter().all(|r| r.is_empty()),
        "a drained answer was applied"
    );
}

/// §3.8: the post-load note shows until the field is edited or the form is
/// left.
#[test]
fn loaded_note_ends_on_edit_or_when_the_form_is_left() {
    let mut h = app(CliTab::Ms, "decode", FormState::default());
    install(&h, Stub::answering(), Fake::returning(MS_A.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "note", |h| {
        rows_of(app_form(h, "ms:decode"), "positional:ms1") == [MS_A]
    });
    assert!(
        texts(&h).contains(LOADED_NOTE),
        "the post-load note is not shown"
    );
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "encode".to_string());
    h.run();
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "decode".to_string());
    h.run();
    assert!(
        !texts(&h).contains(LOADED_NOTE),
        "the note survived leaving the form"
    );

    let mut h = flag_harness(CliTab::Ms, "encode", "--phrase", FormState::default());
    install(&h, Stub::answering(), Fake::returning(PHRASE.as_bytes()));
    click_load(&mut h);
    settle(&mut h, "note 2", |h| {
        rows_of(h.state(), "--phrase") == [PHRASE]
    });
    assert!(texts(&h).contains(LOADED_NOTE));
    h.state_mut().secret_widgets.get_mut("--phrase").unwrap()[0] =
        SecretLineEdit::from_text("edited");
    h.run();
    assert!(
        !texts(&h).contains(LOADED_NOTE),
        "the note survived an edit"
    );
}

// ─── whole-diff review I1 / M6: the Run confirm and a load ───────────────────

const CONFIRM: &str = "Confirm secret-bearing run";

fn confirm_open(h: &Harness<'_, MnemonicGuiApp>) -> bool {
    h.query_all_by_label(CONFIRM).next().is_some()
}

/// The confirm window's own button labelled `label`.
fn in_confirm<'t>(h: &'t Harness<'_, MnemonicGuiApp>, label: &'t str) -> Node<'t> {
    h.query_all(by().role(Role::Window).label(CONFIRM))
        .next()
        .expect("the confirm window is open")
        .query_all(by().role(Role::Button).label(label))
        .next()
        .unwrap_or_else(|| panic!("no {label} in the confirm window"))
}

fn typed_decode(value: &str) -> FormState {
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "positional:ms1".into(),
        vec![SecretLineEdit::from_text(value)],
    );
    st
}

fn open_confirm(h: &mut Harness<'_, MnemonicGuiApp>, what: &str) {
    h.get_by_label("Run").click();
    h.run();
    assert!(confirm_open(h), "{what}: Run did not open the confirm");
    assert!(h.state().last_run.is_none(), "{what}: Run spawned");
}

#[test]
fn confirm_is_dropped_when_a_load_starts_or_the_plan_changes() {
    let mut h = app(CliTab::Ms, "decode", typed_decode(MS_A));
    h.run();
    open_confirm(&mut h, "first");
    h.run_steps(5);
    assert!(confirm_open(&h), "an unchanged form dropped its confirm");

    // An edit typed while the window is open: the plan it shows is stale.
    h.state_mut()
        .form_state
        .get_mut("ms:decode")
        .unwrap()
        .secret_widgets
        .insert(
            "positional:ms1".into(),
            vec![SecretLineEdit::from_text(MS_C)],
        );
    h.run();
    assert!(!confirm_open(&h), "an edit left the stale confirm open");
    assert!(
        !texts(&h).contains(CONFIRM_CLOSED_NOTE),
        "an edit is not a load: no load note"
    );

    // A load started while the window is open.
    open_confirm(&mut h, "second");
    let picker = Stub::holding();
    install(&h, picker.clone(), Fake::returning(MS_A.as_bytes()));
    click_load(&mut h);
    let key = LoadKey::new("ms", "decode", "positional:ms1", 0);
    assert!(is_pending(&h.ctx, &key));
    assert!(!confirm_open(&h), "a load start left the confirm open");
    assert!(
        texts(&h).contains(CONFIRM_CLOSED_NOTE),
        "no note says why the confirm closed"
    );
    picker.release();
    settle(&mut h, "I1 apply", |h| {
        rows_of(app_form(h, "ms:decode"), "positional:ms1") == [MS_A]
    });
    assert!(!confirm_open(&h), "the confirm came back after the load");
    assert!(texts(&h).contains(CONFIRM_CLOSED_NOTE));
    assert!(h.state().last_run.is_none(), "nothing may have run");
    // Run again: the note ends and the confirm opens on the new plan.
    open_confirm(&mut h, "third");
    assert!(
        !texts(&h).contains(CONFIRM_CLOSED_NOTE),
        "the note outlived the next Run"
    );
}

#[test]
fn confirm_run_waits_for_a_load_pending_on_its_form() {
    let mut h = app(CliTab::Ms, "decode", typed_decode(MS_A));
    h.run();
    open_confirm(&mut h, "open");
    // Leave the confirm's form: a load pending on it is then not drawn.
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "encode".to_string());
    h.run();
    assert!(confirm_open(&h));
    assert!(!in_confirm(&h, "Run").is_disabled());
    let hold = h.state().load_registry().hold_pending("ms", "decode");
    h.run();
    assert!(
        in_confirm(&h, "Run").is_disabled(),
        "the confirm's Run is enabled while a load is pending on its form"
    );
    assert!(texts(&h).contains(&format!("Run disabled — {PENDING_BLOCK}")));
    in_confirm(&h, CANCEL_ALL_LABEL).click();
    h.run();
    assert!(!h.state().load_registry().pending_on_form("ms", "decode"));
    assert!(
        !in_confirm(&h, "Run").is_disabled(),
        "Cancel loading left Run disabled"
    );
    assert!(!texts(&h).contains(PENDING_BLOCK));
    drop(hold);

    // Back on its form, a pending load there drops the confirm.
    let hold = h.state().load_registry().hold_pending("ms", "decode");
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Ms, "decode".to_string());
    h.run();
    assert!(!confirm_open(&h), "a pending load left the confirm open");
    drop(hold);
    assert!(h.state().last_run.is_none(), "nothing may have run");
}

#[test]
fn run_block_offers_cancel_loading() {
    let mut h = app(CliTab::Ms, "decode", typed_decode(MS_A));
    install(&h, Stub::holding(), Fake::returning(MS_C.as_bytes()));
    h.run();
    click_load(&mut h);
    let key = LoadKey::new("ms", "decode", "positional:ms1", 0);
    assert!(is_pending(&h.ctx, &key));
    assert!(texts(&h).contains(&format!("Run disabled — {PENDING_BLOCK}")));
    h.get_by_label(CANCEL_ALL_LABEL).click();
    h.run();
    assert!(
        !is_pending(&h.ctx, &key),
        "Cancel loading left the load pending"
    );
    assert!(!texts(&h).contains(PENDING_BLOCK));
    assert!(!h.get_by_label("Run").is_disabled());
    assert!(h.query_all_by_label(CANCEL_ALL_LABEL).next().is_none());
}

/// Whole-diff review M5: removing a row whose cancelled read is still stalled
/// frees the index for the row that moves into it.
#[test]
fn removing_a_parked_row_frees_its_index() {
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "positional:shares".into(),
        vec![SecretLineEdit::new(), SecretLineEdit::new()],
    );
    let mut h = app(CliTab::Ms, "combine", st);
    h.run();
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake.clone());
    h.get_all_by_label(LOAD_LABEL).next().unwrap().click();
    h.run();
    let t = Instant::now();
    while fake.calls() == 0 {
        assert!(
            t.elapsed() < Duration::from_secs(10),
            "the reader never ran"
        );
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    h.get_by_label(CANCEL_LABEL).click();
    h.run();
    let loads = |h: &Harness<'static, MnemonicGuiApp>| -> Vec<bool> {
        h.get_all_by_label(LOAD_LABEL)
            .map(|n| n.is_disabled())
            .collect()
    };
    assert_eq!(loads(&h), [true, false], "row 0 is not parked");
    // Remove row 0: row 1 moves up into index 0.
    h.get_all_by_label("✖").next().unwrap().click();
    h.run();
    assert_eq!(
        loads(&h),
        [false],
        "the row that moved into a parked index inherited its disabled Load"
    );
    // The stalled reader returns late: nothing is applied.
    gate.send(()).unwrap();
    for _ in 0..20 {
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
    assert_eq!(
        rows_of(app_form(&h, "ms:combine"), "positional:shares"),
        [""],
        "the late answer was applied"
    );
}

/// §4.9 (whole-diff review M9; policy P3): on an OS without private channels
/// the field is disabled with its Load control and says B1's text, naming the
/// sibling file flag where there is one and the CLI otherwise.
#[test]
fn off_linux_line_names_the_sibling_file_flag() {
    let intake = off_linux_line(&LoadKey::new("mnemonic", "inspect", "intake:cards", 0));
    assert!(intake.contains("--mk1") && intake.contains("--md1"));
    let with = off_linux_line(&LoadKey::new("mnemonic", "nostr", "--secret", 0));
    assert_eq!(
        with,
        "secret input over a private channel is Linux-only in this release; on this system, \
         give the file in --secret-file instead"
    );
    let without = off_linux_line(&LoadKey::new("mnemonic", "inspect", "--ms1", 0));
    assert_eq!(
        without,
        "secret input over a private channel is Linux-only in this release; on this system, \
         use the CLI directly"
    );

    let shown = |os: &'static str, tab, sub_name, flag| {
        let mut h = flag_harness(tab, sub_name, flag, FormState::default());
        install_os_override(&h.ctx, os);
        h.run();
        texts(&h)
    };
    for os in ["macos", "windows"] {
        let t = shown(os, CliTab::Mnemonic, "inspect", "--ms1");
        assert!(t.contains(&without), "{os}: the off-Linux line is not shown");
        let t = shown(os, CliTab::Mnemonic, "nostr", "--secret");
        assert!(t.contains(&with), "{os}: the sibling flag is not named");
    }
    let t = shown("linux", CliTab::Mnemonic, "inspect", "--ms1");
    assert!(!t.contains("Linux-only in this release"), "linux shows the off-Linux line");
}

/// codex-gui-child-argv-env (policy P3, Brian Q1 2026-12-03): off Linux every
/// secret field of every tab (a secret widget, a secret slot row, a secret
/// composite node) is disabled with its Load control and drops anything it
/// held, as B1 does for the stdin field. On Linux the same fields are live.
#[test]
fn codex_gui_child_argv_env_off_linux_every_secret_field_is_disabled_with_its_load() {
    let all_disabled = |h: &Harness<'_, FormState>, what: &str, os: &str| {
        assert!(h.get_all_by_label(LOAD_LABEL).count() > 0, "{what}/{os}: no Load control");
        assert!(
            h.get_all_by_label(LOAD_LABEL).all(|n| n.is_disabled()),
            "{what}/{os}: Load enabled"
        );
        assert!(shown_count(h) > 0, "{what}/{os}: no visible input");
        assert!(
            h.query_all_by_role(Role::TextInput).all(|n| n.is_disabled()),
            "{what}/{os}: a secret field is enabled"
        );
    };
    for os in ["macos", "windows", "linux"] {
        let off = os != "linux";
        // a secret widget with something already typed
        let mut st = FormState::default();
        st.secret_widgets
            .insert("--secret".into(), vec![SecretLineEdit::from_text(PHRASE)]);
        let mut h = flag_harness(CliTab::Mnemonic, "nostr", "--secret", st);
        install_os_override(&h.ctx, os);
        h.run();
        if off {
            all_disabled(&h, "widget", os);
            assert!(rows_of(h.state(), "--secret").iter().all(|r| r.is_empty()), "{os}: kept");
        } else {
            assert!(h.get_all_by_label(LOAD_LABEL).all(|n| !n.is_disabled()));
            assert!(h.query_all_by_role(Role::TextInput).all(|n| !n.is_disabled()));
        }
        // a secret slot row
        let mut h = slot_harness("bundle", slots(&[(0, SlotSubkey::Phrase, PHRASE)]));
        install_os_override(&h.ctx, os);
        h.run();
        if off {
            all_disabled(&h, "slot", os);
            assert!(h.state().slots.rows[0].value.is_empty(), "{os}: slot kept");
        } else {
            assert!(h.query_all_by_role(Role::TextInput).all(|n| !n.is_disabled()));
        }
        // a secret composite node
        let mut h = flag_harness(CliTab::Mnemonic, "convert", "--from", convert_from("phrase", PHRASE));
        install_os_override(&h.ctx, os);
        h.run();
        if off {
            all_disabled(&h, "composite", os);
            assert!(composite(h.state(), "--from").1.is_empty(), "{os}: composite kept");
        } else {
            assert!(h.query_all_by_role(Role::TextInput).all(|n| !n.is_disabled()));
        }
    }
}

/// Whole-diff review round 2, R2-m2: load, Cancel, ✖ on a stalled mount
/// leaves parked readers behind; past `PARKED_CAP` per form every Load waits
/// until they return.
#[test]
fn parked_readers_are_capped_per_form() {
    let mut st = FormState::default();
    st.secret_widgets.insert(
        "positional:shares".into(),
        vec![SecretLineEdit::new(), SecretLineEdit::new()],
    );
    let mut h = app(CliTab::Ms, "combine", st);
    h.run();
    let (fake, gate) = Fake::blocking(MS_A.as_bytes());
    install(&h, Stub::answering(), fake.clone());
    let reg = h.state().load_registry().clone();
    for round in 1..=PARKED_CAP {
        assert!(
            h.get_all_by_label(LOAD_LABEL).all(|n| !n.is_disabled()),
            "round {round}: a Load is disabled before the cap"
        );
        h.get_all_by_label(LOAD_LABEL).next().unwrap().click();
        h.run();
        let t = Instant::now();
        while fake.calls() < round {
            assert!(
                t.elapsed() < Duration::from_secs(10),
                "the reader never ran"
            );
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
        h.get_by_label(CANCEL_LABEL).click();
        h.run();
        // Remove the row and add a fresh one: the parked reader outlives it.
        h.get_all_by_label("✖").next().unwrap().click();
        h.run();
        h.get_by_label("+ add shares").click();
        h.run();
        assert_eq!(reg.parked_on_form("ms", "combine"), round);
    }
    let loads: Vec<bool> = h
        .get_all_by_label(LOAD_LABEL)
        .map(|n| n.is_disabled())
        .collect();
    assert_eq!(loads, [true, true], "Load is offered past the parked cap");
    // Another form is not affected.
    assert_eq!(reg.parked_on_form("ms", "decode"), 0);
    // The stalled reads return: Load comes back, and nothing is applied.
    for _ in 0..PARKED_CAP {
        gate.send(()).unwrap();
    }
    // The first returning reader enables Load again, but the remaining
    // workers may still be parked. Wait for all three independent returns.
    settle(&mut h, "R2-m2", |h| {
        reg.parked_on_form("ms", "combine") == 0
            && h.get_all_by_label(LOAD_LABEL).all(|n| !n.is_disabled())
    });
    assert_eq!(reg.parked_on_form("ms", "combine"), 0);
    assert_eq!(
        rows_of(app_form(&h, "ms:combine"), "positional:shares"),
        ["", ""],
        "a late answer was applied"
    );
}

#[test]
fn unchanged_fingerprint_cannot_apply_a_load_to_a_public_field() {
    use mnemonic_gui::form::secret_file::{button, poll_into_string};
    let key = LoadKey::new("ms", "encode", "--phrase", 0);
    let mut h = Harness::new_ui_state(
        |ui, value: &mut String| {
            let k = LoadKey::new("ms", "encode", "--phrase", 0);
            poll_into_string(ui, &k, "same", value, false);
            button(ui, &k, "--phrase", "same", value.as_bytes());
        },
        String::new(),
    );
    install(&h, Stub::answering(), Fake::returning(b"test value"));
    h.run();
    click_load(&mut h);
    settle(&mut h, "public field", |h| shown_note(&h.ctx, &key).is_some());
    assert_eq!(shown_note(&h.ctx, &key).as_deref(), Some(STALE_NOTE));
    assert!(h.state().is_empty());
}
