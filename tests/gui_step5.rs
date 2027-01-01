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

// Public BIP39 examples, accounts at m/48'/1'/0'/2'. The order here is
// deliberately different from sorting the extended keys. The expected
// descriptor checksums and address are from the released md on Signet.
const FIRST: &str = "Whose key is whose?";
const BUILD: &str = "What should each person be able to do?";
const PATHS: &str = "Will the policy fit our plan?";
const VERIFY: &str = "Can another person check my work?";
const A:&str="[73c5da0a/48'/1'/0'/2']tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";
const B:&str="[b8688df1/48'/1'/0'/2']tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ";

const POLICY: &str = "md1pq2tvywz2sqrqscy95rfc5u9tw8r2d";
const CARDA:&str="mk1pppwv8pqpcqch8glfaeutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4vqjq8f972wxfwfgh\nmk1pppwv8pp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4g9es7xk7reuykd86j69e";
const CARDB:&str="mk1ppv5pypqpcqch8glf7ux3r03z5zrtp70vlv9wmd8c2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pez655nv6hcewgs5dl\nmk1ppv5pyppdnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d63jsyja2pf8sd4kjd7aue";
const OTHER:&str="mk1pp5nhspqpcqum5dru3eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms3re96gd0lngh4st\nmk1pp5nhspp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02yskjjw7rhm3g2wavsl90q7d";
const RECEIVE: &str = "tb1qaqsp0vzhywf3xryytthprhytg4drfdv4ctw4hy6eagu8wng3p8lq5vwtca";
const COIN: &str = "Accept coin type mismatch";
const COIN_WARNING: &str = "Coin type and network disagree.";
const COIN_EFFECT: &str = "This can describe a different wallet. Compare an independent address.";
const NO_KEY: &str = "Anyone can spend by this path once its condition is met. No key is needed.";
const COMPARE: &str = "Compare paths";
const RUN: &str = "Run comparison";
const HOT:&str="Has the hot device of this set, or anything synced with it, been lost, stolen or out of your control?";

fn question(q: &str) -> Window {
    let mut h = open("Set up a shared wallet", FIRST);
    click(&mut h, q);
    require(&h, q);
    require(&h, "Public records");
    h
}
fn choose(h: &mut Window, label: &str) {
    if available(h, label) {
        click(h, label);
    }
}
fn policy() -> Window {
    question(BUILD)
}
fn source(h: &mut Window, kind: &str, value: &str) {
    choose(h, kind);
    fill(h, kind, value);
}
fn before(h: &Window, a: &str, b: &str) {
    let text = words(h);
    let (_, rest) = text.split_once(a).expect("first binding is missing");
    assert!(rest.contains(b), "missing second binding or wrong order");
}
fn concrete() -> String {
    format!("wsh(multi(2,{A}/<0;1>/*,{B}/<0;1>/*))")
}
fn assert_no_verdict(h: &Window) {
    let text = words(h);
    assert!(!text.contains("Matches") && !text.contains("Completed"));
    assert!(!available(h, "Take selected items") && !available(h, "Save selected files"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn no_source_is_not_a_default_policy() {
    let mut h = policy();
    choose(&mut h, "Build policy");
    require(&h, "Choose one policy source.");
    assert!(!available(&h, "Run policy"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn an_ordered_descriptor_is_not_sorted_implicitly() {
    let mut h = policy();
    source(&mut h, "Descriptor", &concrete());
    click(&mut h, "Signet");
    click(&mut h, "Build policy");
    require(&h, "What will happen");
    before(&h, A, B);
    click(&mut h, "Run policy");
    wait_for(&mut h, "Completed");
    before(&h, "73c5da0a", "b8688df1");
    require(&h, "multi(2,");
    assert!(!words(&h).contains("sortedmulti("));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn duplicate_key_in_a_threshold_is_reported() {
    let mut h = policy();
    source(&mut h, "Descriptor", &concrete().replace(B, A));
    click(&mut h, "Signet");
    click(&mut h, "Build policy");
    choose(&mut h, "Run policy");
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let text = words(&h).to_lowercase();
        if text.contains("repeated key") || text.contains("duplicate key") {
            break;
        }
        assert!(Instant::now() < until, "no repeated-key warning");
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
    assert!(!available(&h, "Take selected items"));
}

fn keyless(md_only: bool) -> Window {
    let mut h = policy();
    source(
        &mut h,
        "Spend path",
        &format!("1of1\nkeyless,sha256={},older=144", "01".repeat(32)),
    );
    choose(&mut h, "Wsh");
    if md_only {
        click(&mut h, "Md only");
    }
    click(&mut h, "Build policy");
    assert!(!available(&h, "Run policy"));
    h
}
fn ask_experimental(h: &mut Window) {
    choose(h, "Experimental");
    require(h, "Experimental changes this check");
    require(h, NO_KEY);
    require(h, "144");
    require(
        h,
        "Admit key-less paths and unsorted-where-sorted-was-legal, with a warning",
    );
    assert!(!available(h, "Run policy"));
    assert!(available(h, "Apply Experimental once"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn keyless_path_can_be_declined_without_approving_anything() {
    let mut h = keyless(false);
    ask_experimental(&mut h);
    click(&mut h, "Go back");
    assert!(!available(&h, "Run policy"));
    assert_no_verdict(&h);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn keyless_requires_the_independent_md_only_choice() {
    let mut h = keyless(false);
    ask_experimental(&mut h);
    click(&mut h, "Apply Experimental once");
    assert!(!available(&h, "Run policy"));
    click(&mut h, "Build policy");
    choose(&mut h, "Run policy");
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let text = words(&h).to_lowercase();
        if text.contains("refused") || text.contains("stopped at") || text.contains("unavailable") {
            break;
        }
        assert!(Instant::now() < until, "expected refusal without md-only");
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
    assert!(!available(&h, "Take selected items"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn the_keyless_exception_is_specific_and_stays_on_the_output() {
    let mut h = keyless(true);
    ask_experimental(&mut h);
    click(&mut h, "Apply Experimental once");
    assert!(!available(&h, "Run policy"));
    click(&mut h, "Build policy");
    require(&h, "What will happen");
    require(&h, "Experimental");
    assert!(words(&h).contains("--md-only") || words(&h).contains("Md only"));
    click(&mut h, "Run policy");
    wait_for(&mut h, "Exception used · Experimental");
    require(&h, "144");
}
fn paths(first: &str) -> Window {
    let mut h = question(PATHS);
    source(&mut h, "Descriptor", &concrete().replace(A, first));
    click(&mut h, "Signet");
    h
}
fn changed() -> String {
    A.replace("48'/1'", "48'/0'")
}
#[test]
#[ignore = "requires the pinned public programs"]
fn normal_origins_need_no_coin_type_exception() {
    let mut h = paths(A);
    click(&mut h, COMPARE);
    require(&h, "What will happen");
    before(&h, A, B);
    assert!(!available(&h, COIN) && !words(&h).contains(COIN_WARNING));
    click(&mut h, RUN);
    wait_for(&mut h, "Completed");
}
fn coin_sheet() -> Window {
    let mut h = paths(&changed());
    click(&mut h, COMPARE);
    require(&h, COIN_WARNING);
    assert!(!available(&h, RUN));
    choose(&mut h, COIN);
    require(&h, "Accept coin type mismatch changes this check");
    require(&h, COIN_EFFECT);
    require(&h,concat!("Go on when an origin path's coin type (0h or 1h) disagrees with its key or the network; ",
 "the output is for the run's network, every path is kept as written, and a warning is printed each time"));
    require(&h, "48'/0'/0'/2'");
    require(&h, "Signet");
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn declining_the_coin_type_decision_leaves_the_original_origin() {
    let mut h = coin_sheet();
    click(&mut h, "Go back");
    require(&h, &changed());
    assert!(!available(&h, RUN));
    assert_no_verdict(&h);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn explicit_coin_type_decision_keeps_the_inconsistent_origin() {
    let mut h = coin_sheet();
    click(&mut h, "Apply Accept coin type mismatch once");
    assert!(!available(&h, RUN));
    click(&mut h, COMPARE);
    require(&h, "What will happen");
    require(&h, &changed());
    click(&mut h, RUN);
    wait_for(&mut h, "Exception used · Accept coin type mismatch");

    require(&h, &changed());
    assert!(!words(&h).contains("Address: Matches"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn costs_keep_paths_and_fee_assumptions_separate() {
    let mut h = question(PATHS);
    source(
        &mut h,
        "Miniscript",
        "or_d(pk(A),and_v(v:older(144),pk(B)))",
    );
    fill(&mut h, "Fee rate", "2");
    click(&mut h, COMPARE);
    require(&h, "What will happen");
    assert!(!available(&h, COIN));
    click(&mut h, RUN);
    wait_for(&mut h, "Completed");
    let text = words(&h);
    for amount in ["80", "86", "160", "172"] {
        assert!(
            text.split(|c: char| !c.is_numeric())
                .filter(|x| *x == amount)
                .count()
                >= 2,
            "missing per-path cost: {amount}"
        );
    }
    require(&h, "older");
    assert!(text.to_lowercase().contains("fee") || text.contains("sat/vB"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn unrelated_miniscript_does_not_offer_the_earlier_origin_override() {
    let mut h = coin_sheet();
    click(&mut h, "Go back");
    source(&mut h, "Miniscript", "pk(A)");
    assert!(!available(&h, COIN) && !available(&h, "Apply Accept coin type mismatch once"));
    assert!(!words(&h).contains("Exception used"));
}

const CHECK: &str = "Check shared wallet";
const RUN_CHECK: &str = "Run check";
fn shared(keys: &str) -> Window {
    let mut h = question(VERIFY);
    fill(&mut h, "Policy", POLICY);
    if !keys.is_empty() {
        fill(&mut h, "Keys", keys);
    }
    fill(&mut h, "Expected address", RECEIVE);
    fill(&mut h, "Index", "7");
    click(&mut h, "Signet");
    click(&mut h, "Receive");
    h
}
fn review_keys(h: &mut Window) {
    let asked = words(h).contains(HOT);
    if asked {
        click(h, "No");
    }
    click(h, CHECK);
    if !asked && words(h).contains(HOT) {
        click(h, "No");
    }
}
fn checked() -> Window {
    let mut h = shared(&format!("{CARDA}\n{CARDB}"));
    review_keys(&mut h);
    require(&h, "What will happen");
    require(&h, "Signet");
    before(
        &h,
        CARDA.lines().next().unwrap(),
        CARDB.lines().next().unwrap(),
    );
    click(&mut h, RUN_CHECK);
    wait_for(&mut h, "Matches");
    require(&h, RECEIVE);
    h
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_public_address_match_never_proves_key_possession() {
    let h = checked();
    let text = words(&h).to_lowercase();
    assert!(text.contains("possession") || text.contains("no proof"));
    assert!(!text.contains("possession: matches") && !text.contains("possession · matches"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn changing_the_card_order_invalidates_the_previous_result() {
    let mut h = checked();
    choose(&mut h, "Edit");
    click(&mut h, "Move down");
    assert_no_verdict(&h);
    assert!(!available(&h, RUN_CHECK));
    review_keys(&mut h);
    before(
        &h,
        CARDB.lines().next().unwrap(),
        CARDA.lines().next().unwrap(),
    );
    assert!(!words(&h).contains("Matches"));
}
#[test]
#[ignore = "requires the pinned public programs"]
fn a_missing_key_leaves_a_seat_open() {
    let mut h = shared(CARDA);
    review_keys(&mut h);
    choose(&mut h, RUN_CHECK);
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let text = words(&h).to_lowercase();
        if [
            "missing",
            "open seat",
            "unmatched",
            "unfilled",
            "seat 2",
            "key 2",
            "add key",
        ]
        .iter()
        .any(|s| text.contains(s))
        {
            break;
        }
        assert!(
            Instant::now() < until,
            "the missing second seat was not identified"
        );
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
    assert_no_verdict(&h);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn no_key_card_means_no_claim_of_possession() {
    let mut h = shared("");
    if available(&h, CHECK) {
        review_keys(&mut h);
    }
    assert!(!available(&h, RUN_CHECK));
    assert_no_verdict(&h);
}
#[test]
#[ignore = "requires the pinned public programs"]
fn an_unrelated_first_card_identifies_the_bad_row() {
    let mut h = shared(&format!("{OTHER}\n{CARDB}"));
    review_keys(&mut h);
    choose(&mut h, RUN_CHECK);
    wait_for(&mut h, "Key 1 conflicts with this policy.");
    assert_no_verdict(&h);
}
