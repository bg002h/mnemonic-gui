//! Kit, loss and chain pages in the task window, with the released MR_BIN.
//! Testnet and signet cards made from published test seeds.
#![cfg(all(feature = "gui", target_os = "linux"))]
mod task_window;
use task_window::*;

const PAIR: &str = include_str!("fixtures/tasks/mr.txt");
const BASE: &str = include_str!("fixtures/tasks/chain/base.card");
const ADDENDUM: &str = include_str!("fixtures/tasks/chain/addendum.card");
const SUCCESSOR: &str = include_str!("fixtures/tasks/chain/successor.card");

const GONE: &str = "Destroyed, I am sure";
const LOST: &str = "Lost, stolen or not sure";
const MINE: &str = "I have it in my hand";
const NEVER: &str = "There never was one";

/// One answer for the plate and one for the signer of each seat, in order.
fn loss(net: &str, cards: &[&str], height: &str, time: &str, answers: &[&str]) -> Window {
    let mut h = open(
        "Use the papers someone left me",
        "What can these papers tell me?",
        None,
    );
    click(&mut h, net);
    click(&mut h, "Loss or theft");
    fill(&mut h, "Cards", &cards.concat());
    click(&mut h, "I have every card in this set");
    fill(&mut h, "Height", height);
    fill(&mut h, "Median time", time);
    click(&mut h, "Yes");
    for (i, answer) in answers.iter().enumerate() {
        nth(&mut h, answer, i);
    }
    click(&mut h, "Read instructions");
    run(&mut h, "assessment");
    h
}
fn pair(answers: &[&str]) -> Window {
    loss("Signet", &[PAIR], "270000", "1745700000", answers)
}
fn set(cards: &[&str], answers: &[&str]) -> Window {
    loss("Testnet", cards, "1000000", "1900000000", answers)
}

#[test]
#[ignore = "requires released MR_BIN"]
fn a_seat_without_plate_and_signer_is_said() {
    for signer in [GONE, NEVER] {
        let h = pair(&[GONE, signer, MINE, MINE]);
        require(&h, "frozen until height 1,260,000");
        absent(&h, "spends as before");
        absent(&h, "Act now");
    }
}

#[test]
#[ignore = "requires released MR_BIN"]
fn a_stolen_signer_with_the_plate_in_hand_can_still_be_swept() {
    let h = pair(&[MINE, LOST, MINE, MINE]);
    require(&h, "Act now");
    require(&h, "you can sweep shape 0 now with the seeds you hold");
    absent(&h, "you cannot sweep");
}

#[test]
#[ignore = "requires released MR_BIN"]
fn a_stolen_hot_device_is_an_emergency() {
    let card = [include_str!("fixtures/tasks/chain/hot.card")];
    let h = set(&card, &[MINE, MINE, MINE, MINE, LOST]);
    require(&h, "Act now");
    require(
        &h,
        "sweep order: the hot wallet that is child 24/0 of seed B and shape 1",
    );
    let h = set(&card, &[MINE, MINE, MINE, MINE, GONE]);
    absent(&h, "Act now");
    require(
        &h,
        "set up the hot wallet again on a new device from B's same child",
    );
    let h = set(&card, &[LOST, LOST, MINE, MINE, MINE]);
    require(&h, "you can sweep shape 1 now with the seeds you hold");
}

#[test]
#[ignore = "requires released MR_BIN"]
fn every_question_needs_an_answer() {
    let mut h = open(
        "Use the papers someone left me",
        "What can these papers tell me?",
        None,
    );
    click(&mut h, "Signet");
    click(&mut h, "Loss or theft");
    fill(&mut h, "Cards", PAIR);
    click(&mut h, "I have every card in this set");
    fill(&mut h, "Height", "270000");
    fill(&mut h, "Median time", "1745700000");
    click(&mut h, "Yes");
    for i in 0..3 {
        nth(&mut h, GONE, i);
    }
    click(&mut h, "Read instructions");
    require(&h, "Answer for every item.");
    nth(&mut h, MINE, 3);
    click(&mut h, "Read instructions");
    require(&h, "--destroyed ms1@0 --destroyed signer@0");
}

#[test]
#[ignore = "requires released MR_BIN"]
fn a_loss_in_a_set_with_later_cards_is_assessed() {
    for cards in [[BASE, ADDENDUM], [ADDENDUM, BASE]] {
        let h = set(&cards, &[MINE, MINE, MINE, MINE, MINE, MINE, LOST, LOST]);
        require(&h, "Not an emergency today.");
        require(&h, "sweep order: shape 0 of card 5d45d1560819f5ad");
        let h = set(&cards, &[LOST, LOST, MINE, MINE, MINE, MINE, MINE, MINE]);
        require(&h, "Act now");
        require(&h, "sweep order: shape 1 of card 137658e230acb187");
    }
    for cards in [[BASE, SUCCESSOR], [SUCCESSOR, BASE]] {
        let h = set(&cards, &[LOST, LOST, MINE, MINE, MINE, MINE]);
        require(&h, "Act now");
        require(&h, "Sweep shape 1 of card 26ad3b5d30da5640 first.");
        // The seat that changed: the program says which seed it means.
        require(&h, "On the replaced card 137658e230acb187 seat @2 was F");
    }
}

#[test]
#[ignore = "requires released MR_BIN"]
fn a_linked_set_shows_its_units_and_readable_paths() {
    for (cards, id) in [
        ([BASE, ADDENDUM], "e57ec4f8"),
        ([ADDENDUM, BASE], "93133d09"),
        ([SUCCESSOR, BASE], "bfae4198"),
    ] {
        let mut h = open("Create or extend a Refugium", "Where am I starting?", None);
        click(&mut h, "Testnet");
        click(&mut h, "Existing set");
        fill(&mut h, "Cards", &cards.concat());
        click(&mut h, "I have every card in this set");
        fill(&mut h, "Shape", "0");
        click(&mut h, "List units");
        run(&mut h, "unit list");
        require(&h, id);
        require(&h, "unit 0");
    }
    let mut h = open(
        "Create or extend a Refugium",
        "Which records are still in force?",
        None,
    );
    click(&mut h, "Testnet");
    fill(&mut h, "Cards", &[SUCCESSOR, BASE].concat());
    click(&mut h, "I have every card in this set");
    click(&mut h, "Review chain");
    run(&mut h, "chain review");
    require(&h, "@2 · m/270028'/1'/34'");
    absent(&h, "PathComponent");
}

#[test]
#[ignore = "requires released MR_BIN"]
fn a_loss_keeps_the_verdict_and_asks_for_new_observations_on_disagreement() {
    let bad = loss(
        "Signet",
        &[PAIR],
        "270000",
        "1790000000",
        &[MINE, LOST, MINE, MINE],
    );
    require(&bad, "Act now");
    require(&bad, "sweep order: shape 0");
    require(&bad, "The height and median time disagree.");
    require(&bad, "Get a new observation");
    absent(&bad, "Apply --accept-tip once");
    let good = pair(&[MINE, LOST, MINE, MINE]);
    absent(&good, "The height and median time disagree.");
}

#[test]
#[ignore = "requires released MR_BIN"]
fn the_live_hot_child_is_named_in_either_card_order() {
    let hot = include_str!("fixtures/tasks/chain/hot.card");
    for (later, child, shape, count) in [
        (
            include_str!("fixtures/tasks/chain/hot-short.card"),
            0,
            "f5b4b4fb96333161",
            5,
        ),
        (
            include_str!("fixtures/tasks/chain/hot-addendum.card"),
            0,
            "f5b4b4fb96333161",
            7,
        ),
        (
            include_str!("fixtures/tasks/chain/hot-successor.card"),
            1,
            "8cc49fbc9df2ae16",
            5,
        ),
    ] {
        for cards in [[hot, later], [later, hot]] {
            let mut answers = vec![MINE; count];
            answers[4] = LOST;
            let h = set(&cards, &answers);
            require(&h, "Act now");
            require(&h,&format!("sweep order: the hot wallet that is child 24/{child} of seed B and shape 1 of card {shape}"));
        }
    }
}
