//! SPEC `design/SPEC_gui_positional_intake.md` §6, model tests 1-8 and the
//! hygiene tests 15-16 (egui-free part): the "Cards (any kind)" intake on
//! `mnemonic inspect` / `repair` / `verify-bundle` sorts pasted cards into the
//! existing `--ms1` / `--mk1` / `--md1` fields and never reaches argv itself.
//!
//! Every card here is a PUBLIC test vector (`ms vectors`, `mk vectors`, the
//! `md decode --help` example); none is a real secret. A refusal is checked to
//! carry the row number and never the row text.

use mnemonic_gui::form::card_intake::{
    plan_sort, sort_into_fields, targets_for, unsorted_count, CardKind, IntakeRefusal, Live,
    RefusalReason, INTAKE_KEY,
};
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::persistence::redact_for_persistence;
use mnemonic_gui::schema::{self, FlagValue, FormState, SubcommandSchema};

const MS_A: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MS_C: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqke34pjrgn5p6k";
const MK_A: &str = "mk1ppzg69pqpcq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3k5dvuamw3zatjhuw";
const MK_B: &str =
    "mk1ppzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83uwje5l4wv2xvcs55r3l5";
const MD: &str = "md1yqpqqxqq8xtwhw4xwn4qh";

fn sub(name: &str) -> &'static SubcommandSchema {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap()
}

fn with_intake(mut st: FormState, rows: &[&str]) -> FormState {
    st.secret_widgets.insert(
        INTAKE_KEY.to_string(),
        rows.iter().map(|r| SecretLineEdit::from_text(r)).collect(),
    );
    st
}

fn text_rows(st: &FormState, flag: &str) -> Vec<String> {
    st.values
        .iter()
        .filter(|(k, _)| k == flag)
        .map(|(_, v)| match v {
            FlagValue::Text(t) => t.clone(),
            other => panic!("{flag}: not text: {other:?}"),
        })
        .collect()
}

fn secret_rows(st: &FormState, flag: &str) -> Vec<String> {
    st.secret_widgets
        .get(flag)
        .map(|rows| rows.iter().map(|w| w.as_string().to_string()).collect())
        .unwrap_or_default()
}

fn sort(name: &str, st: &mut FormState) -> Result<usize, IntakeRefusal> {
    sort_into_fields("mnemonic", sub(name), st)
}

/// The refusal names the row and never echoes the row text.
fn assert_no_echo(r: &IntakeRefusal, row_text: &str) {
    let shown = r.to_string();
    assert!(shown.contains(&format!("row {}", r.row + 1)), "{shown}");
    for part in row_text.split(|c: char| c.is_whitespace() || c == ',') {
        if part.len() >= 8 {
            assert!(!shown.contains(part), "the refusal echoes row text");
        }
    }
}

const ALL: Live = Live {
    ms1: true,
    mk1: true,
    md1: true,
};

#[test]
fn sort_appends_in_toolkit_merge_order() {
    for name in ["inspect", "repair", "verify-bundle"] {
        let st = FormState::from_pairs(vec![
            ("--mk1", FlagValue::Text("mk1first".into())),
            ("--md1", FlagValue::Text("md1first".into())),
        ]);
        let mut st = with_intake(st, &[MD, MK_A, MK_B]);
        assert_eq!(sort(name, &mut st), Ok(3), "{name}");
        assert_eq!(text_rows(&st, "--mk1"), ["mk1first", MK_A, MK_B], "{name}");
        assert_eq!(text_rows(&st, "--md1"), ["md1first", MD], "{name}");
        assert_eq!(unsorted_count("mnemonic", name, &st), 0);
    }
    // verify-bundle's --ms1 repeats: an existing card stays first.
    let mut st = FormState::default();
    st.secret_widgets
        .insert("--ms1".into(), vec![SecretLineEdit::from_text(MS_C)]);
    let mut st = with_intake(st, &[MS_A, MS_C]);
    assert_eq!(sort("verify-bundle", &mut st), Ok(2));
    assert_eq!(secret_rows(&st, "--ms1"), [MS_C, MS_A, MS_C]);
}

#[test]
fn sort_matches_classify_hrp_prefix_case_insensitively() {
    let t = targets_for("mnemonic", "inspect").unwrap();
    let ms = MS_A.to_uppercase();
    let mk = format!("Mk1{}", &MK_A[3..]);
    let md = format!("MD1{}", &MD[3..]);
    let plan = plan_sort(&[&ms, &mk, &md], 0, ALL, t).unwrap();
    let kinds: Vec<CardKind> = plan.moves.iter().map(|m| m.kind).collect();
    assert_eq!(kinds, [CardKind::Ms1, CardKind::Mk1, CardKind::Md1]);
}

#[test]
fn sort_refuses_unknown_prefix_whole_batch_without_echo() {
    let bad = "xq1zebrafishdistinctive";
    let mut st = with_intake(FormState::default(), &[MK_A, bad]);
    let r = sort("inspect", &mut st).unwrap_err();
    assert_eq!(r.row, 1);
    assert_eq!(r.reason, RefusalReason::UnknownPrefix);
    assert_no_echo(&r, bad);
    assert!(text_rows(&st, "--mk1").is_empty(), "nothing moves");
    assert_eq!(unsorted_count("mnemonic", "inspect", &st), 2);
}

#[test]
fn sort_refuses_second_ms1_on_inspect_and_repair() {
    for name in ["inspect", "repair"] {
        // The field is filled and the batch holds one ms1.
        let mut st = FormState::default();
        st.secret_widgets
            .insert("--ms1".into(), vec![SecretLineEdit::from_text(MS_C)]);
        let mut st = with_intake(st, &[MK_A, MS_A]);
        let r = sort(name, &mut st).unwrap_err();
        assert_eq!(
            (r.row, r.reason.clone()),
            (1, RefusalReason::Ms1FieldFilled)
        );
        assert_no_echo(&r, MS_A);
        assert_eq!(secret_rows(&st, "--ms1"), [MS_C]);
        assert!(text_rows(&st, "--mk1").is_empty());

        // Two ms1 rows.
        let mut st = with_intake(FormState::default(), &[MS_A, MS_C]);
        let r = sort(name, &mut st).unwrap_err();
        assert_eq!((r.row, r.reason.clone()), (1, RefusalReason::SecondMs1));
        assert!(secret_rows(&st, "--ms1").is_empty());
    }
    // verify-bundle accepts both cases.
    let mut st = FormState::default();
    st.secret_widgets
        .insert("--ms1".into(), vec![SecretLineEdit::from_text(MS_C)]);
    let mut st = with_intake(st, &[MS_A]);
    assert_eq!(sort("verify-bundle", &mut st), Ok(1));
    let mut st = with_intake(FormState::default(), &[MS_A, MS_C]);
    assert_eq!(sort("verify-bundle", &mut st), Ok(2));
}

#[test]
fn empty_rows_are_ignored() {
    let mut st = with_intake(FormState::default(), &["", MK_A, ""]);
    assert_eq!(unsorted_count("mnemonic", "inspect", &st), 1);
    assert_eq!(sort("inspect", &mut st), Ok(1));
    assert_eq!(text_rows(&st, "--mk1"), [MK_A]);
    assert!(
        !st.secret_widgets.contains_key(INTAKE_KEY),
        "left-behind blank rows are removed"
    );
    // A batch of only blank rows sorts nothing and refuses nothing; a
    // whitespace-only row is blank too (it neither blocks Run nor sorts).
    let mut st = with_intake(FormState::default(), &["", "  \t "]);
    assert_eq!(unsorted_count("mnemonic", "inspect", &st), 0);
    assert_eq!(sort("inspect", &mut st), Ok(0));
}

#[test]
fn sort_refuses_multi_card_row_without_echo() {
    let glued_upper = format!("{}{}", MK_B.to_uppercase(), MS_A.to_uppercase());
    let cases: Vec<(String, RefusalReason)> = vec![
        (format!("{MK_A}\n{MS_A}"), RefusalReason::LineBreak),
        (format!("{MK_A}\r{MS_A}"), RefusalReason::LineBreak),
        (format!("{MK_A} {MS_A}"), RefusalReason::MoreThanOneCard),
        (format!("{MK_A},{MS_A}"), RefusalReason::MoreThanOneCard),
        (format!("{MD} {MK_B}"), RefusalReason::MoreThanOneCard),
        (format!("{MK_B}{MS_A}"), RefusalReason::MoreThanOneCard),
        (glued_upper, RefusalReason::MoreThanOneCard),
    ];
    for (row, want) in &cases {
        let mut st = with_intake(FormState::default(), &[MD, row]);
        let r = sort("verify-bundle", &mut st).unwrap_err();
        assert_eq!(r.row, 1);
        assert_eq!(&r.reason, want);
        assert_no_echo(&r, row);
        assert!(text_rows(&st, "--mk1").is_empty() && text_rows(&st, "--md1").is_empty());
        assert!(secret_rows(&st, "--ms1").is_empty());
    }
    // A display-grouped single card is one card.
    let grouped: String = MS_A
        .as_bytes()
        .chunks(5)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    let mut st = with_intake(FormState::default(), &[&grouped]);
    assert_eq!(sort("inspect", &mut st), Ok(1));
    assert_eq!(secret_rows(&st, "--ms1"), [grouped]);
    // Rule 3 on its own: `ms1` behind the start of a row with one `1`.
    let t = targets_for("mnemonic", "inspect").unwrap();
    let r = plan_sort(&["md0ms1qqqq"], 0, ALL, t).unwrap_err();
    assert_eq!(r.reason, RefusalReason::Ms1NotAtStart);
}

/// Review I2 / M2: a public-first row whose second card lost its ASCII `1`
/// (OCR `l`/`I`, fullwidth U+FF11, superscript U+00B9, or glued with no
/// space) is refused, naming the row only; a row with no `1` says so.
#[test]
fn sort_refuses_public_row_hiding_a_damaged_ms1() {
    let tail = &MS_A[4..];
    let t = targets_for("mnemonic", "repair").unwrap();
    let cases: Vec<(String, RefusalReason)> = vec![
        (
            format!("{MK_A} msl0{tail}"),
            RefusalReason::LaterGroupStartsMs,
        ),
        (
            format!("{} MSI0{}", MK_A.to_uppercase(), tail.to_uppercase()),
            RefusalReason::LaterGroupStartsMs,
        ),
        (
            format!("{MD},msl0{tail}"),
            RefusalReason::LaterGroupStartsMs,
        ),
        (
            format!("{MD};msl0{tail}"),
            RefusalReason::LaterGroupStartsMs,
        ),
        (
            format!("{MD} (msl0{tail})"),
            RefusalReason::LaterGroupStartsMs,
        ),
        (
            format!("\"{MD}\", \"msl0{tail}\""),
            RefusalReason::UnknownPrefix,
        ),
        (
            // JSON-style join, the row starting inside the list.
            format!("{MD}\", \"msl0{tail}\""),
            RefusalReason::LaterGroupStartsMs,
        ),
        (format!("{MK_A}q"), RefusalReason::TooLong { max: 111 }),
        (
            format!("md1{}", "q".repeat(94)),
            RefusalReason::TooLong { max: 96 },
        ),
        (format!("{MK_B}ms\u{FF11}0{tail}"), RefusalReason::NotAscii),
        (format!("{MD}ms\u{B9}0{tail}"), RefusalReason::NotAscii),
        (format!("{MK_A}\u{A0}{MD}"), RefusalReason::MoreThanOneCard),
        (
            format!("{MK_B}msl0{tail}"),
            RefusalReason::TooLong { max: 111 },
        ),
        (
            format!("{MD}{}", &MK_B[3..]),
            RefusalReason::TooLong { max: 96 },
        ),
        (format!("msl0{tail}"), RefusalReason::NoSeparator),
        (
            format!("MSI0{}", tail.to_uppercase()),
            RefusalReason::NoSeparator,
        ),
    ];
    for (row, want) in &cases {
        let r = plan_sort(&[MD, row], 0, ALL, t).unwrap_err();
        assert_eq!((r.row, &r.reason), (1, want));
        assert_no_echo(&r, row);
        let mut st = with_intake(FormState::default(), &[MD, row]);
        assert!(sort("repair", &mut st).is_err());
        assert!(text_rows(&st, "--mk1").is_empty() && text_rows(&st, "--md1").is_empty());
    }
    // A non-ASCII space inside one public card is refused too (fail closed).
    let nbsp = format!("{}\u{A0}{}", &MK_A[..20], &MK_A[20..]);
    assert_eq!(
        plan_sort(&[&nbsp], 0, ALL, t).unwrap_err().reason,
        RefusalReason::NotAscii
    );
    // The longest valid cards of each kind still sort, grouped or not.
    let (mk, md) = bundle_cards();
    let mut all: Vec<String> = mk.iter().chain(&md).map(|c| c.to_string()).collect();
    let grouped: String = mk[0]
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    if !grouped.split(' ').skip(1).any(|g| g.starts_with("ms")) {
        all.push(grouped);
    }
    // The cap boundary: 111 / 96 characters sort (planning checks no
    // checksum); 112 / 97 are refused above.
    all.push(format!("md1{}", "q".repeat(93)));
    let rows: Vec<&str> = all.iter().map(String::as_str).collect();
    assert!(plan_sort(&rows, 0, ALL, t).is_ok());
    assert_eq!(
        mk.iter().map(|c| c.len()).max(),
        Some(111),
        "fixture holds a max-length mk1"
    );
}

fn bundle_cards() -> (Vec<&'static str>, Vec<&'static str>) {
    let text = include_str!("../fixtures/card_intake/bundle-2of2.txt");
    (
        text.lines().filter(|l| l.starts_with("mk1")).collect(),
        text.lines().filter(|l| l.starts_with("md1")).collect(),
    )
}

/// Review M5: a sorted form plans exactly as the same form typed by hand, so
/// the T2 / T3' real-binary corpus (which drives typed fields) covers the
/// sorted path; no separate sorted-field cases are added there.
#[test]
fn sorted_state_plans_exactly_like_the_typed_state() {
    use mnemonic_gui::form::channels;
    for name in ["inspect", "repair", "verify-bundle"] {
        let mut sorted = with_intake(FormState::default(), &[MS_A, MK_A, MK_B, MD]);
        sort(name, &mut sorted).unwrap();
        let mut typed = FormState::from_pairs(vec![
            ("--mk1", FlagValue::Text(MK_A.into())),
            ("--mk1", FlagValue::Text(MK_B.into())),
            ("--md1", FlagValue::Text(MD.into())),
        ]);
        typed
            .secret_widgets
            .insert("--ms1".into(), vec![SecretLineEdit::from_text(MS_A)]);
        for os in ["linux", "macos", "windows"] {
            let plan = |st: &FormState| {
                channels::plan(
                    &schema::mnemonic::SCHEMA,
                    sub(name),
                    st,
                    &|_: &str| None,
                    os,
                )
            };
            assert!(plan(&sorted) == plan(&typed), "{name}/{os}: plans differ");
        }
    }
}

#[test]
fn sort_stores_trimmed_original_case_bytes() {
    let upper = MS_A.to_uppercase();
    let padded = format!("  {upper}\t ");
    let mixed = format!(" {}{} ", MK_A[..10].to_uppercase(), &MK_A[10..]);
    let mut st = with_intake(FormState::default(), &[&padded, &mixed]);
    assert_eq!(sort("inspect", &mut st), Ok(2));
    assert_eq!(secret_rows(&st, "--ms1"), [upper]);
    assert_eq!(text_rows(&st, "--mk1"), [mixed.trim().to_string()]);
}

#[test]
fn sort_refuses_while_bundle_json_is_set() {
    let st = FormState::from_pairs(vec![(
        "--bundle-json",
        FlagValue::Path("bundle.json".into()),
    )]);
    let mut st = with_intake(st, &[MK_A, MD]);
    let r = sort("verify-bundle", &mut st).unwrap_err();
    assert_eq!(r.row, 0);
    assert_eq!(r.reason, RefusalReason::TargetNotLive { flag: "--mk1" });
    assert!(r.to_string().contains("--bundle-json"), "{r}");
    assert!(text_rows(&st, "--mk1").is_empty());

    // Per-kind liveness: a dead ms1 target refuses only a batch holding an
    // ms1 (Disabled and Hidden both mean "not live").
    let t = targets_for("mnemonic", "verify-bundle").unwrap();
    let dead_ms1 = Live { ms1: false, ..ALL };
    let r = plan_sort(&[MK_A, MS_A], 0, dead_ms1, t).unwrap_err();
    assert_eq!(
        (r.row, r.reason),
        (1, RefusalReason::TargetNotLive { flag: "--ms1" })
    );
    assert!(plan_sort(&[MK_A, MD], 0, dead_ms1, t).is_ok());
    let dead_md1 = Live { md1: false, ..ALL };
    assert!(plan_sort(&[MK_A, MS_A], 0, dead_md1, t).is_ok());
    assert!(plan_sort(&[MD], 0, dead_md1, t).is_err());
}

#[test]
fn intake_never_emits_a_positional() {
    for name in ["inspect", "repair", "verify-bundle"] {
        let sub = sub(name);
        assert!(
            sub.positional_args.is_empty(),
            "{name} keeps NO_POSITIONALS"
        );
        let mut st = with_intake(FormState::default(), &[MS_A, MK_A, MD]);
        let before = assemble_argv(&schema::mnemonic::SCHEMA, sub, &st);
        assert!(!before.iter().any(|t| t == MS_A || t == MK_A || t == MD));
        sort(name, &mut st).unwrap();
        let argv = assemble_argv(&schema::mnemonic::SCHEMA, sub, &st);
        assert!(!argv.iter().any(|t| t == "--"), "{name}: {argv:?}");
        for (card, flag) in [(MS_A, "--ms1"), (MK_A, "--mk1"), (MD, "--md1")] {
            let at = argv.iter().position(|t| t == card).expect("card in argv");
            assert_eq!(argv[at - 1], flag, "{name}: every card follows its flag");
        }
    }
    assert!(targets_for("mnemonic", "bundle").is_none());
    assert!(targets_for("mnemonic", "xpub-search-path-of-xpub").is_none());
}

#[test]
fn run_is_disabled_while_the_intake_holds_rows() {
    use mnemonic_gui::form::conditional::run_blocker;
    let st = with_intake(FormState::default(), &["", ""]);
    assert!(
        run_blocker("mnemonic", "inspect", &st).is_none(),
        "a blank row does not block"
    );
    let st = with_intake(FormState::default(), &[MK_A]);
    let b = run_blocker("mnemonic", "inspect", &st).expect("blocked");
    assert!(b.contains("sort the cards"), "{b}");
    // Other forms ignore a stray intake key.
    let mut st = st;
    for (flag, v) in [("--network", "mainnet"), ("--scheme", "bip84")] {
        st.values.push((flag.into(), mnemonic_gui::schema::FlagValue::Dropdown(v.into())));
    }
    assert!(run_blocker("mnemonic", "bundle", &st).is_none());
}

#[test]
fn exit_sweep_zeroizes_intake_rows() {
    let mut st = with_intake(FormState::default(), &[MS_A, MK_A]);
    mnemonic_gui::secrets::zeroize_form_state(&mut st);
    let rows = st.secret_widgets.get(INTAKE_KEY).unwrap();
    assert!(
        rows.iter().all(|w| w.is_empty()),
        "every intake row is zeroed"
    );
}

/// The public-first rows of SPEC C1 (a public card first, then an ms1), plus
/// the corrupted-separator shapes of review I2. With an mk1 or md1 FIRST, a
/// rule miss would route the whole row to the PUBLIC `--mk1`/`--md1` value,
/// which persists; an ms1-first row would only reach the `serde(skip)`
/// `--ms1` and could not fail this test. These rows are refused by the
/// one-card rule (rules 1-3) AND by rule 5, so test 16 and the kittest paste
/// test fail only with both layers removed; rules 1-3 on their own are pinned
/// by `sort_refuses_multi_card_row_without_echo`.
fn public_first_rows() -> Vec<String> {
    let tail = &MS_A[4..]; // the ms1 data after `ms10`
    vec![
        format!("{MK_A}\n{MS_A}\n{MD}"),
        format!("{MK_A} {MS_A}"),
        format!("{MK_B}{MS_A}").to_uppercase(),
        format!("{MK_A} msl0{tail}"),
        format!("{MK_A} msl0{tail}")
            .to_uppercase()
            .replace("MSL0", "MSI0"),
        format!("{MK_B}ms\u{FF11}0{tail}"),
        format!("{MD}ms\u{B9}0{tail}"),
        format!("{MK_B}msl0{tail}"),
    ]
}

/// The persisted form state holds no ms1 content (case-insensitive: the
/// `ms1` HRP or the data part after it).
fn assert_persisted_clean(what: &str, st: &FormState) {
    let persisted = serde_json::to_string(&redact_for_persistence(st))
        .unwrap()
        .to_ascii_lowercase();
    assert!(
        !persisted.contains("ms1") && !persisted.contains(&MS_A[4..]),
        "{what}: persisted state holds ms1 content"
    );
}

#[test]
fn sorted_public_fields_never_hold_ms1_content() {
    let rows = public_first_rows();
    for (k, row) in rows.iter().enumerate() {
        for name in ["inspect", "repair", "verify-bundle"] {
            let mut st = with_intake(FormState::default(), &[row]);
            let r = sort(name, &mut st);
            assert!(r.is_err(), "{name}: public-first row {k} was sorted");
            assert_persisted_clean(&format!("{name} row {k}"), &st);
        }
    }
}
