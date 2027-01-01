//! Public examples, pinned ME_BIN, no desktop or real node.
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
    schema::me,
};
use std::time::{Duration, Instant};

type Window = Harness<'static, MnemonicGuiApp>;
fn open(task: &str, first: &str) -> Window {
    let state = AppState {
        active_tab: CliTab::Mnemonic,
        mnemonic_detect: Detected::NotFound,
        md_detect: Detected::NotFound,
        mk_detect: Detected::NotFound,
        me_detect: Detected::Found(
            form_parity_common::binary(&me::SCHEMA)
                .expect("ME_BIN")
                .into(),
        ),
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
                matches!(
                    n.role(),
                    Role::TextInput | Role::MultilineTextInput | Role::PasswordInput
                ) && !n.is_disabled()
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

const MD: &str = "md1pqpm6j8pqqxqqn59f2l6ztspjm";
// me hash --sealed / --unsealed on the same one-card public example.
const SEALED: &str = "0643 1b33 f437 8486 1917 0a01 6bcc 741b";
const CLEAR: &str = "ed44 5088 02cc ffa1 7978 9efe f4a4 98e4";
const DIGEST: &str = "7dec e72f 3669 92b0 4c31 1a4b 8b77 7483";
const CALC: &str = "Calculate public hash";
const MATCH: &str = "Public data matches. Private contents and recovery unchecked.";
const MISMATCH: &str = "Keep the original. Check type, order and completeness.";
fn start(kind: &str) -> Window {
    let mut h = open(
        "Compare a backup with a device display",
        "Which number do I have?",
    );
    require(&h, "These numbers measure different things.");
    click(&mut h, kind);
    click(&mut h, "Choose check");
    h
}
fn public(lines: &str) -> Window {
    let mut h = start("Public hash");
    fill(&mut h, "Public records", lines);
    h
}
fn calculate(answer: &str, expected: &str) -> Window {
    let mut h = public(MD);
    click(&mut h, answer);
    click(&mut h, CALC);
    click(&mut h, "Run hash");
    wait_for(&mut h, expected);
    assert!(!words(&h).contains(MATCH));
    h
}
fn compare(h: &mut Window, value: &str, ok: bool) {
    fill(h, "Display reading", value);
    click(h, "Compare whole number");
    require(h, if ok { MATCH } else { MISMATCH });
    assert!(!words(h).contains(if ok { MISMATCH } else { MATCH }));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn sealed_status_is_mandatory() {
    let mut h = public(MD);
    if available(&h, CALC) {
        click(&mut h, CALC);
    }
    require(&h, "Was an encrypted section present? Choose Yes or No.");
    assert!(!available(&h, "Run hash"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn sealed_hash_agreement_is_public_only() {
    let mut h = calculate("Yes", SEALED);
    compare(&mut h, &SEALED.replace(' ', ""), true);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn same_count_different_last_digit_is_not_a_match() {
    let mut h = calculate("No", CLEAR);
    compare(&mut h, &CLEAR.replace("98e4", "98e5"), false);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn truncated_display_cannot_match() {
    let mut h = calculate("No", CLEAR);
    fill(&mut h, "Display reading", &CLEAR[..CLEAR.len() - 1]);
    if available(&h, "Compare whole number") {
        click(&mut h, "Compare whole number");
    }
    assert!(!words(&h).contains(MATCH));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn seed_plate_among_public_records_blocks_review() {
    // Published BIP39 zero entropy vector.
    let mut h = public(&format!(
        "{MD}\nms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f"
    ));
    if available(&h, "No") {
        click(&mut h, "No");
    }
    if available(&h, CALC) {
        click(&mut h, CALC);
    }
    assert!(!available(&h, "Run hash") && !available(&h, "Compare whole number"));
    assert!(!words(&h).contains("What will happen"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn systemwide_number_is_not_the_public_hash() {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("public.bin");
    // Byte-for-byte me sysw pack --no-now --no-passphrase on MD.
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&path)
        .unwrap();
    file.write_all(&[
        77, 78, 69, 77, 83, 89, 83, 87, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 109, 100, 49, 112,
        113, 112, 109, 54, 106, 56, 112, 113, 113, 120, 113, 113, 110, 53, 57, 102, 50, 108, 54,
        122, 116, 115, 112, 106, 109,
    ])
    .unwrap();
    drop(file);
    let mut h = start("Systemwide digest");
    fill(&mut h, "Systemwide file", path.to_str().unwrap());
    click(&mut h, "Choose file");
    click(&mut h, "Read systemwide digest");
    click(&mut h, "Run digest");
    wait_for(&mut h, DIGEST);
    compare(&mut h, CLEAR, false);
}
