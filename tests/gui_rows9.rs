//! Public examples, pinned MR_BIN, no desktop or real node.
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
    schema::mr,
};
use std::time::{Duration, Instant};

type Window = Harness<'static, MnemonicGuiApp>;
fn open(task: &str, first: &str) -> Window {
    let state = AppState {
        active_tab: CliTab::Mnemonic,
        mnemonic_detect: Detected::NotFound,
        md_detect: Detected::NotFound,
        mk_detect: Detected::NotFound,
        me_detect: Detected::NotFound,
        ms_detect: Detected::NotFound,
        mr_detect: Detected::Found(
            form_parity_common::binary(&mr::SCHEMA)
                .expect("MR_BIN")
                .into(),
        ),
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

// The public Signet card from holder_forms. No seed or private key needed.
const MR_CARD: &str =
    "mr1ppgpq30yd2rzsgg874anyqpqggqpsfs2ye5hdsqyeeuq9uyw0za5zkux3r03w2v8kjwajslmc";
const MR_PLATES: [&str; 2] = [
    "@0=mk1ppycnxpqpcq6dsxh99eutks2lcpue0vssqygrqyqsqygpqyqsqyqgdv8eajk8446swutq7j9flqzf92wchsg34q5jhpu7n39e34mxny2vjvu mk1ppycnxpphv3pwzuwpyxlz26x2etne6srgugayskd2lkmpd6c3n8xj4ct6gdzy9lranv70kpeelvz2dm9u4fzvfngms3m0wtrnqek868fw",
    "@1=mk1pp8qwwpqpcq6dsxh9xux3r03lcpue0vssqygrqyqsqygrqyqsqyqgdv8e7wey5wz4t39s0zpt6xlsercwwvc09urz3y02mg6jh9rct60dadd mk1pp8qwwppv57zgcedfm04ek5a9azrvfcrgrw6a7xpthu9a75sngf0cq5ve5a8v2ehj2kremx3xygcqs592dfns88x9yrhduy6ht9rrkr04",
];
const MR_CHECKS: [&str; 2] = [
    "@0=sc:0033-79b1-95fd-3adc-cdf7-3d82-f247-e4cc",
    "@1=sc:f1b5-5f95-1b7e-a52b-2092-c0e1-9fdf-3fee",
];
const ISSUE: &str = "Where am I starting?";
const INHERIT: &str = "What can these papers tell me?";
const ALL: &str = "I have every card in this set";
fn screen(issue: bool, q: &str) -> Window {
    let (job, first) = if issue {
        ("Create or extend a Refugium", ISSUE)
    } else {
        ("Use the papers someone left me", INHERIT)
    };
    let mut h = open(job, first);
    if q != first {
        click(&mut h, q);
    }
    require(&h, q);
    if q == MEMBER {
        require(
            &h,
            "Do you want to receive money here, or find money that is already here?",
        );
        // The purpose comes before every other answer.
        assert!(!available(&h, "Signet"));
        click(&mut h, "Receive money");
    }
    click(&mut h, "Signet");
    fill(&mut h, "Cards", MR_CARD);
    h
}
fn tip(h: &mut Window, time: &str) {
    fill(h, "Height", "270000");
    fill(h, "Median time", time);
}

const MEMBER: &str = "Am I looking at the right wallet?";
const EXPORT: &str = "What do I carry home?";
const SEATS: &str = "Is each seat the one we meant?";
const SCOPE: &str = "Earlier periods are outside this range.";
const UNCHECKED: &str = "Parentage unchecked. A seat match alone cannot prove it.";
// mr address on Signet, shape 0, period 0, slot 0, receive indices 9 and 10.
const NINE: &str = "tb1qv8nqf96u0ndvlhfutnt5p2ppykn7g46lpp3d2e5ze6asl893s7yqdn8rgv";
const TEN: &str = "tb1q0yc46ylutrtdagl9tvcpk2k248zk2pznynuky43d7rh479mseyuqkerl59";
fn bind(h: &mut Window, checks: &[&str]) {
    click(h, ALL);
    fill(h, "Keys", &MR_PLATES.join("\n"));
    fill(h, "Seat checks", &checks.join("\n"));
}
fn verify(checks: &[&str]) -> Window {
    let mut h = screen(true, SEATS);
    bind(&mut h, checks);
    fill(&mut h, "Set ID", "b06b19baa520b11e");
    fill(&mut h, "Card digest", "dc724f72e062929b");
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn seat_agreement_is_not_parentage() {
    let mut h = verify(&MR_CHECKS);
    click(&mut h, "Check seats");
    click(&mut h, "Run seat check");
    wait_for(&mut h, UNCHECKED);
    require(&h, "b06b19baa520b11e");
    require(&h, "dc724f72e062929b");
    assert!(!words(&h).contains("Parentage verified"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn one_check_cannot_confirm_two_seats() {
    let mut h = verify(&MR_CHECKS[..1]);
    if available(&h, "Check seats") {
        click(&mut h, "Check seats");
    }
    assert!(!available(&h, "Run seat check"));
    assert!(!words(&h).contains("Completed"));
}
fn range(first: &str, last: &str) -> Window {
    let mut h = screen(false, EXPORT);
    bind(&mut h, &MR_CHECKS);
    fill(&mut h, "First period", first);
    fill(&mut h, "Last period", last);
    click(&mut h, "No child discovery");
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn limited_watch_only_range_keeps_exclusions() {
    let mut h = range("2", "3");
    click(&mut h, "Review heir export");
    click(&mut h, "Run export preview");
    wait_for(&mut h, SCOPE);
    let text = words(&h).to_lowercase();
    assert!(text.contains("watch-only") && text.contains("child"));
    require(&h, "2 … 3");
    assert!(!available(&h, "Save"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn changing_range_requires_another_review() {
    let mut h = range("2", "3");
    click(&mut h, "Review heir export");
    click(&mut h, "Run export preview");
    wait_for(&mut h, SCOPE);
    click(&mut h, "Change scope");
    assert!(!available(&h, "Run export preview"));
    assert!(!words(&h).contains("Completed"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn backwards_range_is_not_an_export() {
    let mut h = range("3", "2");
    if available(&h, "Review heir export") {
        click(&mut h, "Review heir export");
    }
    assert!(!available(&h, "Run export preview"));
}
fn member(reference: &str) -> Window {
    let mut h = screen(false, MEMBER);
    bind(&mut h, &MR_CHECKS);
    tip(&mut h, "1745700000");
    click(&mut h, "Yes");
    for (label, value) in [
        ("Period", "0"),
        ("Slot", "0"),
        ("Shape", "0"),
        ("Index", "9"),
        ("Reference address", reference),
    ] {
        fill(&mut h, label, value);
    }
    click(&mut h, "Receive branch");
    // The hot device of this set is not lost.
    click(&mut h, "No");
    click(&mut h, "Compare member and address");
    click(&mut h, "Run member comparison");
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn other_valid_receive_address_is_a_mismatch() {
    let mut h = member(TEN);
    wait_for(&mut h, "Address differs. Stop before using it.");
    assert!(!words(&h).contains("Address matches"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn address_pair_includes_the_requested_receive_index() {
    let mut h = member(NINE);
    wait_for(&mut h, "Address matches");
    require(&h, NINE);
    assert!(!words(&h).contains("Address differs."));
}
