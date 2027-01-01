use super::*;
use egui::accesskit::Role;
use egui_kittest::{kittest::Queryable, Harness};

const KEY: &str = include_str!("../../../tests/fixtures/tasks/mk.txt");
const POLICY: &str = include_str!("../../../tests/fixtures/tasks/md.txt");
const TX: &str = include_str!("../../../tests/fixtures/tasks/mt.txt");
const REFUGE: &str = include_str!("../../../tests/fixtures/tasks/mr.txt");
const SOLO: &str = include_str!("../../../tests/fixtures/tasks/solo.txt");
const PLATES: &str = include_str!("../../../tests/fixtures/tasks/stripes.txt");
// mnemonic 0.119.0 word-card of a signet key card (BIP-39 entropy 0c x 16).
const WALLET12: &str = "abandon act sheriff gas noodle thing cotton abandon abandon abandon abandon artefact able early rate core bracket busy tip pave toilet negative spray half ask guitar tell exhaust plunge beef island can mutual ball guard excuse leisure produce purpose rebuild throw pulse door wage until grant project gaze gym thumb detect stand trust dinner foster raven field hair beach grow convince hazard sure glad retire usual end cage space enforce razor action consider romance pigeon lunch outdoor author possible elite royal vague crater";
const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

fn rows(s: &str) -> Vec<String> {
    s.lines().map(str::to_owned).collect()
}
fn grouped(s: &str) -> Vec<String> {
    let group = |l: &str| {
        let c: Vec<char> = l.chars().collect();
        c.chunks(5)
            .map(|x| x.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join(" ")
    };
    s.lines().map(group).collect()
}

fn window(kind: Kind) -> Harness<'static, Reader> {
    let mut reader = Reader::default();
    reader.kind = Some(kind);
    reader.first.push(String::new());
    reader.second.push(String::new());
    let programs = [(
        kind.tool(),
        super::super::program::Program {
            executable: Some("x".into()),
            ..Default::default()
        },
    )]
    .into_iter()
    .collect();
    let mut h = Harness::builder()
        .with_size(egui::vec2(950., 700.))
        .build_state(
            move |ctx, reader: &mut Reader| {
                egui::CentralPanel::default().show(ctx, |ui| reader.show(ui, &programs));
            },
            reader,
        );
    let role = if kind.words() {
        Role::PasswordInput
    } else {
        Role::TextInput
    };
    h.get_by_role(role).focus();
    h.run();
    h
}
fn type_keys(h: &mut Harness<'static, Reader>, text: &str) {
    for (i, c) in text.chars().enumerate() {
        h.input_mut().events.push(egui::Event::Text(c.to_string()));
        h.run();
        assert!(!h.state().closed, "closed at character {i}");
    }
}

#[test]
fn a_genuine_word_card_can_be_typed() {
    let mut h = window(Kind::KeyWords);
    type_keys(&mut h, WALLET12);
    h.get_by_label("Read parts").click();
    h.run();
    assert!(h.state().original.is_some());
}

#[test]
fn a_typed_seed_phrase_stops_at_read_and_a_pasted_one_at_once() {
    let mut h = window(Kind::KeyWords);
    h.input_mut().events.push(egui::Event::Paste(SEED.into()));
    h.run();
    assert!(h.state().closed);
    for input in [
        vec![SEED.to_owned()],
        SEED.split(' ').map(str::to_owned).collect(),
    ] {
        let mut r = Reader::default();
        r.kind = Some(Kind::KeyWords);
        r.first = input;
        r.check(Kind::KeyWords, false);
        assert!(r.closed && r.first.is_empty());
    }
}

#[test]
fn case_and_spacing_are_no_difference() {
    let mut bad = Vec::new();
    for (kind, t) in [
        (Kind::Key, KEY),
        (Kind::Policy, POLICY),
        (Kind::Transaction, TX),
        (Kind::Refugium, REFUGE),
    ] {
        let a = read(kind, &rows(t)).unwrap();
        for (n, v) in [
            ("groups", grouped(t)),
            ("capitals", rows(&t.to_uppercase())),
        ] {
            match read(kind, &v).map(|b| compare(&a, &b)) {
                Ok(Verdict::Same) => {}
                x => bad.push(format!("{kind:?} {n} {x:?}")),
            }
        }
    }
    let a = read(Kind::KeyWords, &rows(SOLO)).unwrap();
    for v in [SOLO.trim().to_uppercase(), SOLO.trim().replace(' ', "  ")] {
        if compare(&a, &read(Kind::KeyWords, &[v]).unwrap()) != Verdict::Same {
            bad.push("KeyWords".into());
        }
    }
    let mut p = rows(PLATES);
    p.swap(0, 1);
    if read(Kind::KeyWords, &p).is_ok() {
        bad.push("plates out of order".into());
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn what_the_program_refuses_is_not_read() {
    let mut bad = Vec::new();
    for version in [0u8, 1, 2] {
        let mut data = vec![0u8; 60];
        data[0] = version;
        if read(Kind::Refugium, &[mr_codec::codex32::wrap(&data).unwrap()]).is_ok() {
            bad.push(format!("mr string {version}"));
        }
    }
    if read(
        Kind::Refugium,
        &mr_codec::chunked::frame(&[9u8; 120], None).unwrap(),
    )
    .is_ok()
    {
        bad.push("mr chunks".into());
    }
    let id = "11".repeat(32);
    let set = mt_codec::string_layer::pipeline::encode(&[7u8; 150], &id).unwrap();
    if read(Kind::Transaction, &set).is_ok() {
        bad.push("mt no transaction".into());
    }
    let whole = mt_codec::decode(&rows(TX)).unwrap().bytes;
    let set = mt_codec::string_layer::pipeline::encode(&whole, &id).unwrap();
    if read(Kind::Transaction, &set).is_ok() {
        bad.push("mt other set number".into());
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_second_part_is_not_called_part_1_of_1() {
    let mut h = window(Kind::Key);
    h.state_mut().first = rows(KEY)[1..].to_vec();
    h.run();
    h.get_by_label("Read parts").click();
    h.run();
    assert!(h.query_by_label("Part 2 of 2. Find part 1.").is_some());
    assert!(
        h.query_by_label("Part 1 of 1").is_none(),
        "the window also says Part 1 of 1"
    );
}

#[test]
fn unrelated_private_shapes_never_make_a_reading() {
    let hex = "5eb00bbddcf069084889a8ab9155568165f5c453ccb85e70811aaed6f6da5fc1";
    let wif: String = "cMahea7zqjxrtgAbB7LSGbcQUr1uX1ojuat9jZodMN87JcbXMTcA"
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    for v in [hex, wif.as_str()] {
        let mut h = window(Kind::Key);
        h.input_mut().events.push(egui::Event::Paste(v.into()));
        h.run();
        if h.state().closed {
            continue;
        }
        h.get_by_label("Read parts").click();
        h.run();
        assert!(h.state().original.is_none());
    }
}

// A public keyless Signet policy with account 56 and a 33-bit tag.
// The 24 words also pass the BIP39 checksum. No seed is derived.
#[test]
fn short_policy_plate_with_a_valid_phrase_checksum_is_still_a_plate() {
    let text = include_str!("../../../tests/fixtures/tasks/short-policy.txt").trim();
    assert_eq!(text.split_whitespace().count(), 24);
    assert!(bip39::Mnemonic::parse_in(bip39::Language::English, text).is_ok());
    assert!(private(Kind::Key, text));
    let mut h = window(Kind::PolicyWords);
    h.input_mut().events.push(egui::Event::Paste(text.into()));
    h.run();
    assert!(!h.state().closed);
    h.get_by_label("Read parts").click();
    h.run();
    assert!(h.state().original.as_ref().is_some_and(|r| !r.corrected));
    assert!(read(Kind::KeyWords, &[text.into()]).is_err());
}

#[test]
fn grouped_record_fields_keep_card_boundaries_and_order() {
    for t in [KEY, POLICY, TX, REFUGE] {
        let lines = grouped(&t.to_uppercase());
        for sep in [" ", "\n"] {
            assert_eq!(super::checks::parts(&lines.join(sep)), rows(t))
        }
    }
}
