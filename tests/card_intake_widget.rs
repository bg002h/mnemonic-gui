//! SPEC `design/SPEC_gui_positional_intake.md` §6 widget tests 9-13: the
//! "Cards (any kind)" rows driven through the production
//! `card_intake_widget::render` inside an `egui_kittest::Harness`.
//!
//! Public test vectors only (`ms vectors`, `mk vectors`); failure messages
//! carry no row text.

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

use mnemonic_gui::form::card_intake::INTAKE_KEY;
use mnemonic_gui::form::card_intake_widget::{render, row_id, shown_refusal, HEADER, SORT_LABEL};
use mnemonic_gui::form::channels::{self, copy::CopyState};
use mnemonic_gui::form::invocation::assemble_argv_with_secret_mask;
use mnemonic_gui::form::secret_widget::{SecretLineEdit, REVEAL_EYE_GLYPH};
use mnemonic_gui::persistence::redact_for_persistence;
use mnemonic_gui::schema::{self, FormState, SubcommandSchema};

const MS_A: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MK_B: &str =
    "mk1qpzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg837pmkf3dpug2mmjtfel6x";

fn sub(name: &str) -> &'static SubcommandSchema {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == name)
        .unwrap()
}

fn harness(name: &'static str, st: FormState) -> Harness<'static, FormState> {
    let s = sub(name);
    Harness::new_ui_state(
        move |ui, st: &mut FormState| render(ui, "mnemonic", s, st),
        st,
    )
}

fn with_intake(mut st: FormState, rows: &[&str]) -> FormState {
    st.secret_widgets.insert(
        INTAKE_KEY.into(),
        rows.iter().map(|r| SecretLineEdit::from_text(r)).collect(),
    );
    st
}

fn rows_of(st: &FormState, key: &str) -> Vec<String> {
    st.secret_widgets
        .get(key)
        .map(|r| r.iter().map(|w| w.as_string().to_string()).collect())
        .unwrap_or_default()
}

fn click_sort(h: &mut Harness<'static, FormState>) {
    h.get_by_label(SORT_LABEL).click();
    h.run();
}

#[test]
fn intake_rows_render_shown_with_no_eye() {
    let mut h = harness("inspect", with_intake(FormState::default(), &[MS_A, MK_B]));
    h.run();
    assert!(h.query_by_label(HEADER).is_some(), "the header renders");
    assert_eq!(
        h.query_all_by_role(Role::PasswordInput).count(),
        0,
        "no row is masked: a card is a seed field"
    );
    assert_eq!(h.query_all_by_role(Role::TextInput).count(), 2);
    assert_eq!(h.query_all_by_label(REVEAL_EYE_GLYPH).count(), 0, "no eye");
    // A form with no intake renders nothing.
    let mut h = harness("bundle", with_intake(FormState::default(), &[MK_B]));
    h.run();
    assert!(h.query_by_label(HEADER).is_none());
}

#[test]
fn sort_into_scalar_ms1_fills_row0_never_adds_a_row() {
    for name in ["inspect", "repair"] {
        let mut st = with_intake(FormState::default(), &[MS_A]);
        st.secret_widgets
            .insert("--ms1".into(), vec![SecretLineEdit::new()]);
        let mut h = harness(name, st);
        h.run();
        click_sort(&mut h);
        assert_eq!(
            h.state().secret_widgets["--ms1"].len(),
            1,
            "{name}: no row pushed"
        );
        assert_eq!(rows_of(h.state(), "--ms1"), [MS_A], "{name}");
        assert!(shown_refusal(&h.ctx, "mnemonic", name).is_none());

        // A whitespace-only rows[0] counts as filled: refused, nothing moves.
        let mut st = with_intake(FormState::default(), &[MS_A]);
        st.secret_widgets
            .insert("--ms1".into(), vec![SecretLineEdit::from_text(" ")]);
        let mut h = harness(name, st);
        h.run();
        click_sort(&mut h);
        assert_eq!(rows_of(h.state(), "--ms1"), [" "], "{name}");
        assert_eq!(
            rows_of(h.state(), INTAKE_KEY),
            [MS_A],
            "{name}: the intake keeps it"
        );
        let r = shown_refusal(&h.ctx, "mnemonic", name).expect("refusal shown");
        assert!(r.contains("row 1") && !r.contains(&MS_A[4..20]), "{name}");
        assert!(h.query_by_label(&format!("Sort refused — {r}")).is_some());
    }
}

#[test]
fn sort_moves_the_ms1_widget() {
    let mut st = FormState::default();
    st.secret_widgets
        .insert(INTAKE_KEY.into(), vec![SecretLineEdit::new()]);
    let mut h = harness("inspect", st);
    h.run();
    // Type the card into row 0.
    h.get_by_role(Role::TextInput).focus();
    h.run();
    h.input_mut().events.push(egui::Event::Paste(MS_A.into()));
    h.run();
    assert_eq!(rows_of(h.state(), INTAKE_KEY), [MS_A]);

    // Plant an undo point holding the card in row 0's egui state.
    {
        let id0 = row_id("mnemonic", "inspect", 0);
        let mut st = egui::text_edit::TextEditState::load(&h.ctx, id0).expect("row 0 state");
        let mut u = st.undoer();
        u.add_undo(&(egui::text::CCursorRange::default(), MS_A.to_string()));
        st.set_undoer(u);
        st.store(&h.ctx, id0);
    }
    click_sort(&mut h);
    assert_eq!(
        rows_of(h.state(), "--ms1"),
        [MS_A],
        "the widget moved into --ms1"
    );
    assert_eq!(
        rows_of(h.state(), INTAKE_KEY),
        [""],
        "the intake holds one fresh row"
    );

    // The new row 0 shares the old row's Id. Its egui undo ring (which held
    // the pasted text) was dropped at the sort, so nothing can Ctrl+Z the card
    // back. (egui's undoer records a point only after time passes, which a test
    // frame loop does not, so the point was planted before the sort.)
    let id0 = row_id("mnemonic", "inspect", 0);
    let empty = (egui::text::CCursorRange::default(), String::new());
    let has_card_undo = |ctx: &egui::Context| {
        egui::text_edit::TextEditState::load(ctx, id0).is_some_and(|s| s.undoer().has_undo(&empty))
    };
    assert!(
        !has_card_undo(&h.ctx),
        "row 0's undo ring was dropped at the sort"
    );
}

#[test]
fn removing_a_row_drops_the_moved_rows_undo_state() {
    let mut st = FormState::default();
    st.secret_widgets.insert(
        INTAKE_KEY.into(),
        vec![SecretLineEdit::new(), SecretLineEdit::new()],
    );
    let mut h = harness("inspect", st);
    h.run();
    h.query_all_by_role(Role::TextInput)
        .nth(1)
        .unwrap()
        .focus();
    h.run();
    h.input_mut().events.push(egui::Event::Paste(MS_A.into()));
    h.run();
    // ✕ on row 0: the card's row slides to index 0, with its text, but the
    // undo history recorded under the old Ids is gone.
    h.query_all_by_label("✕").next().unwrap().click();
    h.run();
    assert_eq!(rows_of(h.state(), INTAKE_KEY), [MS_A]);
    let gone = h.ctx.data_mut(|d| {
        d.get_persisted::<egui::text_edit::TextEditState>(row_id("mnemonic", "inspect", 1))
            .is_none()
    });
    assert!(gone, "row 1's edit state was dropped");
}

#[test]
fn preview_and_copy_never_read_the_intake() {
    let s = sub("inspect");
    let st = with_intake(FormState::default(), &[MS_A]);
    let (argv, _) = assemble_argv_with_secret_mask(&schema::mnemonic::SCHEMA, s, &st);
    assert!(
        !argv.iter().any(|t| t.contains(&MS_A[4..])),
        "argv / Preview"
    );
    let plan = channels::plan(&schema::mnemonic::SCHEMA, s, &st, &|_: &str| None, "linux");
    if let Ok(p) = &plan {
        assert!(
            !p.argv.iter().any(|t| t.contains(&MS_A[4..])),
            "planned argv"
        );
    }
    let (posix, windows) =
        channels::copy::copy_commands(&schema::mnemonic::SCHEMA, s, &st, &|_: &str| None);
    for c in [posix, windows] {
        match c {
            CopyState::Disabled(why) => {
                assert!(why.contains("sort the cards"), "{why}");
                assert!(!why.contains(&MS_A[4..]));
            }
            CopyState::Ready(_) => panic!("Copy must wait for the sort"),
        }
    }
}

/// SPEC §6 test 16 through the real widget: a public-first multi-card block
/// pasted (`Event::Paste`) into a singleline intake row, then Sort. Each line
/// is a row of its own (journey 2026-12-23 m9), so the seed card goes to its
/// secret field; a block held in ONE row is still refused and nothing moves.
/// Either way the persisted state holds no ms1 content.
#[test]
fn pasted_public_first_block_never_reaches_a_public_field() {
    for name in ["inspect", "repair", "verify-bundle"] {
        let mut st = FormState::default();
        st.secret_widgets
            .insert(INTAKE_KEY.into(), vec![SecretLineEdit::new()]);
        let mut h = harness(name, st);
        h.run();
        h.get_by_role(Role::TextInput).focus();
        h.run();
        h.input_mut()
            .events
            .push(egui::Event::Paste(format!("{MK_B}\n{MS_A}\n")));
        h.run();
        assert_eq!(rows_of(h.state(), INTAKE_KEY), [MK_B, MS_A], "{name}");
        click_sort(&mut h);
        assert_eq!(rows_of(h.state(), "--ms1"), [MS_A], "{name}");
        let persisted = serde_json::to_string(&redact_for_persistence(h.state()))
            .unwrap()
            .to_ascii_lowercase();
        assert!(
            !persisted.contains("ms1") && !persisted.contains(&MS_A[4..]),
            "{name}: persisted state holds ms1 content"
        );
    }
    for name in ["inspect", "repair", "verify-bundle"] {
        let block = format!("{MK_B}\n{MS_A}\n");
        let mut h = harness(name, with_intake(FormState::default(), &[&block]));
        h.run();
        click_sort(&mut h);
        let persisted = serde_json::to_string(&redact_for_persistence(h.state()))
            .unwrap()
            .to_ascii_lowercase();
        assert!(
            !persisted.contains("ms1") && !persisted.contains(&MS_A[4..]),
            "{name}: persisted state holds ms1 content"
        );
        assert!(
            shown_refusal(&h.ctx, "mnemonic", name).is_some(),
            "{name}: refused"
        );
    }
}

/// Review M3: a refusal names a row number, so it goes once the rows change
/// (an edit, ✕ or "+ add").
#[test]
fn a_stale_refusal_clears_when_the_rows_change() {
    let refused = |h: &mut Harness<'static, FormState>| {
        click_sort(h);
        assert!(
            shown_refusal(&h.ctx, "mnemonic", "inspect").is_some(),
            "refused"
        );
    };
    let bad = "xq1zebrafishdistinctive";
    // ✕
    let mut h = harness("inspect", with_intake(FormState::default(), &[MK_B, bad]));
    h.run();
    refused(&mut h);
    h.query_all_by_label("✕").nth(1).unwrap().click();
    h.run();
    assert!(
        shown_refusal(&h.ctx, "mnemonic", "inspect").is_none(),
        "cleared on ✕"
    );
    // "+ add"
    let mut h = harness("inspect", with_intake(FormState::default(), &[bad]));
    h.run();
    refused(&mut h);
    h.get_by_label("+ add").click();
    h.run();
    assert!(
        shown_refusal(&h.ctx, "mnemonic", "inspect").is_none(),
        "cleared on add"
    );
    // An edit.
    let mut h = harness("inspect", with_intake(FormState::default(), &[bad]));
    h.run();
    refused(&mut h);
    h.get_by_role(Role::TextInput).focus();
    h.run();
    h.input_mut().events.push(egui::Event::Text("x".into()));
    h.run();
    assert!(
        shown_refusal(&h.ctx, "mnemonic", "inspect").is_none(),
        "cleared on edit"
    );
}
