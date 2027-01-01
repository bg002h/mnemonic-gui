//! The two public numbers in the task window, with the released ME_BIN.
#![cfg(all(feature = "gui", target_os = "linux"))]
mod task_window;
use std::os::unix::fs::PermissionsExt;
use task_window::*;

const CARDS: &str = include_str!("fixtures/tasks/mk.txt");
const TASK: &str = "Compare a backup with a device display";
const WHICH: &str = "Which number do I have?";
const SEALED: &str = "Was an encrypted section present? Choose Yes or No.";
/// Taken from the released `me hash --unsealed` and `--sealed`.
const PLAIN: &str = "c388 0d72 e0ef 17c4 d9c3 6856 b85a f2d8";
const WITH_SECTION: &str = "696c 459c b9ea 97c8 41a8 9e43 1f2c 90e0";
const DIGEST: &str = "126b b246 d246 eb5e 982b 9b3c 629e f3db";

fn mode(kind: &str) -> Window {
    let mut h = open(TASK, WHICH, None);
    click(&mut h, kind);
    click(&mut h, "Choose check");
    h
}
fn hash(cards: &str, sealed: &str) -> Window {
    let mut h = mode("Public hash");
    fill(&mut h, "Public records", cards);
    click(&mut h, sealed);
    click(&mut h, "Calculate public hash");
    run(&mut h, "hash");
    h
}
fn me(args: &[&str]) -> Vec<u8> {
    let out = std::process::Command::new(std::env::var_os("ME_BIN").unwrap())
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success());
    out.stdout
}

#[test]
#[ignore = "requires released ME_BIN"]
fn one_card_in_any_spelling_gives_one_number() {
    let grouped = CARDS
        .lines()
        .map(|l| {
            l.as_bytes()
                .chunks(4)
                .map(|c| std::str::from_utf8(c).unwrap())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    for cards in [
        CARDS.to_owned(),
        CARDS.to_ascii_uppercase(),
        CARDS.replace('\n', " \n\n"),
        grouped,
    ] {
        require(&hash(&cards, "No"), PLAIN);
        require(&hash(&cards, "Yes"), WITH_SECTION);
    }
    // The order stays as entered: another order is another number.
    let turned = CARDS.lines().rev().collect::<Vec<_>>().join("\n");
    absent(&hash(&turned, "No"), PLAIN);
}

#[test]
#[ignore = "requires released ME_BIN"]
fn the_display_reading_may_be_grouped_in_any_way() {
    let mut h = hash(CARDS, "No");
    for reading in [
        PLAIN.to_owned(),
        PLAIN.to_ascii_uppercase(),
        PLAIN.replace(' ', ""),
        PLAIN.replace(' ', "-"),
    ] {
        fill(&mut h, "Display reading", &reading);
        absent(&h, "Matches");
        click(&mut h, "Compare whole number");
        require(&h, "Matches");
        absent(&h, "Check the whole number.");
    }
    for reading in [WITH_SECTION, DIGEST] {
        fill(&mut h, "Display reading", reading);
        click(&mut h, "Compare whole number");
        require(&h, "Differs");
    }
    for reading in [" - ", &PLAIN[..34], "c388"] {
        fill(&mut h, "Display reading", reading);
        click(&mut h, "Compare whole number");
        require(&h, "Check the whole number.");
        absent(&h, "Matches");
        absent(&h, "Differs");
    }
}

#[test]
#[ignore = "requires released ME_BIN"]
fn the_sealed_question_is_never_answered_for_the_person() {
    let mut h = mode("Public hash");
    fill(&mut h, "Public records", CARDS);
    click(&mut h, "Calculate public hash");
    require(&h, SEALED);
    absent(&h, "What will happen");
    click(&mut h, "Yes");
    click(&mut h, "Calculate public hash");
    require(&h, "Encrypted section Yes");
    // Other records may come from another payload: the answer goes with them.
    click(&mut h, "Edit");
    let turned = CARDS.lines().rev().collect::<Vec<_>>().join("\n");
    fill(&mut h, "Public records", &turned);
    click(&mut h, "Calculate public hash");
    absent(&h, "What will happen");
}

#[test]
#[ignore = "requires released ME_BIN"]
fn a_systemwide_file_is_public_whole_and_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let put = |name: &str, bytes: &[u8]| {
        let p = dir.path().join(name);
        std::fs::write(&p, bytes).unwrap();
        // The window takes a file that only its owner can read.
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        p.to_str().unwrap().to_owned()
    };
    let pack = |records: &str| {
        let file = put("records", records.as_bytes());
        me(&["sysw", "pack", "--no-now", "--no-passphrase", "--in", &file])
    };
    let good = pack(CARDS);
    let path = put("good", &good);
    let mut h = mode("Systemwide digest");
    fill(&mut h, "Systemwide file", &path);
    click(&mut h, "Choose file");
    click(&mut h, "Read systemwide digest");
    run(&mut h, "digest");
    require(&h, DIGEST);

    // A change after the choice is noticed at the review.
    let mut h = mode("Systemwide digest");
    fill(&mut h, "Systemwide file", &path);
    click(&mut h, "Choose file");
    let turned = CARDS.lines().rev().collect::<Vec<_>>().join("\n");
    std::fs::write(&path, pack(&turned)).unwrap();
    click(&mut h, "Read systemwide digest");
    require(&h, "Input file changed. Review again.");
    absent(&h, "Calculated number");

    let refusal = "Use the offline computer. No records will follow you.";
    let mut flagged = good.clone();
    flagged[9] = 1;
    let mut secret = good.clone();
    secret[52..56].copy_from_slice(b"ms1q");
    for bytes in [
        flagged,
        secret,
        good[..good.len() - 1].to_vec(),
        pack("text:41"),
    ] {
        let path = put("other", &bytes);
        let mut h = mode("Systemwide digest");
        fill(&mut h, "Systemwide file", &path);
        click(&mut h, "Choose file");
        require(&h, refusal);
        absent(&h, "ms1q");
        absent(&h, "text:41");
    }
}

#[test]
#[ignore = "requires released ME_BIN"]
fn private_text_closes_every_field() {
    const SEED: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let mut pages = [
        (mode("Public hash"), "Public records"),
        (mode("Systemwide digest"), "Systemwide file"),
        (hash(CARDS, "No"), "Display reading"),
    ];
    for (h, name) in &mut pages {
        fill(h, name, SEED);
        require(h, "This looks private.");
        absent(h, "abandon");
    }
}

#[test]
fn a_refused_paste_says_why_until_something_is_entered() {
    let why = "That part is too long. Enter at most 8192 bytes.";
    let mut h = mode("Public hash");
    fill(&mut h, "Public records", &"z".repeat(9000));
    require(&h, why);
    fill(&mut h, "Public records", CARDS);
    absent(&h, why);
}
