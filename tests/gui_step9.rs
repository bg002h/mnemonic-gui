//! Seat, member and heir export pages in the task window, with the released MR_BIN.
//! Testnet and signet cards made from published test seeds.
#![cfg(all(feature = "gui", target_os = "linux"))]
mod task_window;
use task_window::*;

const PAIR: &str = include_str!("fixtures/tasks/mr.txt");
const PAIR_KEYS: &str = include_str!("fixtures/tasks/seats.txt");
const PAIR_CHECKS: &str = include_str!("fixtures/tasks/checks.txt");
const BASE: &str = include_str!("fixtures/tasks/chain/base.card");
const BASE_KEYS: &str = include_str!("fixtures/tasks/chain/base.keys");
const BASE_CHECKS: &str = include_str!("fixtures/tasks/chain/base.checks");
const ADDENDUM: &str = include_str!("fixtures/tasks/chain/addendum.card");
const ADDENDUM_KEYS: &str = include_str!("fixtures/tasks/chain/addendum.keys");
const ADDENDUM_CHECKS: &str = include_str!("fixtures/tasks/chain/addendum.checks");
const SUCCESSOR: &str = include_str!("fixtures/tasks/chain/successor.card");
const SUCCESSOR_KEYS: &str = include_str!("fixtures/tasks/chain/successor.keys");
const SUCCESSOR_CHECKS: &str = include_str!("fixtures/tasks/chain/successor.checks");

const BASE_ADDRESS: &str = "tb1qatxsav449d88z4t2xg8x9hhrm3nrejyh73wx7q2y8dnup2zc4nlq2c3gsm";
const ADDENDUM_ADDRESS: &str = "tb1q34dej5tyeq370rjmfpa2n8a7u7aw3p44k0q5umv77ptpruht4npq0kcmk2";
const SUCCESSOR_ADDRESS: &str = "tb1qkh2aku5pyuzjrluugv8qeuna2lmk6mkryvwggtrq2ag0fnr0g4dspr46ru";
const HEIRS: &str = "Use the papers someone left me";
const MATCHES: &str = "Address matches this period, branch and index.";

fn bare(checks: &str) -> String {
    checks
        .lines()
        .map(|l| l.split_once(':').unwrap().1.to_owned() + "\n")
        .collect()
}
fn seats(cards: &[&str], keys: &str, checks: &str, set: &str, digest: &str) -> Window {
    let mut h = open(
        "Create or extend a Refugium",
        "Is each seat the one we meant?",
        None,
    );
    click(&mut h, "Testnet");
    fill(&mut h, "Cards", &cards.concat());
    click(&mut h, "I have every card in this set");
    fill(&mut h, "Keys", keys);
    fill(&mut h, "Seat checks", checks);
    fill(&mut h, "Set ID", set);
    fill(&mut h, "Card digest", digest);
    click(&mut h, "Check seats");
    h
}
struct Look<'a> {
    net: &'a str,
    cards: &'a [&'a str],
    keys: &'a str,
    checks: String,
    tip: (&'a str, &'a str),
    spend: bool,
    kits: bool,
    period: &'a str,
    slot: &'a str,
    address: &'a str,
}
impl Look<'_> {
    fn fill(&self) -> Window {
        let mut h = open(HEIRS, "Am I looking at the right wallet?", None);
        click(
            &mut h,
            if self.spend {
                "Find money already here"
            } else {
                "Receive money"
            },
        );
        click(&mut h, self.net);
        fill(&mut h, "Cards", &self.cards.concat());
        click(&mut h, "I have every card in this set");
        fill(&mut h, "Height", self.tip.0);
        fill(&mut h, "Median time", self.tip.1);
        click(&mut h, "Yes");
        fill(&mut h, "Keys", self.keys);
        fill(&mut h, "Seat checks", &self.checks);
        for (field, value) in [
            ("Shape", "0"),
            ("Slot", self.slot),
            ("Period", self.period),
            ("Index", "0"),
        ] {
            fill(&mut h, field, value);
        }
        click(&mut h, "Receive branch");
        fill(&mut h, "Reference address", self.address);
        click(&mut h, "No");
        if self.kits {
            click(&mut h, "Every kit has it");
        }
        click(&mut h, "Compare member and address");
        h
    }
    /// The testnet cards are older than the release's anchor allows, so the
    /// first run asks for the one-time exception.
    fn run(&self) -> Window {
        let mut h = self.fill();
        run(&mut h, "member comparison");
        if words(&h).contains("Apply --accept-tip once") {
            click(&mut h, "Apply --accept-tip once");
            run(&mut h, "member comparison");
        }
        h
    }
}
fn linked<'a>(cards: &'a [&'a str], keys: &'a str, checks: &str, address: &'a str) -> Look<'a> {
    Look {
        net: "Testnet",
        cards,
        keys,
        checks: bare(checks),
        tip: ("1000000", "1900000000"),
        spend: false,
        kits: false,
        period: "0",
        slot: "0",
        address,
    }
}
fn pair<'a>(spend: bool, period: &'a str, slot: &'a str, address: &'a str) -> Look<'a> {
    Look {
        net: "Signet",
        cards: &[PAIR],
        keys: PAIR_KEYS,
        checks: PAIR_CHECKS.into(),
        tip: ("270000", "1745700000"),
        spend,
        kits: false,
        period,
        slot,
        address,
    }
}

#[test]
#[ignore = "requires released MR_BIN"]
fn seat_checks_are_taken_as_the_kit_prints_them() {
    let (set, digest) = ("aebe6356db547347", "137658e230acb187");
    let whole: String = BASE_CHECKS
        .lines()
        .map(|l| format!("--seat-check {l}\n"))
        .collect();
    for checks in [
        bare(BASE_CHECKS),
        BASE_CHECKS.to_owned(),
        BASE_CHECKS.replace("aebe6356db547347", "AEBE6356"),
        whole,
    ] {
        let mut h = seats(&[BASE], BASE_KEYS, &checks, set, digest);
        run(&mut h, "seat check");
        require(
            &h,
            "Membership checked against the supplied public bindings.",
        );
    }
    // The prefix is read, not dropped.
    let other = BASE_CHECKS.replace("aebe6356", "aebe6357");
    let h = seats(&[BASE], BASE_KEYS, &other, set, digest);
    require(&h, "Set ID differs.");
}

#[test]
#[ignore = "requires released MR_BIN"]
fn seats_of_a_set_with_later_cards_can_be_checked() {
    for (cards, keys, checks, set, digest, rest) in [
        (
            [BASE, ADDENDUM],
            BASE_KEYS,
            BASE_CHECKS,
            "aebe6356db547347",
            "137658e230acb187",
            "compared at seat @3 of card 2",
        ),
        (
            [ADDENDUM, BASE],
            ADDENDUM_KEYS,
            ADDENDUM_CHECKS,
            "40ca06694f00706b",
            "5d45d1560819f5ad",
            "compared at seats @1 of card 2",
        ),
        (
            [BASE, SUCCESSOR],
            BASE_KEYS,
            BASE_CHECKS,
            "aebe6356db547347",
            "137658e230acb187",
            "compared at seat @2 of card 2",
        ),
    ] {
        let mut h = seats(&cards, keys, &bare(checks), set, digest);
        run(&mut h, "seat check");
        require(&h, "card digest: matches");
        require(&h, rest);
    }
}

#[test]
#[ignore = "requires released MR_BIN"]
fn the_heir_export_works_for_one_period_and_for_linked_cards() {
    for (cards, keys, checks) in [
        (&[BASE][..], BASE_KEYS, BASE_CHECKS),
        (&[BASE, ADDENDUM], BASE_KEYS, BASE_CHECKS),
        (&[ADDENDUM, BASE], ADDENDUM_KEYS, ADDENDUM_CHECKS),
        (&[SUCCESSOR, BASE], SUCCESSOR_KEYS, SUCCESSOR_CHECKS),
    ] {
        let mut h = open(HEIRS, "What do I carry home?", None);
        click(&mut h, "Testnet");
        fill(&mut h, "Cards", &cards.concat());
        click(&mut h, "I have every card in this set");
        fill(&mut h, "Keys", keys);
        fill(&mut h, "Seat checks", &bare(checks));
        fill(&mut h, "First period", "0");
        fill(&mut h, "Last period", "0");
        click(&mut h, "No child discovery");
        click(&mut h, "Review heir export");
        run(&mut h, "export preview");
        require(&h, "This card has one period only.");
        absent(&h, "Periods after 0");
        let first_only = "This preview covers the first card only.";
        if cards.len() > 1 {
            require(&h, first_only)
        } else {
            absent(&h, first_only)
        }
    }
}

#[test]
#[ignore = "requires released MR_BIN"]
fn an_address_of_a_linked_set_is_compared() {
    let h = linked(&[BASE, ADDENDUM], BASE_KEYS, BASE_CHECKS, BASE_ADDRESS).run();
    require(&h, MATCHES);

    let later = [
        (
            [ADDENDUM, BASE],
            ADDENDUM_KEYS,
            ADDENDUM_CHECKS,
            ADDENDUM_ADDRESS,
        ),
        (
            [SUCCESSOR, BASE],
            SUCCESSOR_KEYS,
            SUCCESSOR_CHECKS,
            SUCCESSOR_ADDRESS,
        ),
    ];
    for (cards, keys, checks, address) in later {
        // To receive on a later card, every kit must have it.
        let mut look = linked(&cards, keys, checks, address);
        let mut h = look.fill();
        require(
            &h,
            "Did every holder confirm that their kit has the first card given here?",
        );
        absent(&h, "Run member comparison");
        click(&mut h, "Not every kit, or not sure");
        click(&mut h, "Compare member and address");
        require(&h, "Do not receive here until every kit has this card.");
        look.kits = true;
        require(&look.run(), MATCHES);
        // To find money, no such promise is needed.
        look.kits = false;
        look.spend = true;
        let h = look.run();
        require(&h, MATCHES);
        require(&h, "For comparison only. Do not receive here.");
        absent(&h, "before the first deposit");
    }
    // Old money on a replaced card can be found, and not received.
    let mut old = linked(&[BASE, SUCCESSOR], BASE_KEYS, BASE_CHECKS, BASE_ADDRESS);
    require(&old.run(), "This card was replaced.");
    old.spend = true;
    require(&old.run(), MATCHES);
}

#[test]
#[ignore = "requires released MR_BIN"]
fn old_money_on_a_later_card_is_compared_on_the_branch_shape_and_index_asked_for() {
    // `mr address` and `md address` agree on each of these.
    for (cards, keys, checks, shape, index, receive, change) in [
        (
            [ADDENDUM, BASE],
            ADDENDUM_KEYS,
            ADDENDUM_CHECKS,
            "0",
            "0",
            ADDENDUM_ADDRESS,
            "tb1qf6rm3dtmcccxnlgha7t3rchpytpxczn90pa4c4fzrtum4q2fxljsc7qjn7",
        ),
        (
            [SUCCESSOR, BASE],
            SUCCESSOR_KEYS,
            SUCCESSOR_CHECKS,
            "1",
            "7",
            "tb1q40sunryxxepuf9qkp7u7pqrg2pw3s29g05r9sqv4rumlrtsfhdvqr3dtwl",
            "tb1qlrunkjxmn5zux6g6qfu5h7hmvd5hfgqulk4mg8a0lgxppjx8v83qlmhxm5",
        ),
    ] {
        for (branch, address, matches) in [
            ("Receive branch", receive, true),
            ("Receive branch", change, false),
            ("Change branch", change, true),
            ("Change branch", receive, false),
        ] {
            let mut look = linked(&cards, keys, checks, address);
            look.spend = true;
            let mut h = look.fill();
            click(&mut h, "Edit");
            fill(&mut h, "Shape", shape);
            fill(&mut h, "Index", index);
            click(&mut h, branch);
            click(&mut h, "Compare member and address");
            run(&mut h, "member comparison");
            require(&h, "For comparison only. Do not receive here.");
            require(&h, if matches { MATCHES } else { "Address differs." });
            absent(&h, if matches { "Address differs." } else { MATCHES });
        }
    }
}

#[test]
#[ignore = "requires released MR_BIN"]
fn a_refused_period_or_slot_says_why_and_old_money_is_still_found() {
    for (period, slot, why, address) in [
        (
            "3",
            "0",
            "An heir’s search does not reach this period.",
            "tb1qshp37p9037jul0s3gf89hyqr0uypw4z0rf5xsvz4aptx0whjxspqq0ahdu",
        ),
        (
            "3",
            "15",
            "This slot is open.",
            "tb1q40dqap7lk8w94djh6luznxvl0yd969f58a7yhvf8wwkt6nk7dtzq4zpeza",
        ),
    ] {
        require(&pair(false, period, slot, address).run(), why);
        let h = pair(true, period, slot, address).run();
        require(&h, MATCHES);
        require(&h, "This comparison is not for receiving.");
    }
    require(
        &pair(false, "9489", "0", BASE_ADDRESS).run(),
        "This card has no such period.",
    );
}

#[test]
#[ignore = "requires released MR_BIN"]
fn only_a_confirmed_receipt_declares_the_kits_updated() {
    for spend in [false, true] {
        let review = pair(spend, "3", "15", BASE_ADDRESS).fill();
        for flag in ["--open-slot", "--beyond-horizon"] {
            if spend {
                require(&review, flag);
            } else {
                absent(&review, flag);
            }
        }
    }
    for (cards, keys, checks, address, digest) in [
        (
            [ADDENDUM, BASE],
            ADDENDUM_KEYS,
            ADDENDUM_CHECKS,
            ADDENDUM_ADDRESS,
            "5d45d1560819f5ad",
        ),
        (
            [SUCCESSOR, BASE],
            SUCCESSOR_KEYS,
            SUCCESSOR_CHECKS,
            SUCCESSOR_ADDRESS,
            "26ad3b5d30da5640",
        ),
    ] {
        let mut look = linked(&cards, keys, checks, address);
        let pending = look.fill();
        absent(&pending, "--kits-updated");
        absent(&pending, "Run member comparison");
        look.kits = true;
        let receive = look.fill();
        require(&receive, &format!("--kits-updated {digest}"));
        absent(&receive, "--open-slot");
        absent(&receive, "--beyond-horizon");
        look.spend = true;
        look.kits = false;
        let find = look.fill();
        require(&find, "--for-spend");
        absent(&find, "--kits-updated");
    }
}
