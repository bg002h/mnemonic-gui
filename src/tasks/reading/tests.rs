use super::*;

// Public BIP39 vectors 1 and 2 on Signet, BIP84 slot 0, and their Word
// Cards (solo, four parity words, and two data plates with one parity).
// The regtest anchor payment and MR card come from the real-program tests.
const KEY: &str = include_str!("../../../tests/fixtures/tasks/mk.txt");
const OTHER: &str = include_str!("../../../tests/fixtures/tasks/other.txt");
const POLICY: &str = include_str!("../../../tests/fixtures/tasks/md.txt");
const TX: &str = include_str!("../../../tests/fixtures/tasks/mt.txt");
const REFUGE: &str = include_str!("../../../tests/fixtures/tasks/mr.txt");
const SOLO: &str = include_str!("../../../tests/fixtures/tasks/solo.txt");
const PLATES: &str = include_str!("../../../tests/fixtures/tasks/stripes.txt");
const PUBLIC_VECTOR: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

fn rows(input: &str) -> Vec<String> {
    input.lines().map(str::to_owned).collect()
}

#[test]
fn missing_first_part_names_the_gap_without_reordering() {
    for (kind, text) in [
        (Kind::Key, KEY),
        (Kind::Policy, POLICY),
        (Kind::Transaction, TX),
    ] {
        let pieces = rows(text);
        let msg = read(kind, &pieces[1..2]).unwrap_err();
        assert_eq!(msg, format!("Part 2 of {}. Find part 1.", pieces.len()));
        let mut shuffled = pieces.clone();
        shuffled.swap(0, 1);
        assert!(read(kind, &shuffled).is_err());
        assert!(read(kind, &[pieces[0].clone(), pieces[0].clone()]).is_err());
    }
    let mut mixed = rows(KEY);
    mixed[1] = rows(OTHER)[1].clone();
    assert!(read(Kind::Key, &mixed).is_err());
}

#[test]
fn a_confirmable_pair_needs_two_clean_complete_public_readings() {
    for (kind, text) in [
        (Kind::Key, KEY),
        (Kind::Policy, POLICY),
        (Kind::Transaction, TX),
        (Kind::Refugium, REFUGE),
        (Kind::KeyWords, SOLO),
        (Kind::KeyWords, PLATES),
    ] {
        let r = read(kind, &rows(text)).unwrap_or_else(|e| panic!("{kind:?}: {e}"));
        assert!(!r.corrected, "{kind:?}");
        assert_eq!(compare(&r, &r), Verdict::Same);
    }
    assert!(read(Kind::PolicyWords, &rows(SOLO)).is_err());
    assert!(read(Kind::Key, &rows(POLICY)).is_err());
    assert!(read(Kind::KeyWords, &rows(PLATES)[..1]).is_err());
    assert!(matches!(
        compare(
            &read(Kind::Key, &rows(KEY)).unwrap(),
            &read(Kind::Key, &rows(OTHER)).unwrap()
        ),
        Verdict::Different(_)
    ));
}

#[test]
fn even_two_recoverable_readings_stay_unresolved() {
    let damaged = |index: usize| {
        let mut v = rows(KEY);
        let replacement = if v[0].as_bytes()[index] == b'q' {
            "p"
        } else {
            "q"
        };
        v[0].replace_range(index..=index, replacement);
        read(Kind::Key, &v).unwrap()
    };
    let (one, two) = (damaged(36), damaged(37));
    assert!(one.corrected && two.corrected);
    assert_eq!(compare(&one, &two), Verdict::Unresolved);
    assert_eq!(compare(&one, &one), Verdict::Unresolved);
    assert_eq!(
        compare(&one, &read(Kind::Key, &rows(KEY)).unwrap()),
        Verdict::Unresolved
    );
}

#[test]
fn a_private_marker_closes_both_readings_including_on_paste() {
    use egui::TextBuffer;
    for (kind, value) in [
        (Kind::Key, "MS1"),
        (Kind::Policy, PUBLIC_VECTOR),
        (Kind::KeyWords, PUBLIC_VECTOR),
        (Kind::PolicyWords, "xprv"),
        (Kind::Transaction, "ms1"),
    ] {
        let mut dst = String::new();
        let mut stop = None;
        let mut editor = Checked {
            kind,
            dst: &mut dst,
            stop: &mut stop,
        };
        assert_eq!(editor.insert_text(value, 0), 0);
        assert!(dst.is_empty() && stop == Some(WRONG_DESK));
        let mut input = Reader {
            kind: Some(kind),
            first: rows(KEY),
            second: rows(OTHER),
            original: None,
            reading: None,
            error: None,
            ..Default::default()
        };
        input.close_private();
        assert!(input.closed && input.first.is_empty() && input.second.is_empty());
        assert!(input.original.is_none() && input.reading.is_none());
    }
    assert!(private(Kind::Policy, &"abandon ".repeat(12)));
    assert!(!private(Kind::KeyWords, SOLO));
    assert!(private(Kind::Key, SOLO));
}

#[test]
fn a_changed_row_invalidates_confirmation_and_order_can_be_undone() {
    let mut input = Reader {
        kind: Some(Kind::Key),
        first: rows(KEY),
        second: rows(KEY),
        original: Some(read(Kind::Key, &rows(KEY)).unwrap()),
        reading: Some(read(Kind::Key, &rows(KEY)).unwrap()),
        confirmed: true,
        error: None,
        ..Default::default()
    };
    input.edit(false, Edit::Swap(0, 1));
    assert!(!input.confirmed && input.original.is_none() && input.reading.is_none());
    assert_ne!(input.first, rows(KEY));
    assert_eq!(input.second, [String::new()]);
    input.edit(false, Edit::Undo);
    assert_eq!(input.first, rows(KEY));
}

#[test]
fn file_read_preserves_order_and_stops_at_a_private_marker() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("parts.txt");
    std::fs::write(&p, KEY).unwrap();
    let mut reader = Reader::default();
    reader.append_file(Kind::Key, false, &p);
    assert_eq!(reader.first, rows(KEY));
    #[cfg(unix)]
    {
        let other = tmp.path().join("symlink");
        std::os::unix::fs::symlink(&p, &other).unwrap();
        reader.append_file(Kind::Key, true, &other);
        assert!(reader.error.is_some() && reader.second == [String::new()]);
    }
    std::fs::write(&p, "ms1").unwrap();
    reader.append_file(Kind::Key, true, &p);
    assert!(reader.closed && reader.first.is_empty() && reader.second.is_empty());
}

#[test]
fn private_thresholds_for_languages_and_named_plates() {
    let non_english = bip39::Language::French.word_list()[10];
    assert!(private(
        Kind::Refugium,
        &format!("{non_english} ").repeat(12)
    ));
    assert!(private(Kind::Key, &"academic ".repeat(20)));
    assert!(private(Kind::KeyWords, &PUBLIC_VECTOR.to_uppercase()));
    assert!(read(
        Kind::KeyWords,
        &["abandon ".repeat(22), SOLO.trim().to_owned()]
    )
    .is_err());
}

#[test]
fn public_reader_from_the_window() {
    use crate::tasks::{program::Program, Desk};
    use egui_kittest::{kittest::Queryable, Harness};
    let mut desk = Desk::new(&crate::app::AppState::default());
    desk.programs.insert(
        CliTab::Mk,
        Program {
            executable: Some("mk".into()),
            ..Program::default()
        },
    );
    let mut h = Harness::builder()
        .with_size(egui::vec2(1200., 1600.))
        .with_max_steps(64)
        .build_state(
            |ctx, desk: &mut Desk| {
                desk.show(ctx, "Example");
            },
            desk,
        );
    let click = |h: &mut Harness<'_, Desk>, label: &str| {
        h.get_by_label(label).click();
        h.run();
    };
    click(&mut h, "Read a damaged backup");
    click(&mut h, "Key card");
    h.state_mut().reader.first = rows(KEY)[1..].to_vec();
    click(&mut h, "Read parts");
    assert!(h.query_by_label("Part 2 of 2. Find part 1.").is_some());
    assert!(h.query_by_label("Confirm reading").is_none());
    h.state_mut().reader.first = rows(KEY);
    h.run();
    click(&mut h, "Read parts");
    click(&mut h, "Independent reading");
    assert!(h.query_by_label("Did I copy it correctly?").is_some());
    h.state_mut().reader.second = rows(OTHER);
    h.run();
    click(&mut h, "Compare with the plate");
    assert!(h.query_by_label("Part 1 differs.").is_some());
    for label in ["Part 1", "Part 2"] {
        assert_eq!(h.query_all_by_label(label).count(), 2);
    }
    assert!(h.query_by_label("Confirm reading").is_none());
    h.state_mut().reader.second = rows(KEY);
    click(&mut h, "Compare with the plate");
    click(&mut h, "Confirm reading");
    assert!(h.state().reader.confirmed);
    click(&mut h, "End job");
    click(&mut h, "End job");
    assert!(h.state().reader.first.is_empty() && h.state().reader.second.is_empty());
}

#[test]
fn named_wrong_word_without_an_erasure_cannot_confirm() {
    // The released reader returns 16 and names a wrong final word on each.
    for plate in [
        SOLO,
        include_str!("../../../tests/fixtures/tasks/parity.txt"),
    ] {
        let mut words: Vec<_> = plate.split_whitespace().collect();
        let last = words.last_mut().unwrap();
        *last = if *last == "abandon" {
            "about"
        } else {
            "abandon"
        };
        let r = read(Kind::KeyWords, &[words.join(" ")]).unwrap();
        assert_eq!(compare(&r, &r), Verdict::Unresolved);
    }
}

#[test]
fn split_phrase_and_oversize_are_distinct_stops() {
    use egui::TextBuffer;
    let mut dst = String::new();
    let mut stop = None;
    let mut editor = Checked {
        kind: Kind::Key,
        dst: &mut dst,
        stop: &mut stop,
    };
    assert_eq!(editor.insert_text(&"z".repeat(MAX_ROW + 1), 0), 0);
    assert!(dst.is_empty());
    assert_eq!(stop, Some(TOO_LONG));

    let mut input = Reader::default();
    input.kind = Some(Kind::Key);
    input.first = PUBLIC_VECTOR
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    input.changed(false);
    assert!(input.closed && input.first.is_empty() && input.second.is_empty());
}

#[test]
fn private_paste_closes_the_public_window_form() {
    use egui::accesskit::Role;
    use egui_kittest::{kittest::Queryable, Harness};
    let mut reader = Reader::default();
    reader.kind = Some(Kind::Key);
    reader.first.push(String::new());
    reader.second = rows(KEY);
    let programs = [(
        CliTab::Mk,
        super::super::program::Program {
            executable: Some("mk".into()),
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
    h.get_by_role(Role::TextInput).focus();
    h.run();
    h.input_mut()
        .events
        .push(egui::Event::Paste(PUBLIC_VECTOR.to_owned()));
    h.run();
    assert!(h.state().closed && h.state().first.is_empty() && h.state().second.is_empty());
    assert!(h.query_by_label(WRONG_DESK).is_some());
    assert!(h.query_by_role(Role::TextInput).is_none());
    assert!(h.query_by_label("Read parts").is_none());
}

#[test]
fn policy_plate_is_distinct_from_a_key_plate_and_a_share() {
    let policy = rows(include_str!(
        "../../../tests/fixtures/tasks/policy-words.txt"
    ));
    let r = read(Kind::PolicyWords, &policy).unwrap();
    assert_eq!(compare(&r, &r), Verdict::Same);
    assert!(read(Kind::KeyWords, &policy).is_err());
    assert!(private(Kind::KeyWords, &"academic ".repeat(20)));
    assert!(read(Kind::PolicyWords, &["abandon ".repeat(45)]).is_err());
}
