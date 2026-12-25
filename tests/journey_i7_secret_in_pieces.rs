//! A secret cut into pieces that the first rows check let through. Only
//! published test words and keys are used.

use mnemonic_gui::form::card_paste;
use mnemonic_gui::secrets::rows_refusal;

const WIF: &str = "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn";
const PHRASE: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
/// Real word cards of a keyless `wpkh` template: 22 words, and 21 with the
/// shortest integrity tag (`mnemonic word-card`, 0.111.0).
const CARDS: [&str; 2] = [
    "advice ability cereal gas lunar then guide abandon abandon abandon abandon cactus avoid alcohol arrest manage draft session length pen usual genuine",
    "advice ability category gas lion then gain abandon abandon abandon abandon cactus avoid alcohol arrest manage draft scale physical usual flame",
];

fn refused(form: &str, field: &str, rows: &[&str]) -> bool {
    rows_refusal(form, field, rows.iter().copied()).is_some()
}

#[test]
fn a_key_split_beside_a_short_row_is_a_key() {
    for rows in [
        vec![&WIF[..24], &WIF[24..48], &WIF[48..]],
        vec![&WIF[..20], &WIF[20..40], &WIF[40..], "hot"],
        vec!["@1", &WIF[..26], &WIF[26..]],
    ] {
        assert!(refused("mr lost-or-stolen", "<mr1 strings and ITEMs>", &rows), "{rows:?}");
    }
}

#[test]
fn a_phrase_in_word_rows_is_refused_in_capitals_and_with_a_bad_checksum() {
    let upper = PHRASE.to_uppercase();
    let capitals: Vec<&str> = upper.split(' ').collect();
    assert!(refused("mnemonic word-card", "<words>", &capitals), "capitals");
    let halves = [capitals[..6].join(" "), capitals[6..].join(" ")];
    assert!(refused("mnemonic word-card", "--decode-plate", &[&halves[0], &halves[1]]), "plates");
    for n in [12, 15, 18] {
        assert!(refused("mnemonic word-card", "<words>", &vec!["abandon"; n]), "{n} words");
    }
}

#[test]
fn seed_words_short_of_any_word_card_are_refused() {
    for n in [11, 13, 14, 16, 17, 19, 20] {
        assert!(refused("mnemonic word-card", "<words>", &vec!["abandon"; n]), "{n} words");
    }
}

#[test]
fn a_key_behind_another_long_row_or_with_a_short_end_is_a_key() {
    for rows in [
        vec!["coldstorage1", &WIF[..26], &WIF[26..]],
        vec![&WIF[..35], &WIF[35..45], &WIF[45..]],
    ] {
        assert!(refused("mr lost-or-stolen", "<mr1 strings and ITEMs>", &rows), "{rows:?}");
    }
}

#[test]
fn seedqr_digits_beside_another_digit_row_are_refused() {
    let mut four = vec!["0000"; 11];
    four.push("0003");
    for rows in [[&["9999"], &four[..]].concat(), [&four[..], &["2500"]].concat()] {
        assert!(refused("mt encode", "--input-value", &rows), "{rows:?}");
    }
}

#[test]
fn a_key_split_with_a_word_between_is_a_key() {
    for word in ["wallet", "100"] {
        for rows in [
            vec![&WIF[..24], word, &WIF[24..48], &WIF[48..]],
            vec![&WIF[..26], word, &WIF[26..]],
        ] {
            assert!(refused("mr lost-or-stolen", "<mr1 strings and ITEMs>", &rows), "{rows:?}");
        }
    }
}

/// A card whose words also pass a BIP-39 checksum (one in 128 of the 21-word
/// cards, one in 256 of the 24-word ones). `mnemonic word-card
/// --integrity-bits 33 --parity-words 2` of `wpkh(@0/<34;35>/*)`.
#[test]
fn a_word_card_with_a_right_bip39_checksum_stays_public() {
    let card = "advice ability label gas ritual then mesh abandon abandon abandon abandon cactus away dutch ecology act awake cloud gas photo tornado anger usual mistake";
    assert!(card.parse::<bip39::Mnemonic>().is_ok(), "the premise");
    let rows: Vec<&str> = card.split(' ').collect();
    assert!(!refused("mnemonic word-card", "<words>", &rows));
}

/// A word card typed row by row passes 11 to 20 words: the holder is told to
/// go on, not only to clear the field.
#[test]
fn a_word_card_being_typed_is_not_only_told_to_clear() {
    use mnemonic_gui::form::channels;
    use mnemonic_gui::schema::{self, FormState};
    let sch = &schema::mnemonic::SCHEMA;
    let sub = sch.subcommands.iter().find(|s| s.name == "word-card").unwrap();
    let st = FormState {
        positionals: CARDS[0].split(' ').take(14).map(str::to_string).collect(),
        ..FormState::default()
    };
    let why = match channels::plan(sch, sub, &st, &|_: &str| None, "linux") {
        Ok(_) => panic!("14 words run"),
        Err(e) => format!("{e:?}"),
    };
    assert!(why.contains("21 words or more: go on"), "{why}");
}

#[test]
fn real_word_cards_stay_public() {
    for card in CARDS {
        let rows: Vec<&str> = card.split(' ').collect();
        assert!(!refused("mnemonic word-card", "<words>", &rows), "{card}");
    }
    assert!(!refused("mnemonic word-card", "--decode-plate", &CARDS));
}

#[test]
fn entropy_in_short_groups_is_refused() {
    let groups = ["7f7f"; 8];
    for (form, field) in [("md compose", "--spend-path"), ("mk encode", "--policy-id-stub")] {
        assert!(refused(form, field, &groups), "{form} {field}");
        assert!(refused(form, field, &[&groups[..], &["hot"]].concat()), "{form} {field}, one more row");
    }
}

#[test]
fn seedqr_digits_in_rows_are_refused() {
    // `abandon` eleven times and `about`, as SeedQR writes them.
    let mut four = vec!["0000"; 11];
    four.push("0003");
    let mut eight = vec!["00000000"; 5];
    eight.push("00000003");
    for rows in [four.clone(), eight, [&four[..], &["hot"]].concat()] {
        assert!(refused("mt encode", "--input-value", &rows), "{rows:?}");
    }
}

#[test]
fn amounts_stay_public() {
    for rows in [
        vec!["100000"; 8],
        vec!["10000000"; 6],
        vec!["1000"; 12],
        vec!["2100000000000000"; 8],
        vec!["546"; 16],
    ] {
        assert!(!refused("mt encode", "--input-value", &rows), "{rows:?}");
    }
}

#[test]
fn the_note_does_not_repeat_the_pieces_of_a_key() {
    let text = format!("a: {}\nb: {}\nc: {}\nmk1qqqq", &WIF[..24], &WIF[24..48], &WIF[48..]);
    let ctx = egui::Context::default();
    let id = egui::Id::new("cards");
    let input = egui::RawInput { events: vec![egui::Event::Paste(text)], ..Default::default() };
    let mut seen = String::new();
    let out = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.memory_mut(|m| m.request_focus(id));
            card_paste::take(ui, id, true, card_paste::INTAKE);
            card_paste::note(ui, id);
        });
    });
    for s in &out.shapes {
        if let egui::Shape::Text(t) = &s.shape {
            seen.push_str(t.galley.text());
        }
    }
    assert!(seen.contains("Left out 3 lines that are not cards.") && !seen.contains("KwDi"), "{seen}");
}

#[test]
fn a_short_first_key_fragment_and_non_base58_gap_stay_private() {
    for rows in [vec![&WIF[..8], &WIF[8..]], vec![&WIF[..26], "wallet0label", &WIF[26..]]] {
        assert!(refused("mr lost-or-stolen", "<mr1 strings and ITEMs>", &rows));
    }
}

#[test]
fn long_damaged_seed_is_not_a_public_card() {
    for n in [21, 24] {
        assert!(refused("mnemonic word-card", "<words>", &vec!["abandon"; n]));
    }
}

#[test]
fn a_typo_does_not_make_a_phrase_public() {
    let mut words: Vec<_> = PHRASE.split_whitespace().collect();
    words[2] = "thannk";
    assert!(refused("mnemonic word-card", "<words>", &words));
}

#[test]
fn seedqr_without_leading_zero_or_with_one_numeric_gap() {
    let list = bip39::Language::English.word_list();
    let digits: Vec<_> = PHRASE.split_whitespace()
        .map(|w| format!("{:04}", list.iter().position(|v| *v == w).unwrap()))
        .collect();
    let mut rows: Vec<_> = digits.iter().map(String::as_str).collect();
    assert!(rows.iter().all(|s| !s.starts_with('0')));
    assert!(refused("mt encode", "--input-value", &rows));
    rows.insert(6, "1000");
    assert!(refused("mt encode", "--input-value", &rows));
}
