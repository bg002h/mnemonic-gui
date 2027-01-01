//! Public examples, pinned MT_BIN, no desktop or real node.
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
    schema::mt,
};
use std::time::{Duration, Instant};

type Window = Harness<'static, MnemonicGuiApp>;
fn open(task: &str, first: &str, probe: &Probe) -> Window {
    let state = AppState {
        active_tab: CliTab::Mnemonic,
        mnemonic_detect: Detected::NotFound,
        md_detect: Detected::NotFound,
        mk_detect: Detected::NotFound,
        me_detect: Detected::NotFound,
        ms_detect: Detected::NotFound,
        mr_detect: Detected::NotFound,
        mt_detect: Detected::Found(
            form_parity_common::binary(&mt::SCHEMA)
                .expect("MT_BIN")
                .into(),
        ),
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(1620., 2800.))
        .with_max_steps(96)
        .build_state(
            |ctx, app: &mut MnemonicGuiApp| app.ui(ctx),
            MnemonicGuiApp::new_headless_tasks(state, None, None),
        );
    h.state_mut()
        .set_node_program_for_test(probe.0.path().join("bitcoin-cli"));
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

// The earlier task shell has no injection hook. Refuse to run against a real
// node in that case. The inherent test setter takes priority when present.
#[allow(dead_code)]
trait MissingNodeHook {
    fn set_node_program_for_test(&mut self, _: std::path::PathBuf) {
        panic!("offline node test hook missing");
    }
}
impl MissingNodeHook for MnemonicGuiApp {}
struct Probe(tempfile::TempDir);
impl Probe {
    fn new() -> Self {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("bitcoin-cli");
        std::fs::write(
            &file,
            r#"#!/bin/sh
echo called >> "${0%/*}/calls"
exit 1
"#,
        )
        .unwrap();
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o700)).unwrap();
        Self(dir)
    }
    fn quiet(&self) {
        assert!(
            !self.0.path().join("calls").exists(),
            "unexpected node invocation"
        );
    }
}
// Public regtest PARENT from card_forms, its unsigned PSBT with empty maps,
// and the ordered output of mt encode --offline.
const TX:&str="030000000001011e5a0c472d4b278c7e1855e4ee6145a703ec7ce793971772c11d04d5e03c41bf0000000000fdffffff0200f2052a0100000016001473ff93c90eade0c71d8a225933cf1a7e55be6aca00000000000000000451024e7302473044022017f8bec68586c89d8c4c5147c6ca23e13fc264ec924090dafb619b0545abe46602204307f45a7dea8b7cb2e1a0ba697593be72881da2679f5809ff1cc6b70ae2b5b0012103b838931c1c2bb76e4eb6d2e3f3ed0b171ce60dac725f6ce0636b98a899e6fc4a00000000";
const PSBT:&str="cHNidP8BAF8DAAAAAR5aDEctSyeMfhhV5O5hRacD7Hznk5cXcsEdBNXgPEG/AAAAAAD9////AgDyBSoBAAAAFgAUc/+TyQ6t4McdiiJZM88aflW+asoAAAAAAAAAAARRAk5zAAAAAAAAAAA=";
const PLATES: &str =
    "mt1p6n8jqq9qqqqvqqqqqqqyq3uksvguk5kfuv0cv9te8wv9z6wqlv0nne89chwtq36pq8thl88xhrhlcx
mt1p6n8jqq9qqp6hsrcsdlqqqqqqqqlhllllczqreq22spqqqqq9sqz3elly7fp6k7p3cpgg6vm600qe08
mt1p6n8jqq9qqzrk9zykfneud8u4d7dt9qqqqqqqqqqqqqq3gsynnnqfrnq3qzyqtl30s5n6jcy9lljhqy
mt1p6n8jqq9qqrc6zcdjya33x9z37xeg37z07zvnkfysysmtakrxc9gk47geszypps0aqensgljhreyfum
mt1p6n8jqq9qqytf774zmukts6pwnfwkfmuu5grk3x086cp8l3e34hpt3ttvqpyypmswq92gvlssz9t2tf
mt1p6n8jqq9qq9jvwpc2ahde8td5hr70ksk9cuucx6cujldnsxx6uc4zv7dlz2qqqqqqqurnx0v2xzmd9p";
const SCOPE: &str = "No node contacted. Signature acceptance and unspent status unknown.";
const FIRST: &str = "What did I receive?";
const ENCODE: &str = "What do I want on the plate?";
const CHECK: &str = "Did I read the same transaction back?";
const EXPORT: &str = "Should I expose the final bytes?";
fn screen(p: &Probe, q: &str) -> Window {
    let mut h = open("Check a transaction before storing it", FIRST, p);
    if q != FIRST {
        click(&mut h, q);
    }
    require(&h, q);
    h
}
fn checked(p: &Probe, q: &str) -> Window {
    let mut h = screen(p, q);
    fill(&mut h, "Original transaction", TX);
    fill(&mut h, "Plate readings", PLATES);
    click(&mut h, "Compare offline");
    click(&mut h, "Run comparison");
    wait_for(&mut h, SCOPE);
    assert!(!words(&h).contains(TX));
    p.quiet();
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn psbt_can_be_inspected_but_not_backed_up_as_signed() {
    let p = Probe::new();
    let mut h = screen(&p, FIRST);
    fill(&mut h, "Transaction or PSBT", PSBT);
    click(&mut h, "Inspect offline");
    click(&mut h, "Run inspection");
    wait_for(&mut h, "This is a PSBT. Inspection only.");
    for label in ["Run encoding", "Review byte export", "Broadcast"] {
        assert!(!available(&h, label));
    }
    p.quiet();
}
#[test]
#[ignore = "requires the pinned public programs"]
fn direct_plate_route_cannot_encode_psbt() {
    let p = Probe::new();
    let mut h = screen(&p, ENCODE);
    fill(&mut h, "Signed bytes", PSBT);
    click(&mut h, "Text");
    if available(&h, "Prepare records") {
        click(&mut h, "Prepare records");
    }
    assert!(!available(&h, "Run encoding"));
    p.quiet();
}
#[test]
#[ignore = "requires the pinned public programs"]
fn offline_comparison_never_calls_node() {
    let p = Probe::new();
    let mut h = checked(&p, CHECK);
    click(&mut h, "Check with a local node");
    require(&h, "Is that node your own?");
    assert!(!available(&h, "Run node check"));
    p.quiet();
}
#[test]
#[ignore = "requires the pinned public programs"]
fn failed_required_check_keeps_offline_result() {
    let p = Probe::new();
    let mut h = checked(&p, CHECK);
    click(&mut h, "Check with a local node");
    click(&mut h, "Require local node");
    assert!(!available(&h, "Run node check"));
    click(&mut h, "Yes, it is mine");
    click(&mut h, "Review node check");
    require(&h, "No broadcast is requested.");
    p.quiet();
    click(&mut h, "Run node check");
    wait_for(&mut h, "Required node check failed.");
    assert!(p.0.path().join("calls").is_file());
    h.run();
    require(&h, SCOPE);
    require(&h, "Required node check failed.");
    assert!(!words(&h).contains(TX));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn missing_last_part_blocks_node_and_export() {
    let p = Probe::new();
    let mut h = screen(&p, CHECK);
    fill(&mut h, "Original transaction", TX);
    fill(
        &mut h,
        "Plate readings",
        PLATES.rsplit_once('\n').unwrap().0,
    );
    if available(&h, "Compare offline") {
        click(&mut h, "Compare offline");
    }
    if available(&h, "Run comparison") {
        click(&mut h, "Run comparison");
        wait_for(&mut h, "missing");
    }
    assert!(!available(&h, "Check with a local node") && !available(&h, "Review byte export"));
    assert!(!words(&h).contains(SCOPE));
    p.quiet();
}
#[test]
#[ignore = "requires the pinned public programs"]
fn byte_export_warns_and_stays_concealed() {
    let p = Probe::new();
    let mut h = checked(&p, EXPORT);
    click(&mut h, "Review byte export");
    require(&h, "Anyone with these bytes may broadcast the transaction.");
    assert!(!words(&h).contains(TX));
    assert!(!available(&h, "Broadcast"));
    p.quiet();
}
