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
    install_path_picker, PathPicker, PickReply, PickRequest, BROWSE_LABEL, NOT_UTF8_NOTE,
};
use mnemonic_gui::form::{invocation, render_emit};
use mnemonic_gui::schema::{FlagKind, FlagValue, FormState, PathDialog};

use crate::ui_harness;

use PathDialog::{Directory as D, Open as O, Save as S};

/// Every Path flag, `(bin, subcommand, flag) -> dialog`. Inputs the CLI reads
/// are `Open`; outputs it writes (`--out`, `--output`, `--json-out`) are
/// `Save`; the gen-man man-page folders and the md and mk vector-corpus
/// folders and the `convert --phrase-out-dir` folder are `Directory`.
/// `pinned_help_agrees_with_every_path_dialog`
/// checks the directory/file split against the pinned binaries' `--help`, so
/// this table is not its own oracle.
const EXPECTED: &[(&str, &str, &str, PathDialog)] = &[
    ("mnemonic", "bundle", "--descriptor-file", O),
    ("mnemonic", "bundle", "--import-json", O),
    ("mnemonic", "restore", "--out", S),
    ("mnemonic", "verify-bundle", "--descriptor-file", O),
    ("mnemonic", "verify-bundle", "--bundle-json", O),
    ("mnemonic", "export-wallet", "--out", S),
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
    ("mnemonic", "convert", "--phrase-out-dir", D),
    (
        "mnemonic",
        "xpub-search-address-of-seed",
        "--descriptor-file",
        O,
    ),
    ("mnemonic", "repair", "--in", O),
    ("mnemonic", "repair", "--out", S),
    ("md", "inspect", "--in", O),
    ("md", "encode", "--in", O),
    ("md", "encode", "--out", S),
    ("md", "decode", "--in", O),
    ("md", "verify", "--in", O),
    ("md", "bytecode", "--in", O),
    ("md", "vectors", "--out", D),
    ("md", "address", "--from-mk1-file", O),
    ("md", "gen-man", "--out", D),
    ("md", "descriptor", "--from-mk1-file", O),
    ("md", "descriptor", "--out", S),
    ("md", "decompose", "--in", O),
    ("ms", "inspect", "--in", O),
    ("ms", "encode", "--in", O),
    ("ms", "encode", "--out", S),
    ("ms", "decode", "--in", O),
    ("ms", "decode", "--out", S),
    ("ms", "verify", "--in", O),
    ("ms", "derive", "--in", O),
    ("ms", "repair", "--in", O),
    ("ms", "repair", "--out", S),
    ("ms", "split", "--in", O),
    ("ms", "split", "--out", S),
    ("ms", "combine", "--in", O),
    ("ms", "combine", "--out", S),
    ("ms", "hashlock", "--in", O),
    ("ms", "hashlock", "--out", S),
    ("mk", "inspect", "--in", O),
    ("mk", "encode", "--in", O),
    ("mk", "encode", "--out", S),
    ("mk", "encode", "--from-md1-set", O),
    ("mk", "decode", "--in", O),
    ("mk", "verify", "--in", O),
    ("mk", "verify", "--from-md1-set", O),
    ("mk", "vectors", "--out", D),
    ("mk", "address", "--in", O),
    ("mk", "derive", "--in", O),
    ("mk", "gen-man", "--out", D),
    ("mr", "verify", "--keys-file", O),
    ("mr", "verify", "--seeds-file", O),
    ("mr", "member", "--keys-file", O),
    ("mr", "member", "--seeds-file", O),
    ("mr", "address", "--keys-file", O),
    ("mr", "address", "--seeds-file", O),
    ("mr", "export", "--keys-file", O),
    ("mr", "export", "--seeds-file", O),
    ("mr", "export", "--heir-file", S),
    ("mt", "encode", "--bitcoin-cli", O),
    ("mt", "encode", "--in", O),
    ("mt", "encode", "--out", S),
    ("mt", "encode", "--parent", O),
    ("mt", "decode", "--bitcoin-cli", O),
    ("mt", "decode", "--in", O),
    ("mt", "verify", "--bitcoin-cli", O),
    ("mt", "verify", "--in", O),
    ("mt", "verify", "--transaction", O),
    ("mt", "inspect", "--bitcoin-cli", O),
    ("mt", "inspect", "--in", O),
    ("me", "ndef", "--in", O),
    ("me", "ndef", "--out", S),
    ("me", "bundle", "--in", O),
    ("me", "bundle", "--manifest", S),
    ("me", "bundle", "--preview", D),
    ("me", "seal", "--in", O),
    ("me", "seal", "--out", S),
    ("me", "sysw-pack", "--in", O),
    ("me", "sysw-pack", "--out", S),
    ("me", "sysw-pack", "--parent", O),
    ("me", "sysw-wipe", "--out", S),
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
    assert_eq!(actual.len(), 99, "the Path-flag census moved");
}

/// Every flag the CLI writes to is a Save or Directory dialog, never Open:
/// the name rule, checked independently of the table above.
#[test]
fn output_flags_never_get_an_open_dialog() {
    for (tab, sub) in render_emit::all_forms() {
        for flag in sub.flags {
            if let FlagKind::Path { dialog, .. } = flag.kind {
                let writes = matches!(
                    flag.name,
                    "--out"
                        | "--output"
                        | "--json-out"
                        | "--phrase-out-dir"
                        | "--manifest"
                        | "--heir-file"
                        | "--preview"
                );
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

/// The repeating Path flags.
const REPEATING_PATH_FLAGS: &[(CliTab, &str, &str)] = &[
    (CliTab::Mnemonic, "import-wallet", "--bsms-round1"),
    (CliTab::Mk, "encode", "--from-md1-set"),
    (CliTab::Mk, "verify", "--from-md1-set"),
];

fn rows_harness(
    tab: CliTab,
    sub_name: &str,
    flag_name: &str,
    rows: &[&str],
) -> egui_kittest::Harness<'static, FormState> {
    let sub = ui_harness::sub_of(tab, sub_name);
    let flag = ui_harness::flag_of(sub, flag_name);
    assert!(flag.repeating, "{flag_name} must repeat");
    let mut base = FormState::default();
    for v in rows {
        base.values
            .push((flag_name.to_string(), FlagValue::Path(v.to_string())));
    }
    ui_harness::render_flag_harness(tab, sub, flag, base)
}

#[test]
fn browse_on_a_repeating_row_fills_only_that_row() {
    for &(tab, sub, flag) in REPEATING_PATH_FLAGS {
        let mut h = rows_harness(tab, sub, flag, &["/r/one.txt", "/r/two.txt"]);
        let stub = Stub::answering(Some("/picked/two.txt"));
        install_path_picker(&h.ctx, stub.clone());
        let buttons: Vec<_> = h.query_all_by_label(BROWSE_LABEL).collect();
        assert_eq!(buttons.len(), 2, "{flag}: one Browse button per row");
        buttons[1].click();
        h.run();
        assert_eq!(
            path_value(h.state(), flag),
            vec!["/r/one.txt", "/picked/two.txt"],
            "{flag}"
        );
        assert_eq!(stub.requests()[0].start_dir, Some(PathBuf::from("/r")));
    }
}

/// I2: while a row's dialog is open the flag's ✖ and "+ add" are disabled, so
/// no row can move under the pending answer; the answer lands in the row that
/// asked and no other row changes.
#[test]
fn rows_cannot_move_while_a_dialog_is_open() {
    for &(tab, sub, flag) in REPEATING_PATH_FLAGS {
        let mut h = rows_harness(tab, sub, flag, &["/r/a", "/r/b", "/r/c"]);
        let stub = Stub::holding();
        install_path_picker(&h.ctx, stub.clone());
        let buttons: Vec<_> = h.query_all_by_label(BROWSE_LABEL).collect();
        buttons[1].click();
        h.run();
        // Try to remove row 0 and add a row while row 1's dialog is open.
        let removes: Vec<_> = h.query_all_by_label("✖").collect();
        assert_eq!(removes.len(), 3);
        assert!(
            removes.iter().all(|b| b.is_disabled()),
            "{flag}: ✖ disabled"
        );
        removes[0].click();
        assert!(
            h.get_by_label("+ add").is_disabled(),
            "{flag}: + add disabled"
        );
        h.get_by_label("+ add").click();
        h.run();
        assert_eq!(path_value(h.state(), flag), vec!["/r/a", "/r/b", "/r/c"]);
        stub.release(Some("/picked/b"));
        h.run();
        assert_eq!(
            path_value(h.state(), flag),
            vec!["/r/a", "/picked/b", "/r/c"],
            "{flag}: the answer lands in the row that asked"
        );
        assert!(h.query_all_by_label("✖").all(|b| !b.is_disabled()));
    }
}

/// I2 belt: a removal forgets the Browse state of every position that moved,
/// so a refusal note (or any slot) never migrates to the row that slid in.
#[cfg(unix)]
#[test]
fn removing_a_row_forgets_the_moved_rows_browse_state() {
    use std::os::unix::ffi::OsStringExt;
    struct Bad;
    impl PathPicker for Bad {
        fn pick(&self, _req: PickRequest, reply: PickReply) {
            reply(Some(PathBuf::from(std::ffi::OsString::from_vec(vec![
                b'/', 0xff,
            ]))));
        }
    }
    let (tab, sub, flag) = REPEATING_PATH_FLAGS[0];
    let mut h = rows_harness(tab, sub, flag, &["/r/same", "/r/same"]);
    install_path_picker(&h.ctx, Arc::new(Bad));
    let buttons: Vec<_> = h.query_all_by_label(BROWSE_LABEL).collect();
    buttons[1].click();
    h.run();
    assert_eq!(h.query_all_by_label(NOT_UTF8_NOTE).count(), 1);
    // Remove row 0: row 1 (with the note) slides to position 0. The note was
    // against row 1's text, which row 0 also holds, so without the forget it
    // would reappear on the surviving row.
    let removes: Vec<_> = h.query_all_by_label("✖").collect();
    removes[0].click();
    h.run();
    assert_eq!(path_value(h.state(), flag), vec!["/r/same"]);
    assert_eq!(h.query_all_by_label(NOT_UTF8_NOTE).count(), 0);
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
        h.query_by_label(NOT_UTF8_NOTE).is_some(),
        "the refusal must be shown"
    );
}

/// The non-UTF-8 note goes away once the field is edited, and on the next
/// Browse click.
#[cfg(unix)]
#[test]
fn not_utf8_note_clears_on_edit_and_on_next_pick() {
    use std::os::unix::ffi::OsStringExt;
    struct Bad;
    impl PathPicker for Bad {
        fn pick(&self, _req: PickRequest, reply: PickReply) {
            reply(Some(PathBuf::from(std::ffi::OsString::from_vec(vec![
                b'/', 0xff,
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
    assert!(h.query_by_label(NOT_UTF8_NOTE).is_some());
    // Edit: the note no longer applies.
    h.state_mut().values[0].1 = FlagValue::Path("typed/instead".to_string());
    h.run();
    assert!(
        h.query_by_label(NOT_UTF8_NOTE).is_none(),
        "an edit clears it"
    );

    // Next pick: refused again, then a cancel clears it at the click.
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    assert!(h.query_by_label(NOT_UTF8_NOTE).is_some());
    let cancel = Stub::answering(None);
    install_path_picker(&h.ctx, cancel);
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    assert!(
        h.query_by_label(NOT_UTF8_NOTE).is_none(),
        "a new pick clears it"
    );
}

/// M2: an answer for a field whose text changed after the click is dropped,
/// so a late dialog never overwrites what the user typed meanwhile.
#[test]
fn late_answer_is_dropped_when_the_field_changed_since_the_click() {
    let tab = CliTab::Md;
    let sub = ui_harness::sub_of(tab, "encode");
    let flag = ui_harness::flag_of(sub, "--in");
    let mut h = ui_harness::render_flag_harness(tab, sub, flag, with_value("--in", "a.txt"));
    let stub = Stub::holding();
    install_path_picker(&h.ctx, stub.clone());
    h.get_by_label(BROWSE_LABEL).click();
    h.run();
    h.state_mut().values[0].1 = FlagValue::Path("typed-meanwhile.txt".to_string());
    h.run();
    stub.release(Some("/late/answer.txt"));
    h.run();
    assert_eq!(path_value(h.state(), "--in"), vec!["typed-meanwhile.txt"]);
    assert!(
        !h.get_by_label(BROWSE_LABEL).is_disabled(),
        "the field stops waiting"
    );
}

/// The field stays editable beside the button: the TextInput is still there
/// and the stdio button too where the flag has one.
#[test]
fn browse_sits_beside_an_editable_field() {
    let tab = CliTab::Mnemonic;
    let sub = ui_harness::sub_of(tab, "export-wallet");
    let flag = ui_harness::flag_of(sub, "--out");
    let h = ui_harness::render_flag_harness(tab, sub, flag, FormState::default());
    assert!(h.query_by_label(BROWSE_LABEL).is_some());
    assert!(h.query_by_label("stdio").is_some());
    assert!(h
        .query_all_by_role(egui::accesskit::Role::TextInput)
        .next()
        .is_some());
}

// ─── against the pinned binaries ────────────────────────────────────────────

/// The flag's entry in `--help`: its own line (`--flag <VALUE>  text`) plus
/// the indented continuation lines up to the next option.
fn help_entry(help: &str, flag: &str) -> Option<String> {
    let lines: Vec<&str> = help.lines().collect();
    let start = lines.iter().position(|l| {
        let t = l.trim_start();
        t.starts_with(&format!("{flag} ")) || t == flag || t.starts_with(&format!("{flag}="))
    })?;
    let mut out = lines[start].trim().to_string();
    for l in &lines[start + 1..] {
        let t = l.trim_start();
        if t.starts_with('-') || t.is_empty() && out.len() > 400 {
            break;
        }
        if !t.is_empty() {
            out.push(' ');
            out.push_str(t);
        }
    }
    Some(out)
}

/// I1: every Path flag's dialog agrees with the PINNED binary's own `--help`:
/// a flag whose value name is `<DIR>`, or whose description's first sentence
/// names a directory, must be `Directory`, and a `Directory` flag must be one
/// of those. Binaries come from `<CLI>_BIN` (CI sets them); when any is unset
/// the test skips loudly, like the other real-binary tests.
#[test]
fn pinned_help_agrees_with_every_path_dialog() {
    let mut bins = BTreeMap::new();
    for cli in ["mnemonic", "md", "ms", "mk", "mr", "mt", "me"] {
        match std::env::var(format!("{}_BIN", cli.to_uppercase())) {
            Ok(b) if !b.trim().is_empty() => {
                bins.insert(cli, b);
            }
            _ => {
                eprintln!(
                    "PINNED-HELP-SKIP: {}_BIN unset — pinned_help_agrees_with_every_path_dialog skipped",
                    cli.to_uppercase()
                );
                return;
            }
        }
    }
    let mut checked = 0;
    let mut wrong = Vec::new();
    for (tab, sub) in render_emit::all_forms() {
        let bin = &bins[tab.bin_name()];
        let paths: Vec<_> = sub
            .flags
            .iter()
            .filter_map(|f| match f.kind {
                FlagKind::Path { dialog, .. } => Some((f.name, dialog)),
                _ => None,
            })
            .collect();
        if paths.is_empty() {
            continue;
        }
        let out = std::process::Command::new(bin)
            .args(invocation::subcommand_tokens(sub.name))
            .arg("--help")
            .output()
            .unwrap_or_else(|e| panic!("spawn {bin} {} --help: {e}", sub.name));
        let help = String::from_utf8_lossy(&out.stdout).to_string();
        for (name, dialog) in paths {
            let entry = help_entry(&help, name).unwrap_or_else(|| {
                panic!(
                    "{} {}: {name} not in pinned --help",
                    tab.bin_name(),
                    sub.name
                )
            });
            let desc = entry[name.len()..].trim_start_matches('=').trim_start();
            // The value name is the `<…>` token right after the flag; only
            // that token counts (a description may quote another flag's `<DIR>`).
            let (value_dir, desc) = match desc.strip_prefix('<') {
                Some(rest) => match rest.split_once('>') {
                    Some((v, d)) => (v == "DIR", d),
                    None => (false, ""),
                },
                None => (false, desc),
            };
            let first_sentence = desc.trim().split(". ").next().unwrap_or("").to_lowercase();
            let says_dir = value_dir || first_sentence.contains("director");
            if says_dir != (dialog == PathDialog::Directory) {
                wrong.push(format!(
                    "{} {} {name}: dialog {dialog:?}, pinned help: {entry}",
                    tab.bin_name(),
                    sub.name
                ));
            }
            checked += 1;
        }
    }
    assert_eq!(
        checked, 99,
        "every Path flag checked against its pinned help"
    );
    assert!(
        wrong.is_empty(),
        "dialogs disagree with pinned --help:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn invalid_path_note_offers_a_usable_alternative() {
    assert!(NOT_UTF8_NOTE.contains("rename") && !NOT_UTF8_NOTE.contains("type it"));
}
