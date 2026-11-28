//! SPEC `design/SPEC_gui_positional_intake.md` §6 test 18: a sorted intake
//! gives what the toolkit's own positional gives, against the PINNED
//! `mnemonic` binary.
//!
//! Env-gated like `ui_harness_i4_realcli.rs`: when `MNEMONIC_BIN` is unset the
//! test prints a skip note and returns (CI's schema-mirror job sets it).
//!
//! Every card is a PUBLIC test vector: `ms vectors`' first two all-zero
//! entries, the `mk vectors` V1 card, the `md decode --help` example, and a
//! 2-of-2 `wsh-multi` bundle the pinned `mnemonic bundle` emitted from those
//! two ms1s (`fixtures/card_intake/bundle-2of2.txt`). Fixture cards are
//! UNBROKEN (grouped cards differ on verify-bundle by design, SPEC §2.2).
//! Failure messages carry exit codes, never stdout of an ms1 run.

use std::process::Command;

use mnemonic_gui::form::card_intake::{sort_into_fields, INTAKE_KEY};
use mnemonic_gui::form::channels;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::form::slot_model::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::schema::{self, FlagValue, FormState, SubcommandSchema};

const MS_A: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MS_C: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqke34pjrgn5p6k";
const MK_A: &str = "mk1qpzg69pqqsq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kx98j76m4mjlwphf";
const MK_B: &str =
    "mk1qpzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg837pmkf3dpug2mmjtfel6x";
const MD: &str = "md1yqpqqxqq8xtwhw4xwn4qh";

/// The 2-of-2 bundle's public cards, in emission order (mk1 cosigner 0's two
/// chunks, cosigner 1's two, then the md1's four chunks).
fn bundle_cards() -> (Vec<&'static str>, Vec<&'static str>) {
    let text = include_str!("fixtures/card_intake/bundle-2of2.txt");
    let mk = text.lines().filter(|l| l.starts_with("mk1")).collect();
    let md = text.lines().filter(|l| l.starts_with("md1")).collect();
    (mk, md)
}

fn bin() -> Option<String> {
    match std::env::var("MNEMONIC_BIN") {
        Ok(p) if !p.trim().is_empty() => Some(p),
        _ => None,
    }
}

fn sub(name: &str) -> &'static SubcommandSchema {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap()
}

fn sorted(name: &str, mut st: FormState, rows: &[&str]) -> FormState {
    st.secret_widgets.insert(
        INTAKE_KEY.into(),
        rows.iter().map(|r| SecretLineEdit::from_text(r)).collect(),
    );
    sort_into_fields("mnemonic", sub(name), &mut st).expect("the batch sorts");
    st
}

/// The GUI's Run: the Linux plan (private channels for every secret),
/// spawned through the GUI's own runner.
fn gui_run(bin: &str, name: &str, st: &FormState) -> (Option<i32>, Vec<u8>) {
    let mut plan = channels::plan(
        &schema::mnemonic::SCHEMA,
        sub(name),
        st,
        &|_: &str| None,
        "linux",
    )
    .unwrap_or_else(|r| panic!("{name}: plan refused: {}", r.code));
    for card in [MS_A, MS_C] {
        assert!(
            !plan.argv.iter().any(|t| t.contains(card)),
            "{name}: an ms1 is on the planned argv"
        );
    }
    plan.argv[0] = bin.to_string();
    let r = mnemonic_gui::runner::run_plan(&plan).expect("runner");
    (r.exit_code, r.stdout.clone())
}

/// The toolkit's own invocation, with the same forced-TTY env the runner sets.
fn oracle(bin: &str, args: &[&str]) -> (Option<i32>, Vec<u8>) {
    let o = Command::new(bin)
        .env("MNEMONIC_FORCE_TTY", "1")
        .args(args)
        .output()
        .expect("spawn the pinned mnemonic");
    (o.status.code(), o.stdout)
}

fn same(what: &str, gui: (Option<i32>, Vec<u8>), want: (Option<i32>, Vec<u8>)) {
    assert_eq!(gui.0, want.0, "{what}: exit differs");
    assert!(gui.1 == want.1, "{what}: stdout differs (exit {:?})", gui.0);
}

#[test]
fn sorted_intake_equals_toolkit_positional_output() {
    let Some(bin) = bin() else {
        eprintln!("SKIP card_intake_realcli: MNEMONIC_BIN is unset");
        return;
    };
    let bin = bin.as_str();

    for name in ["inspect", "repair"] {
        // Public cards only.
        let st = sorted(name, FormState::default(), &[MK_A, MK_B, MD]);
        let argv = assemble_argv(&schema::mnemonic::SCHEMA, sub(name), &st);
        assert_eq!(argv[1..], [name, "--mk1", MK_A, "--mk1", MK_B, "--md1", MD]);
        let want = oracle(bin, &[name, "--", MK_A, MK_B, MD]);
        assert_eq!(want.0, Some(0), "{name}: the fixture is valid");
        same(name, gui_run(bin, name, &st), want);

        // A pre-filled --mk1 plus a sorted one: the merge order. On `inspect`
        // this is an equality check only (measured: `inspect` gives the same
        // stdout for either mk1 order); `repair`'s output depends on the
        // order, and the verify-bundle legs below pin it where it matters.
        let pre = FormState::from_pairs(vec![("--mk1", FlagValue::Text(MK_A.into()))]);
        let st = sorted(name, pre, &[MK_B, MD]);
        same(
            &format!("{name} merge order"),
            gui_run(bin, name, &st),
            oracle(bin, &[name, "--mk1", MK_A, "--", MK_B, MD]),
        );

        // An uppercase card reaches the codec in its own case.
        let up = MD.to_uppercase();
        let st = sorted(name, FormState::default(), &[MK_A, MK_B, &up]);
        same(
            &format!("{name} uppercase"),
            gui_run(bin, name, &st),
            oracle(bin, &[name, "--", MK_A, MK_B, &up]),
        );

        // The ms1 leg: the planned channel against the positional (which the
        // toolkit admits on argv, F-352; this fixture is public).
        let st = sorted(name, FormState::default(), &[MS_A, MK_A, MK_B]);
        same(
            &format!("{name} ms1"),
            gui_run(bin, name, &st),
            oracle(bin, &[name, "--", MS_A, MK_A, MK_B]),
        );
    }

    // verify-bundle, 2-of-2: the order of the two ms1s matters (ms1[i] is
    // cosigner @i), so a correct order verifies and a swapped one does not.
    let (mk, md) = bundle_cards();
    assert_eq!((mk.len(), md.len()), (4, 4), "fixture shape");
    let base = || {
        FormState::from_pairs(vec![
            ("--network", FlagValue::Dropdown("mainnet".into())),
            ("--template", FlagValue::Dropdown("wsh-multi".into())),
            ("--threshold", FlagValue::Number(2)),
        ])
        .with_slots(SlotState {
            rows: vec![
                SlotRow {
                    index: 0,
                    subkey: SlotSubkey::Ms1,
                    value: MS_A.into(),
                },
                SlotRow {
                    index: 1,
                    subkey: SlotSubkey::Ms1,
                    value: MS_C.into(),
                },
            ],
        })
    };
    let slot_a = format!("@0.ms1={MS_A}");
    let slot_c = format!("@1.ms1={MS_C}");
    for (order, want_exit) in [([MS_A, MS_C], Some(0)), ([MS_C, MS_A], Some(4))] {
        let mut rows: Vec<&str> = order.to_vec();
        rows.extend(&mk);
        rows.extend(&md);
        let st = sorted("verify-bundle", base(), &rows);
        let mut args = vec![
            "verify-bundle",
            "--allow-argv-secret",
            "--network",
            "mainnet",
            "--template",
            "wsh-multi",
            "--threshold",
            "2",
            "--slot",
            &slot_a,
            "--slot",
            &slot_c,
            "--",
        ];
        args.extend(&rows);
        let want = oracle(bin, &args);
        assert_eq!(
            want.0,
            want_exit,
            "verify-bundle oracle, order {:?}",
            order == [MS_A, MS_C]
        );
        same(
            "verify-bundle ms1 order",
            gui_run(bin, "verify-bundle", &st),
            want,
        );
    }
    // A pre-filled --ms1 (verify-bundle's is repeating) keeps its place in
    // front of the sorted cards: the toolkit's "flags first, then
    // positionals". The first card is cosigner @0, so the right pre-fill
    // verifies and the swapped one does not (review M4).
    for (pre, rest, want_exit) in [(MS_A, MS_C, Some(0)), (MS_C, MS_A, Some(4))] {
        let mut st = base();
        st.secret_widgets
            .insert("--ms1".into(), vec![SecretLineEdit::from_text(pre)]);
        let mut rows: Vec<&str> = vec![rest];
        rows.extend(&mk);
        rows.extend(&md);
        let st = sorted("verify-bundle", st, &rows);
        let mut args = vec![
            "verify-bundle",
            "--allow-argv-secret",
            "--network",
            "mainnet",
            "--template",
            "wsh-multi",
            "--threshold",
            "2",
            "--slot",
            &slot_a,
            "--slot",
            &slot_c,
            "--ms1",
            pre,
            "--",
        ];
        args.extend(&rows);
        let want = oracle(bin, &args);
        assert_eq!(want.0, want_exit, "verify-bundle pre-filled oracle");
        same(
            "verify-bundle pre-filled --ms1",
            gui_run(bin, "verify-bundle", &st),
            want,
        );
    }
}
