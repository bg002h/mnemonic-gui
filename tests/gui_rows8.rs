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
    click(&mut h, "Signet");
    if q == INHERIT {
        click(&mut h, "Loss or theft");
    }
    fill(&mut h, "Cards", MR_CARD);
    h
}
fn tip(h: &mut Window, time: &str) {
    fill(h, "Height", "270000");
    fill(h, "Median time", time);
}

const CHAIN: &str = "Which records are still in force?";
const PERIOD: &str = "Which period applies?";
const LOST: &str = "Lost, stolen or not sure";
const GONE: &str = "Destroyed, I am sure";
const HELD: &str = "I have it in my hand";
const RUN: &str = "Run assessment";
const ORDER: &str = "sweep order: shape 0";
const VERDICT:&str="EMERGENCY. Whoever holds the ms1 plate of A can spend shape 0 now without anyone else: A alone meets its threshold. Sweep shape 0 first.";
fn hold(h: &mut Window, item: usize) {
    h.query_all_by_label(HELD)
        .filter(|n| n.is_clickable())
        .nth(item)
        .expect("item of a seat")
        .click();
    h.run();
}
// Each seat has a seed plate and a signer: items 0 and 1, then 2 and 3.
fn loss(answer: &str, held: bool) -> Window {
    let mut h = screen(false, INHERIT);
    click(&mut h, ALL);
    tip(&mut h, "1745700000");
    click(&mut h, "Yes");
    require(
        &h,
        "Do you know it was destroyed? If you are not sure, it counts as stolen.",
    );
    // The first seat's plate has the answer under test, its signer is in hand.
    click(&mut h, answer);
    hold(&mut h, 1);
    if held {
        hold(&mut h, 2);
        hold(&mut h, 3);
    }
    click(&mut h, "No seeds grown from another seat");
    h
}
fn assess(h: &mut Window) {
    click(h, "Read instructions");
    click(h, RUN);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn uncertain_loss_keeps_the_full_emergency_and_sweep_order() {
    let mut h = loss(LOST, true);
    assess(&mut h);
    wait_for(&mut h, "Act now");
    wait_for(&mut h, ORDER);
    let s = words(&h);
    assert!(s.find(VERDICT).unwrap() < s.find(ORDER).unwrap());
}
#[test]
#[ignore = "requires the pinned public programs"]
fn same_seed_plate_certainly_destroyed_is_not_stolen() {
    let mut h = loss(GONE, true);
    assess(&mut h);
    wait_for(
        &mut h,
        "no seat is left without a plate or signer: every shape spends as before",
    );
    assert!(!words(&h).contains("Act now") && !words(&h).contains(ORDER));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn unanswered_seat_is_not_safe_by_default() {
    // The second seat has no answer at all, then one of its two.
    for answered in [None, Some(2), Some(3)] {
        let mut h = loss(LOST, false);
        if let Some(item) = answered {
            hold(&mut h, item);
        }
        if available(&h, "Read instructions") {
            click(&mut h, "Read instructions");
        }
        assert!(!available(&h, RUN));
        assert!(!words(&h).contains("Completed"));
    }
}
#[test]
#[ignore = "requires the pinned public programs"]
fn no_completeness_confirmation_leaves_addenda_unresolved() {
    let mut h = screen(true, CHAIN);
    if available(&h, "Review chain") {
        click(&mut h, "Review chain");
    }
    require(&h, "A later card may be missing. Resolve the chain first.");
    assert!(!available(&h, "Run chain review"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn complete_set_can_reach_chain_review() {
    let mut h = screen(true, CHAIN);
    click(&mut h, ALL);
    click(&mut h, "Review chain");
    click(&mut h, "Run chain review");
    wait_for(&mut h, "b06b19baa520b11e");
}
fn period(time: &str) -> Window {
    let mut h = screen(false, PERIOD);
    click(&mut h, ALL);
    fill(&mut h, "Shape", "0");
    fill(&mut h, "Slot", "0");
    fill(&mut h, "Lead", "60d");
    tip(&mut h, time);
    require(&h, "Did you read it within the last day?");
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn old_observations_request_new_figures() {
    let mut h = period("1745700000");
    require(&h, "2025-04-26");
    click(&mut h, "No or not sure");
    if available(&h, "Check period") {
        click(&mut h, "Check period");
    }
    require(&h, "These observations may be stale. Get new figures.");
    assert!(!available(&h, "Run period check"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn consistent_observations_show_the_period() {
    let mut h = period("1745700000");
    click(&mut h, "Yes");
    click(&mut h, "Check period");
    click(&mut h, "Run period check");
    wait_for(&mut h, "epoch 0");
}
#[test]
#[ignore = "requires the pinned public programs"]
fn conflicting_clock_is_not_silently_accepted() {
    let mut h = period("1790000000");
    click(&mut h, "Yes");
    click(&mut h, "Check period");
    if available(&h, "Run period check") {
        click(&mut h, "Run period check");
    }
    wait_for(&mut h, "disagree");
    assert!(!words(&h).contains("Completed"));
}
