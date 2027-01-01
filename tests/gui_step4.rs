//! Public Signet examples. Run the ignored rows with the pinned MD_BIN
//! (with compiler), MK_BIN and MNEMONIC_BIN, without a desktop or node.
#![cfg(all(feature = "gui", target_os = "linux"))]
#[allow(dead_code)]
mod form_parity_common;
use egui_kittest::{
    kittest::{by, Queryable},
    Harness,
};
use mnemonic_gui::{
    app::{AppState, CliTab},
    app_window::MnemonicGuiApp,
    path_detect::Detected,
    schema::{md, mk, mnemonic},
};
use std::time::{Duration, Instant};

type Window = Harness<'static, MnemonicGuiApp>;
fn open(task: &str, first: &str) -> Window {
    let state = AppState {
        active_tab: CliTab::Mnemonic,
        mnemonic_detect: Detected::Found(
            form_parity_common::binary(&mnemonic::SCHEMA)
                .expect("MNEMONIC_BIN")
                .into(),
        ),
        md_detect: Detected::Found(
            form_parity_common::binary(&md::SCHEMA)
                .expect("MD_BIN")
                .into(),
        ),
        mk_detect: Detected::Found(
            form_parity_common::binary(&mk::SCHEMA)
                .expect("MK_BIN")
                .into(),
        ),
        me_detect: Detected::NotFound,
        ms_detect: Detected::NotFound,
        mr_detect: Detected::NotFound,
        mt_detect: Detected::NotFound,
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(1620., 2800.))
        .with_max_steps(96)
        .build_state(
            |ctx, app: &mut MnemonicGuiApp| app.ui(ctx),
            MnemonicGuiApp::new_headless_tasks(state, None, None),
        );
    h.run();
    click(&mut h, task);
    require(&h, first);
    h
}
fn words(h: &Window) -> String {
    h.query_all(by())
        .flat_map(|n| [n.label(), n.value()])
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
}
fn require(h: &Window, what: &str) {
    assert!(words(h).contains(what), "missing visible text: {what}");
}
fn available(h: &Window, label: &str) -> bool {
    h.query_all_by_label(label)
        .any(|n| n.is_clickable() && !n.is_disabled())
}
fn click(h: &mut Window, label: &str) {
    h.query_all_by_label(label)
        .find(|n| n.is_clickable() && !n.is_disabled())
        .unwrap_or_else(|| panic!("missing enabled action: {label}"))
        .click();
    h.run();
}
fn fill(h: &mut Window, label: &str, value: &str) {
    use egui::accesskit::Role;
    let field = || {
        h.query_all_by_label(label)
            .find(|n| {
                matches!(n.role(), Role::TextInput | Role::MultilineTextInput) && !n.is_disabled()
            })
            .unwrap_or_else(|| panic!("missing editable field: {label}"))
    };
    field().focus();
    h.run();
    h.input_mut().events.push(egui::Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    h.input_mut().events.push(egui::Event::Paste(value.into()));
    h.run();
}
fn wait_for(h: &mut Window, text: &str) {
    let until = Instant::now() + Duration::from_secs(10);
    while !words(h).contains(text) {
        assert!(Instant::now() < until, "result never showed {text}");
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
}

use std::{
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::{Path, PathBuf},
};
use tempfile::TempDir;

// The published BIP39 example's Signet accounts 0, 1 and 3. The last
// account differs from its position in the batch.
const BATCH:&str=concat!(
"[73c5da0a/84'/1'/0']tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M\n",
"[73c5da0a/84'/1'/1']tpubDC8msFGeGuwnP2xwTZBBZSie1BLgRAkJhgzpFYTdpGgZNzguXQhNDVWp7mJbHJUjQQvV2myLU9dkx67a7VAUnzY7yT7nvhHj7FgS4oNivvq\n",
"[73c5da0a/84'/1'/3']tpubDC8msFGeGuwnSsiDodPKT5czjv1psTKmAnqF8tmt8cJ8Besyz2KEbSCkA5M2xdvVZfcTWpBohyLzKNVKhDR1ysXy9aoZMVrS56hjFNJCCNR\n"
);
const TIE: &str = "cdd1a3e4";
const FIRST: &str = "Whose key is whose?";
const NEED: &str = "Row 2 needs an origin or an explicit privacy choice.";
const DEST: &str = "checked-cards";
const PARTS:[[&str;2];3]=[["mk1pp5nhspqpcqum5dru3eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms3re96gd0lngh4st", "mk1pp5nhspp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02yskjjw7rhm3g2wavsl90q7d"], ["mk1pphgqnpqpcqum5dru3eutks2lcpafqyqsqygrqyqsqygrqyqsqyqgdv8eu80fvd0ka7g8w7zs64n3r776cg65kk7hwxnj8k8u46sz0dnt0yd", "mk1pphgqnppxtzyqp0vmfpf2xvtzkvw4tcr450rjwrp5ax5e0uwtlacd7sdjxhxwjmgf2srr0fp53phyk0366wm5qf3r5repvdu9vkky48ly"], ["mk1ppq2kcpqpcqum5dru3eutks2lcpafqyqsqygrqyqsqyg8qyqsqyqgdv8eu80fvd08yaynpy70lwprg7vtkyegkwqh99gjeyc03rjgdg82krr", "mk1ppq2kcppr8geeg48g7cs6cdchuar3wsrn9mrrdmegut8um7wrkc2wjvpzk9nqksxwkvps5qhf35puggq38ms9tv8uvg8vrmud8lc5e2gc"]];

struct Files {
    _tmp: TempDir,
    input: PathBuf,
    folder: PathBuf,
}
impl Files {
    fn new(body: &str) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let input = tmp.path().join("accounts.txt");
        let folder = tmp.path().join("out");
        fs::create_dir(&folder).unwrap();
        fs::write(&input, body).unwrap();
        for (p, mode) in [(&input, 0o600), (&folder, 0o700)] {
            fs::set_permissions(p, fs::Permissions::from_mode(mode)).unwrap();
        }
        Self {
            _tmp: tmp,
            input,
            folder,
        }
    }
    fn target(&self) -> PathBuf {
        self.folder.join(DEST)
    }
    fn empty(&self) {
        assert_eq!(
            fs::read_dir(&self.folder).unwrap().count(),
            0,
            "a partial set was left in the destination"
        );
    }
}
fn policy() -> Window {
    open("Set up a shared wallet", FIRST)
}
fn choose(h: &mut Window, path: &Path, alias: &str) {
    click(h, "Public keys file");
    click(h, alias);
    fill(h, "Input file", path.to_str().unwrap());
    click(h, "Choose file");
}
fn batch(f: &Files, alias: &str) -> Window {
    let mut h = policy();
    choose(&mut h, &f.input, alias);
    require(&h, f.input.to_str().unwrap());
    fill(&mut h, "Wallet tie", TIE);
    h
}
const HOT:&str="Has the hot device of this set, or anything synced with it, been lost, stolen or out of your control?";
fn declare(h: &mut Window) {
    require(h, HOT);
    assert!(available(h, "Yes or not sure"));
    assert!(!available(h, "Run encoding"));
    click(h, "No");
}
fn review(h: &mut Window, alias: &str) {
    let asked = words(h).contains(HOT);
    if asked {
        declare(h);
    }
    click(h, "Check each key");
    if !asked {
        declare(h);
    }
    require(h, "What will happen");
    require(h, alias);
    let other = if alias == "--in" { "--keys" } else { "--in" };
    assert!(
        !words(h).split_whitespace().any(|w| w == other),
        "both spellings reached review"
    );
    require(h, TIE);
    let text = words(h);
    let mut rest = text.as_str();
    for row in BATCH.lines() {
        let (_, key) = row.split_once(']').unwrap();
        rest = rest
            .split_once(key)
            .expect("key missing or out of order in review")
            .1;
    }
    assert!(available(h, "Run encoding"));
}
fn issued(f: &Files, alias: &str) -> Window {
    let mut h = batch(f, alias);
    review(&mut h, alias);
    click(&mut h, "Run encoding");
    wait_for(&mut h, "Save selected files");
    f.empty();
    let text = words(&h);
    let mut rest = text.as_str();
    for (idx, parts) in PARTS.iter().enumerate() {
        let row = BATCH.lines().nth(idx).unwrap();
        let (origin, key) = row[1..].split_once(']').unwrap();
        require(&h, origin);
        require(&h, key);
        for part in parts {
            rest = rest
                .split_once(part)
                .expect("missing, swapped or incorrect public card part")
                .1;
        }
    }
    require(&h, TIE);
    h
}

#[test]
#[ignore = "requires the pinned public programs"]
fn keys_emits_three_checked_cards_in_input_order() {
    issued(&Files::new(BATCH), "--keys");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn in_emits_the_same_three_checked_cards_in_input_order() {
    issued(&Files::new(BATCH), "--in");
}
fn bad_middle(mid: &str, diagnostic: &str) {
    let body = BATCH.replace(BATCH.lines().nth(1).unwrap(), mid);
    let f = Files::new(&body);
    let mut h = policy();
    choose(&mut h, &f.input, "--in");
    if !words(&h).to_lowercase().contains(diagnostic) {
        fill(&mut h, "Wallet tie", TIE);
        if words(&h).contains(HOT) {
            declare(&mut h);
        }
        if available(&h, "Check each key") {
            click(&mut h, "Check each key");
        }
    }
    assert!(
        words(&h).to_lowercase().contains(diagnostic),
        "missing refusal: {diagnostic}"
    );
    assert!(!available(&h, "Run encoding") && !available(&h, "Save selected files"));
    assert!(!words(&h).contains(PARTS[0][0]));
    f.empty();
}
#[test]
#[ignore = "requires the pinned public programs"]
fn malformed_second_row_does_not_issue_the_first() {
    bad_middle("bad row", "row 2");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn missing_origin_requires_an_explicit_choice() {
    let bare = BATCH.lines().nth(1).unwrap().split_once(']').unwrap().1;
    bad_middle(bare, &NEED.to_lowercase());
}
#[test]
#[ignore = "requires the pinned public programs"]
fn an_empty_binding_is_not_a_privacy_choice() {
    let bare = BATCH.lines().nth(1).unwrap().split_once(']').unwrap().1;
    bad_middle(&format!("[]{bare}"), "row 2");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn duplicate_rows_are_identified() {
    bad_middle(BATCH.lines().next().unwrap(), "duplicate");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn conflicting_bindings_are_identified() {
    let mid = BATCH.lines().next().unwrap().replace("0']", "1']");
    bad_middle(&mid, "conflict");
}
fn refuse_input(f: &Files, path: &Path) {
    let mut h = policy();
    choose(&mut h, path, "--keys");
    let text = words(&h).to_lowercase();
    assert!(
        [
            "cannot",
            "refused",
            "check input",
            "not a regular",
            "permission",
            "link",
            "regular file"
        ]
        .iter()
        .any(|s| text.contains(s)),
        "no explanation for unavailable file"
    );
    assert!(!available(&h, "Run encoding") && !available(&h, "Save selected files"));
    assert!(!text.contains(&BATCH.lines().next().unwrap().to_lowercase()));
    f.empty();
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_link_is_not_an_input_file() {
    let f = Files::new(BATCH);
    let link = f.input.with_file_name("alias");
    symlink(&f.input, &link).unwrap();
    refuse_input(&f, &link);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn sensitive_input_requires_restricted_permissions() {
    let f = Files::new(BATCH);
    fs::set_permissions(&f.input, fs::Permissions::from_mode(0o644)).unwrap();
    refuse_input(&f, &f.input);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_directory_is_not_a_regular_input() {
    let f = Files::new(BATCH);
    refuse_input(&f, &f.folder);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn edited_file_invalidates_the_review() {
    let f = Files::new(BATCH);
    let mut h = batch(&f, "--keys");
    review(&mut h, "--keys");
    fs::write(&f.input, BATCH.lines().rev().collect::<Vec<_>>().join("\n")).unwrap();
    click(&mut h, "Run encoding");
    wait_for(&mut h, "changed. Review again.");
    assert!(!available(&h, "Run encoding") && !available(&h, "Save selected files"));
    f.empty();
}

fn save_sheet(h: &mut Window, dir: &Path, name: &str) {
    click(h, "Save selected files");
    click(h, "Select all");
    fill(h, "Destination folder", dir.to_str().unwrap());
    fill(h, "Name", name);
    require(h, dir.to_str().unwrap());
}
fn prepare_save(f: &Files) -> Window {
    let mut h = issued(f, "--in");
    save_sheet(&mut h, &f.folder, DEST);
    require(&h, f.target().to_str().unwrap());
    assert!(available(&h, "Save"));
    h
}
fn save_if_enabled(h: &mut Window) {
    if available(h, "Save") {
        click(h, "Save");
    }
}
fn no_save(h: &Window) {
    assert!(!words(h).split_whitespace().any(|w| w == "Saved"));
    assert!(!available(h, "Save"), "save still enabled after a refusal");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn publish_all_three_or_none_under_one_new_private_directory() {
    let f = Files::new(BATCH);
    let mut h = prepare_save(&f);
    f.empty();
    click(&mut h, "Save");
    wait_for(&mut h, "Saved");
    assert_eq!(fs::read_dir(&f.folder).unwrap().count(), 1);
    let dst = f.target();
    let info = fs::symlink_metadata(&dst).unwrap();
    assert!(info.is_dir());
    assert_eq!(info.permissions().mode() & 0o777, 0o700);
    let mut outputs = fs::read_dir(&dst)
        .unwrap()
        .map(|r| r.unwrap().path())
        .collect::<Vec<_>>();
    outputs.sort();
    assert_eq!(outputs.len(), 3);
    for (path, parts) in outputs.iter().zip(PARTS) {
        let meta = fs::symlink_metadata(path).unwrap();
        assert!(meta.is_file());
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        let body = fs::read_to_string(path).unwrap();
        assert!(
            body.contains(parts[0]) && body.contains(parts[1]),
            "saved card does not match its requested row"
        );
        assert_eq!(body.matches("mk1").count(), 2);
    }
}
#[test]
#[ignore = "requires the pinned public programs"]
fn an_existing_name_is_never_replaced() {
    let f = Files::new(BATCH);
    let mut h = issued(&f, "--in");
    fs::write(f.target(), b"existing").unwrap();
    save_sheet(&mut h, &f.folder, DEST);
    save_if_enabled(&mut h);
    no_save(&h);
    assert_eq!(fs::read(f.target()).unwrap(), b"existing");
    assert_eq!(fs::read_dir(&f.folder).unwrap().count(), 1);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_destination_that_appears_after_review_is_left_alone() {
    let f = Files::new(BATCH);
    let mut h = prepare_save(&f);
    fs::create_dir(f.target()).unwrap();
    let keep = f.target().join("existing");
    fs::write(&keep, b"original").unwrap();
    click(&mut h, "Save");
    no_save(&h);
    assert_eq!(fs::read(&keep).unwrap(), b"original");
    assert_eq!(fs::read_dir(f.target()).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&f.folder).unwrap().count(), 1);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn the_source_cannot_be_the_output() {
    let f = Files::new(BATCH);
    let mut h = issued(&f, "--in");
    save_sheet(&mut h, f.input.parent().unwrap(), "accounts.txt");
    save_if_enabled(&mut h);
    no_save(&h);
    assert_eq!(fs::read_to_string(&f.input).unwrap(), BATCH);
    f.empty();
}
#[test]
#[ignore = "requires the pinned public programs"]
fn output_link_is_never_followed() {
    let f = Files::new(BATCH);
    let mut h = issued(&f, "--in");
    symlink(&f.input, f.target()).unwrap();
    save_sheet(&mut h, &f.folder, DEST);
    save_if_enabled(&mut h);
    no_save(&h);
    assert_eq!(fs::read_link(f.target()).unwrap(), f.input);
    assert_eq!(fs::read_to_string(&f.input).unwrap(), BATCH);
}

// The base can compile before the test-hooks-only pause points exist.
// There is no simulated success here: missing instrumentation is a failure.
// Once available the inherent methods take precedence.
pub trait StagingControls {
    fn pause_after_first_staged_file_for_test(&mut self) {
        panic!("missing staged-file pause hook");
    }
    fn fail_after_publish_for_test(&mut self) {
        panic!("missing directory flush failure hook");
    }
}
impl StagingControls for MnemonicGuiApp {}

#[test]
#[ignore = "requires the pinned public programs"]
fn stop_between_rows_does_not_publish_or_remove_an_unrelated_file() {
    let f = Files::new(BATCH);
    let mut h = prepare_save(&f);
    let keep = f.folder.join("unrelated");
    fs::write(&keep, b"keep").unwrap();
    h.state_mut().pause_after_first_staged_file_for_test();
    click(&mut h, "Save");
    wait_for(&mut h, "Stop");
    assert!(available(&h, "Stop"));
    assert!(!available(&h, "Save"));
    assert!(!f.target().exists());
    let staged = fs::read_dir(&f.folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p != &keep)
        .collect::<Vec<_>>();
    assert_eq!(staged.len(), 1);
    let info = fs::symlink_metadata(&staged[0]).unwrap();
    assert!(info.is_dir());
    assert_eq!(info.permissions().mode() & 0o777, 0o700);
    assert_eq!(fs::read_dir(&staged[0]).unwrap().count(), 1);
    click(&mut h, "Stop");
    wait_for(&mut h, "Stopped");
    assert!(!f.target().exists());
    assert_eq!(fs::read_dir(&f.folder).unwrap().count(), 1);
    assert_eq!(fs::read(&keep).unwrap(), b"keep");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn failure_after_publication_is_uncertain_and_never_retried() {
    let f = Files::new(BATCH);
    let mut h = prepare_save(&f);
    h.state_mut().fail_after_publish_for_test();
    click(&mut h, "Save");
    wait_for(&mut h, "Saving interrupted. Check ");
    let text = words(&h);
    assert!(text.contains(" before retrying.") && text.contains(f.target().to_str().unwrap()));
    no_save(&h);
    assert_eq!(fs::read_dir(f.target()).unwrap().count(), 3);
    h.run_steps(5);
    assert_eq!(fs::read_dir(&f.folder).unwrap().count(), 1);
    no_save(&h);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn one_private_row_closes_the_whole_public_batch() {
    // Public BIP39 all-zero entropy example, never passed to an external program.
    let mock = format!("{}about", "abandon ".repeat(11));
    let f = Files::new(&BATCH.replace(BATCH.lines().nth(1).unwrap(), &mock));
    let mut h = policy();
    choose(&mut h, &f.input, "--in");
    let text = words(&h);
    assert!(!text.contains("abandon") && !text.contains(PARTS[0][0]));
    assert!(!available(&h, "Run encoding") && !available(&h, "Save selected files"));
    require(&h,concat!("This looks private. It is off this screen, but this computer has seen it and the clipboard may still hold it. ",
 "Copy something harmless to replace it. If this computer was ever online, treat it as known to others and plan to move that money to a new wallet."));
    f.empty();
}

#[test]
#[ignore = "requires the pinned public programs"]
fn the_batch_file_disables_single_key_entry() {
    let f = Files::new(BATCH);
    let h = batch(&f, "--keys");
    for label in ["Xpub", "Origin fingerprint", "Origin path"] {
        assert!(
            !h.query_all_by_label(label).any(|n| matches!(
                n.role(),
                egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
            ) && !n.is_disabled()),
            "single-key field still enabled"
        );
    }
    assert!(!available(&h, "Privacy preserving"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn an_untied_batch_requires_a_one_time_decision_and_a_fresh_review() {
    let f = Files::new(BATCH);
    let mut h = policy();
    choose(&mut h, &f.input, "--keys");
    click(&mut h, "Untied");
    require(&h, "changes this check");
    require(
        &h,
        "This can describe a different wallet. Compare an independent address.",
    );
    require(&h, "Make a shorter card that names no wallet.");
    assert!(!available(&h, "Run encoding"));
    click(&mut h, "Go back");
    assert!(!available(&h, "Run encoding"));
    click(&mut h, "Untied");
    click(&mut h, "Apply Untied once");
    assert!(!available(&h, "Run encoding"));
    let asked = words(&h).contains(HOT);
    if asked {
        declare(&mut h);
    }
    click(&mut h, "Check each key");
    if !asked {
        declare(&mut h);
    }
    require(&h, "What will happen");
    click(&mut h, "Run encoding");
    wait_for(&mut h, "Exception used · Untied");
    f.empty();
}
