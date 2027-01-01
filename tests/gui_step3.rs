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
// Independently rendered using the published BIP39 zero-entropy example,
// account 0 at m/84'/1'/0'. md encode without keys supplies POLICY.
// mk encode --from-md1-set uses the corresponding fully keyed policy.
// md address with POLICY, KEY and index 7 gives the two addresses below.
const POLICY: &str = "md1pqpm6j8pqqxqqn59f2l6ztspjm";
const KEY:&str=concat!(
    "mk1pp5nhspqpcqum5dru3eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms3re96gd0lngh4st\n",
    "mk1pp5nhspp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02yskjjw7rhm3g2wavsl90q7d"
);
const XPUB:&str="tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
const ORIGIN: &str = "73c5da0a/84'/1'/0'";
const RECEIVE: &str = "tb1qfsryn6hh2yhpxpp7m9dh54x89wettyfk45jn6y";
const CHANGE: &str = "tb1qx82rjy3h09q55pvqwgea47f2cvvu8r66pfm8qu";

const IDENTITY: &str = "Does the reading belong here?";
const ADDRESS: &str = "Would I get the same address?";
const UNKNOWN: &str = "Readable · identity unconfirmed";
const DIFF: &str = "Address differs. Check branch and index.";

fn index_seven(h: &Window) {
    assert!(
        words(h)
            .split(|c: char| !c.is_alphanumeric())
            .any(|s| s == "7"),
        "missing separate derivation index"
    );
}
fn no_identity_match(h: &Window) {
    let text = words(h).to_lowercase();
    let terms = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    assert!(
        !terms.windows(2).any(|w| w == ["identity", "matches"]),
        "a partial result confirmed identity"
    );
}
fn read(question: &str) -> Window {
    let mut h = open("Read a damaged backup", "Which card is this?");
    click(&mut h, question);
    require(&h, question);
    require(&h, "Public records");
    h
}
fn record(kind: &str, card: &str) -> Window {
    let mut h = read(IDENTITY);
    click(&mut h, kind);
    fill(&mut h, "Confirmed record", card);
    h
}
fn compare(h: &mut Window) {
    click(h, "Compare records");
    require(h, "What will happen");
    click(h, "Run comparison");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_good_key_checksum_alone_leaves_identity_unchecked() {
    let mut h = record("Key card", KEY);
    compare(&mut h);
    wait_for(&mut h, UNKNOWN);
    require(&h, "Unchecked");
    no_identity_match(&h);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_readable_policy_is_not_an_independent_identity() {
    let mut h = record("Policy card", POLICY);
    compare(&mut h);
    wait_for(&mut h, UNKNOWN);
    require(&h, "Unchecked");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn key_and_independent_origin_agree() {
    let mut h = record("Key card", KEY);
    fill(&mut h, "Expected key", XPUB);
    fill(&mut h, "Expected origin", ORIGIN);
    compare(&mut h);
    wait_for(&mut h, "Matches");
    assert!(!words(&h).contains(UNKNOWN));
    require(&h, "Origin");
    assert!(!words(&h).contains("Differs"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn same_key_different_origin_blocks_the_identity_claim() {
    let mut h = record("Key card", KEY);
    fill(&mut h, "Expected key", XPUB);
    let other = "73c5da0a/84'/1'/3'";
    fill(&mut h, "Expected origin", other);
    compare(&mut h);
    wait_for(&mut h, "Differs");
    require(&h, ORIGIN);
    require(&h, other);
    no_identity_match(&h);
}
fn address(expected: &str) -> Window {
    let mut h = read(ADDRESS);
    fill(&mut h, "Expected address", expected);
    fill(&mut h, "Policy", POLICY);
    fill(&mut h, "Keys", KEY);
    fill(&mut h, "Index", "7");
    click(&mut h, "Receive");
    h
}
fn review(h: &Window, branch: &str) {
    require(h, "What will happen");
    require(h, "Signet");
    require(h, branch);
    index_seven(h);
    assert!(available(h, "Run address"));
}
fn receive(expected: &str) -> Window {
    let mut h = address(expected);
    click(&mut h, "Signet");
    click(&mut h, "Compare address");
    review(&h, "Receive");
    click(&mut h, "Run address");
    wait_for(&mut h, "No balance checked.");
    wait_for(
        &mut h,
        "This does not say that the address is safe. If a device of this set was lost, stolen or out of your control, do not receive here.",
    );
    require(&h, expected);
    require(&h, RECEIVE);
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn no_network_is_inferred_from_the_cards() {
    let mut h = address(RECEIVE);
    if available(&h, "Compare address") {
        click(&mut h, "Compare address");
    }
    assert!(!available(&h, "Run address"));
    assert!(!words(&h).contains("Matches"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn matching_receive_is_scoped_to_branch_and_index() {
    let h = receive(RECEIVE);
    require(&h, "Matches");
    require(&h, "Receive");
    index_seven(&h);
    assert!(!words(&h).contains(DIFF));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_change_address_on_receive_shows_both_full_values() {
    let h = receive(CHANGE);
    require(&h, DIFF);
    require(&h, "Differs");
    assert!(available(&h, "Try change"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn try_change_demands_another_review_and_replaces_the_comparison() {
    let mut h = receive(CHANGE);
    require(&h, DIFF);
    click(&mut h, "Try change");
    review(&h, "Change");
    assert!(!words(&h).contains(DIFF));
    assert!(!words(&h).contains("Matches"));
    click(&mut h, "Run address");
    wait_for(&mut h, "No balance checked.");
    wait_for(
        &mut h,
        "This does not say that the address is safe. If a device of this set was lost, stolen or out of your control, do not receive here.",
    );
    require(&h, "Matches");
    require(&h, CHANGE);
    require(&h, "Change");
    assert!(!words(&h).contains(DIFF));
    assert!(!words(&h).contains(RECEIVE));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_different_key_does_not_pass_on_a_fingerprint_alone() {
    let mut h = record("Key card", KEY);
    let second="tpubDC8msFGeGuwnP2xwTZBBZSie1BLgRAkJhgzpFYTdpGgZNzguXQhNDVWp7mJbHJUjQQvV2myLU9dkx67a7VAUnzY7yT7nvhHj7FgS4oNivvq";
    fill(&mut h, "Expected key", second);
    fill(&mut h, "Expected origin", ORIGIN);
    compare(&mut h);
    wait_for(&mut h, "Differs");
    require(&h, XPUB);
    require(&h, second);
    no_identity_match(&h);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn change_of_index_after_review_requires_a_fresh_decision() {
    let mut h = address(RECEIVE);
    click(&mut h, "Signet");
    click(&mut h, "Compare address");
    review(&h, "Receive");
    click(&mut h, "Edit");
    fill(&mut h, "Index", "8");
    assert!(!available(&h, "Run address"));
    assert!(!words(&h).contains("Matches"));
    click(&mut h, "Compare address");
    require(&h, "What will happen");
    assert!(words(&h)
        .split(|c: char| !c.is_alphanumeric())
        .any(|s| s == "8"));
    assert!(available(&h, "Run address"));
}
