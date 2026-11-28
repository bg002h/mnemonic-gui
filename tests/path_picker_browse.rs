//! FOLLOWUP `gui-path-flag-no-file-picker`: the "Browse…" button beside every
//! `FlagKind::Path` field.
//!
//! - `every_path_flag_declares_its_dialog` pins, for EVERY Path flag across
//!   the four CLIs, the dialog its button opens (open / save / folder). A new
//!   Path flag fails it until it is added here with the dialog the CLI needs.
//! - The kittest cells drive the real widget path (`render_with_dispatch`)
//!   with a stub [`PathPicker`] installed in the harness Context: a choice
//!   fills the field, a cancel leaves it, a dialog that is still open disables
//!   the button, repeating rows each get their own answer, and a non-UTF-8
//!   answer is refused. No native dialog ever opens here.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui_kittest::kittest::Queryable;

use mnemonic_gui::app::CliTab;
use mnemonic_gui::form::path_picker::{
    install_path_picker, PathPicker, PickReply, PickRequest, BROWSE_LABEL,
};
use mnemonic_gui::form::render_emit;
use mnemonic_gui::schema::{FlagKind, FlagValue, FormState, PathDialog};

mod ui_harness;

use PathDialog::{Directory as D, Open as O, Save as S};

/// Every Path flag, `(bin, subcommand, flag) -> dialog`. Inputs the CLI reads
/// are `Open`; outputs it writes (`--out`, `--output`, `--json-out`) are
/// `Save`; the gen-man man-page folders and md's vector-corpus folder are
/// `Directory`.
const EXPECTED: &[(&str, &str, &str, PathDialog)] = &[
    ("mnemonic", "bundle", "--descriptor-file", O),
    ("mnemonic", "bundle", "--import-json", O),
    ("mnemonic", "restore", "--output", S),
    ("mnemonic", "verify-bundle", "--descriptor-file", O),
    ("mnemonic", "verify-bundle", "--bundle-json", O),
    ("mnemonic", "export-wallet", "--output", S),
    ("mnemonic", "export-wallet", "--from-import-json", O),
    ("mnemonic", "slip39-split", "--json-out", S),
    ("mnemonic", "slip39-combine", "--json-out", S),
    ("mnemonic", "seed-xor-split", "--json-out", S),
    ("mnemonic", "seed-xor-combine", "--json-out", S),
    ("mnemonic", "seedqr-encode", "--json-out", S),
    ("mnemonic", "seedqr-decode", "--json-out", S),
    ("mnemonic", "final-word", "--json-out", S),
    ("mnemonic", "import-wallet", "--blob", O),
    ("mnemonic", "import-wallet", "--bsms-encryption-token", O),
    ("mnemonic", "import-wallet", "--bsms-round1", O),
    ("mnemonic", "import-wallet", "--decrypt-password-file", O),
    (
        "mnemonic",
        "xpub-search-passphrase-of-xpub",
        "--passphrase-candidates-file",
        O,
    ),
    ("mnemonic", "electrum-decrypt", "--decrypt-password-file", O),
    ("mnemonic", "electrum-decrypt", "--json-out", S),
    ("mnemonic", "nostr", "--secret-file", O),
    ("mnemonic", "silent-payment", "--secret-file", O),
    ("mnemonic", "verify-message", "--message-file", O),
    ("mnemonic", "build-descriptor", "--spec", O),
    ("mnemonic", "gen-man", "--out", D),
    ("md", "inspect", "--in", O),
    ("md", "encode", "--in", O),
    ("md", "encode", "--out", S),
    ("md", "decode", "--in", O),
    ("md", "verify", "--in", O),
    ("md", "bytecode", "--in", O),
    ("md", "vectors", "--out", D),
    ("md", "address", "--from-mk1-file", O),
    ("md", "repair", "--in", O),
    ("md", "gen-man", "--out", D),
    ("md", "descriptor", "--from-mk1-file", O),
    ("md", "descriptor", "--out", S),
    ("md", "decompose", "--in", O),
    ("ms", "inspect", "--in", O),
    ("ms", "encode", "--in", O),
    ("ms", "encode", "--out", S),
    ("ms", "decode", "--in", O),
    ("ms", "verify", "--in", O),
    ("ms", "derive", "--in", O),
    ("ms", "repair", "--in", O),
    ("ms", "repair", "--out", S),
    ("ms", "split", "--in", O),
    ("ms", "split", "--out", S),
    ("ms", "combine", "--in", O),
    ("ms", "hashlock", "--in", O),
    ("ms", "hashlock", "--out", S),
    ("mk", "inspect", "--in", O),
    ("mk", "encode", "--in", O),
    ("mk", "encode", "--out", S),
    ("mk", "encode", "--from-md1-set", O),
    ("mk", "decode", "--in", O),
    ("mk", "verify", "--in", O),
    ("mk", "vectors", "--out", S),
    ("mk", "repair", "--in", O),
    ("mk", "address", "--in", O),
    ("mk", "derive", "--in", O),
    ("mk", "gen-man", "--out", D),
];

#[test]
fn every_path_flag_declares_its_dialog() {
    let mut actual: BTreeMap<(String, String, String), PathDialog> = BTreeMap::new();
    for (tab, sub) in render_emit::all_forms() {
        for flag in sub.flags {
            if let FlagKind::Path { dialog, .. } = flag.kind {
                let key = (
                    tab.bin_name().to_string(),
                    sub.name.to_string(),
                    flag.name.to_string(),
                );
                assert!(
                    actual.insert(key.clone(), dialog).is_none(),
                    "duplicate Path flag {key:?}"
                );
            }
        }
    }
    let expected: BTreeMap<(String, String, String), PathDialog> = EXPECTED
        .iter()
        .map(|(b, s, f, d)| ((b.to_string(), s.to_string(), f.to_string()), *d))
        .collect();
    assert_eq!(
        EXPECTED.len(),
        expected.len(),
        "EXPECTED has a duplicate row"
    );
    for (k, d) in &actual {
        match expected.get(k) {
            None => panic!("Path flag {k:?} (dialog {d:?}) is not classified in EXPECTED"),
            Some(e) => assert_eq!(e, d, "Path flag {k:?}: dialog {d:?}, expected {e:?}"),
        }
    }
    for k in expected.keys() {
        assert!(actual.contains_key(k), "EXPECTED row {k:?} is no Path flag");
    }
    assert_eq!(actual.len(), 63, "the Path-flag census moved");
}

/// Every flag the CLI writes to is a Save or Directory dialog, never Open:
/// the name rule, checked independently of the table above.
#[test]
fn output_flags_never_get_an_open_dialog() {
    for (tab, sub) in render_emit::all_forms() {
        for flag in sub.flags {
            if let FlagKind::Path { dialog, .. } = flag.kind {
                let writes = matches!(flag.name, "--out" | "--output" | "--json-out");
                assert_eq!(
                    writes,
                    dialog != PathDialog::Open,
                    "{}/{} {}: dialog {dialog:?}",
                    tab.bin_name(),
                    sub.name,
                    flag.name
                );
            }
        }
    }
}

// ─── the stub picker ────────────────────────────────────────────────────────

/// Records each request; answers with `answer` at once, or holds the reply
/// until `release` when `hold` is set.
#[derive(Default)]
struct Stub {
    answer: Mutex<Option<PathBuf>>,
    hold: bool,
    requests: Mutex<Vec<PickRequest>>,
    held: Mutex<Option<PickReply>>,
}

impl Stub {
    fn answering(p: Option<&str>) -> Arc<Stub> {
        Arc::new(Stub {
            answer: Mutex::new(p.map(PathBuf::from)),
            ..Default::default()
        })
    }
    fn holding() -> Arc<Stub> {
        Arc::new(Stub {
            hold: true,
            ..Default::default()
        })
    }
    fn release(&self, p: Option<&str>) {
        let reply = self.held.lock().unwrap().take().expect("no dialog held");
        reply(p.map(PathBuf::from));
    }
    fn requests(&self) -> Vec<PickRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl PathPicker for Stub {
    fn pick(&self, req: PickRequest, reply: PickReply) {
        self.requests.lock().unwrap().push(req);
        if self.hold {
            *self.held.lock().unwrap() = Some(reply);
        } else {
            reply(self.answer.lock().unwrap().clone());
        }
    }
}

fn path_value(state: &FormState, flag: &str) -> Vec<String> {
    state
        .values
        .iter()
        .filter(|(k, _)| k == flag)
        .map(|(_, v)| match v {
            FlagValue::Path(p) => p.clone(),
            other => panic!("{flag}: not a Path value: {other:?}"),
        })
        .collect()
}

fn with_value(flag: &str, v: &str) -> FormState {
    let mut s = FormState::default();
    s.values
        .push((flag.to_string(), FlagValue::Path(v.to_string())));
    s
}

// ─── kittest cells ──────────────────────────────────────────────────────────

#[test]
fn browse_fills_the_field_with_the_chosen_path() {
    let tab = CliTab::Md;
    let sub = ui_harness::sub_of(tab, "encode");
    let flag = ui_harness::flag_of(sub, "--out");
    let mut h =
        ui_harness::render_flag_harness(tab, sub, flag, with_value("--out", "/old/card.txt"));
    let stub = Stub::answering(Some("/chosen/out.md1"));
    install_path_picker(&h.ctx, stub.clone());
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    assert_eq!(path_value(h.state(), "--out"), vec!["/chosen/out.md1"]);
    let reqs = stub.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].dialog, PathDialog::Save);
    assert_eq!(reqs[0].flag, "--out");
    assert_eq!(reqs[0].start_dir, Some(PathBuf::from("/old")));
    assert_eq!(reqs[0].file_name.as_deref(), Some("card.txt"));
}

#[test]
fn browse_cancel_leaves_the_field_unchanged() {
    let tab = CliTab::Mnemonic;
    let sub = ui_harness::sub_of(tab, "verify-message");
    let flag = ui_harness::flag_of(sub, "--message-file");
    let mut h =
        ui_harness::render_flag_harness(tab, sub, flag, with_value("--message-file", "typed.txt"));
    let stub = Stub::answering(None);
    install_path_picker(&h.ctx, stub.clone());
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    assert_eq!(path_value(h.state(), "--message-file"), vec!["typed.txt"]);
    assert_eq!(stub.requests()[0].dialog, PathDialog::Open);
    assert_eq!(stub.requests()[0].start_dir, None);
}

#[test]
fn browse_button_is_disabled_while_its_dialog_is_open() {
    let tab = CliTab::Mnemonic;
    let sub = ui_harness::sub_of(tab, "gen-man");
    let flag = ui_harness::flag_of(sub, "--out");
    let mut h = ui_harness::render_flag_harness(tab, sub, flag, FormState::default());
    let stub = Stub::holding();
    install_path_picker(&h.ctx, stub.clone());
    assert!(!h.get_by_label(BROWSE_LABEL).is_disabled());
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    assert!(
        h.get_by_label(BROWSE_LABEL).is_disabled(),
        "a field with an open dialog must not open a second"
    );
    // A second click while open asks nothing more.
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    assert_eq!(stub.requests().len(), 1);
    assert_eq!(stub.requests()[0].dialog, PathDialog::Directory);
    stub.release(Some("/man/pages"));
    h.run();
    assert_eq!(path_value(h.state(), "--out"), vec!["/man/pages"]);
    assert!(!h.get_by_label(BROWSE_LABEL).is_disabled());
}

#[test]
fn browse_on_a_repeating_row_fills_only_that_row() {
    let tab = CliTab::Mnemonic;
    let sub = ui_harness::sub_of(tab, "import-wallet");
    let flag = ui_harness::flag_of(sub, "--bsms-round1");
    assert!(flag.repeating);
    let mut base = FormState::default();
    for v in ["/r/one.txt", "/r/two.txt"] {
        base.values
            .push(("--bsms-round1".to_string(), FlagValue::Path(v.to_string())));
    }
    let mut h = ui_harness::render_flag_harness(tab, sub, flag, base);
    let stub = Stub::answering(Some("/picked/two.txt"));
    install_path_picker(&h.ctx, stub.clone());
    let buttons: Vec<_> = h.query_all_by_label(BROWSE_LABEL).collect();
    assert_eq!(buttons.len(), 2, "one Browse button per row");
    buttons[1].click();
    h.run();
    assert_eq!(
        path_value(h.state(), "--bsms-round1"),
        vec!["/r/one.txt", "/picked/two.txt"]
    );
    assert_eq!(stub.requests()[0].start_dir, Some(PathBuf::from("/r")));
}

#[cfg(unix)]
#[test]
fn browse_refuses_a_path_that_is_not_utf8() {
    use std::os::unix::ffi::OsStringExt;
    struct Bad;
    impl PathPicker for Bad {
        fn pick(&self, _req: PickRequest, reply: PickReply) {
            reply(Some(PathBuf::from(std::ffi::OsString::from_vec(vec![
                b'/', 0xff, b'x',
            ]))));
        }
    }
    let tab = CliTab::Ms;
    let sub = ui_harness::sub_of(tab, "hashlock");
    let flag = ui_harness::flag_of(sub, "--in");
    let mut h = ui_harness::render_flag_harness(tab, sub, flag, with_value("--in", "kept"));
    install_path_picker(&h.ctx, Arc::new(Bad));
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    assert_eq!(path_value(h.state(), "--in"), vec!["kept"]);
    assert!(
        h.query_by_label("that path is not valid UTF-8; type it instead")
            .is_some(),
        "the refusal must be shown"
    );
}

/// The field stays editable beside the button: the TextInput is still there
/// and the stdio button too where the flag has one.
#[test]
fn browse_sits_beside_an_editable_field() {
    let tab = CliTab::Mnemonic;
    let sub = ui_harness::sub_of(tab, "export-wallet");
    let flag = ui_harness::flag_of(sub, "--output");
    let h = ui_harness::render_flag_harness(tab, sub, flag, FormState::default());
    assert!(h.query_by_label(BROWSE_LABEL).is_some());
    assert!(h.query_by_label("stdio").is_some());
    assert!(h
        .query_all_by_role(egui::accesskit::Role::TextInput)
        .next()
        .is_some());
}
