//! "Cards (any kind)" intake (`design/SPEC_gui_positional_intake.md`).
//!
//! The toolkit's `inspect` / `repair` / `verify-bundle` take a positional
//! `<STRING>...` that routes each card by its HRP into the same storage as
//! `--ms1` / `--mk1` / `--md1`. A positional has no private channel, so the
//! GUI never emits one. Instead the user pastes cards into masked intake rows
//! and presses "Sort into fields", which moves each card into the matching
//! flag field, after any cards already there (the toolkit's "flags first, then
//! positionals" order). From there the fields' own channels, masks and
//! conditionals apply.
//!
//! This module is egui-free: the table, the pure [`plan_sort`], and
//! [`sort_into_fields`], which applies a plan to a [`FormState`]. The egui
//! rows live in `card_intake_widget`.
//!
//! Security: a refusal carries a row number and a reason, never row text. An
//! ms1 card's [`SecretLineEdit`] is moved, never copied. A row holding more
//! than one card is refused, so an ms1 can never ride along into a public
//! `--mk1` / `--md1` value.

use std::fmt;
use std::ops::Range;

use zeroize::Zeroizing;

use crate::form::secret_model::SecretLineEdit;
use crate::schema::{FlagValue, FormState, SubcommandSchema, Visibility};

/// `secret_widgets` key holding the intake rows (never persisted: the map is
/// `serde(skip)`; swept by `secrets::zeroize_form_state` like every row).
pub const INTAKE_KEY: &str = "intake:cards";

/// What [`crate::form::conditional::run_blocker`] says while rows are unsorted.
pub const UNSORTED_BLOCK: &str =
    "sort the cards into their fields first (the Cards rows are not part of this command)";

/// The kind a card routes to, by the toolkit's `classify_hrp_prefix` rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Ms1,
    Mk1,
    Md1,
}

/// The fields one subcommand's intake fills.
#[derive(Debug)]
pub struct IntakeTargets {
    pub ms1: &'static str,
    pub mk1: &'static str,
    pub md1: &'static str,
    /// `--ms1` takes ONE card (inspect, repair): fill `rows[0]` only if empty.
    pub ms1_single: bool,
    /// Added to a "field is not available" refusal.
    pub dead_hint: Option<&'static str>,
}

impl IntakeTargets {
    pub fn flag(&self, kind: CardKind) -> &'static str {
        match kind {
            CardKind::Ms1 => self.ms1,
            CardKind::Mk1 => self.mk1,
            CardKind::Md1 => self.md1,
        }
    }
}

/// `(form key "<cli> <sub>", targets)` for every form with an intake.
pub const CARD_INTAKE: &[(&str, IntakeTargets)] = &[
    (
        "mnemonic inspect",
        IntakeTargets {
            ms1: "--ms1",
            mk1: "--mk1",
            md1: "--md1",
            ms1_single: true,
            dead_hint: None,
        },
    ),
    (
        "mnemonic repair",
        IntakeTargets {
            ms1: "--ms1",
            mk1: "--mk1",
            md1: "--md1",
            ms1_single: true,
            dead_hint: None,
        },
    ),
    (
        "mnemonic verify-bundle",
        IntakeTargets {
            ms1: "--ms1",
            mk1: "--mk1",
            md1: "--md1",
            ms1_single: false,
            dead_hint: Some("clear --bundle-json first; cards and a bundle file are exclusive"),
        },
    ),
];

/// The intake targets of `(cli, sub)`, or `None` when the form has no intake.
pub fn targets_for(cli: &str, sub: &str) -> Option<&'static IntakeTargets> {
    CARD_INTAKE
        .iter()
        .find(|(k, _)| k.split_once(' ') == Some((cli, sub)))
        .map(|(_, t)| t)
}

/// Whether each kind's target field is live (neither Disabled nor Hidden).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Live {
    pub ms1: bool,
    pub mk1: bool,
    pub md1: bool,
}

impl Live {
    pub fn of(&self, kind: CardKind) -> bool {
        match kind {
            CardKind::Ms1 => self.ms1,
            CardKind::Mk1 => self.mk1,
            CardKind::Md1 => self.md1,
        }
    }
}

/// One accepted row: where it goes, and the byte range of its trimmed text
/// inside the row (a range, not a copy, so planning copies no secret).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortMove {
    pub row: usize,
    pub kind: CardKind,
    pub trim: Range<usize>,
}

/// An accepted batch, in row order. Blank rows are not in it.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SortPlan {
    pub moves: Vec<SortMove>,
}

/// Why a batch was refused. Carries no row text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalReason {
    NotText,
    LineBreak,
    MoreThanOneCard,
    NoSeparator,
    Ms1NotAtStart,
    NotAscii,
    LaterGroupStartsMs,
    TooLong { max: usize },
    Changed,
    UnknownPrefix,
    SecondMs1,
    Ms1FieldFilled,
    TargetNotLive { flag: &'static str },
}

/// A refused batch: nothing moved. `row` is 0-based; `Display` shows it
/// 1-based, with the reason, and never the row's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntakeRefusal {
    pub row: usize,
    pub reason: RefusalReason,
    pub hint: Option<&'static str>,
}

impl fmt::Display for IntakeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "row {}: ", self.row + 1)?;
        match &self.reason {
            RefusalReason::NotText => write!(f, "not text"),
            RefusalReason::LineBreak => {
                write!(f, "holds a line break; put one card per row")
            }
            RefusalReason::MoreThanOneCard => {
                write!(f, "holds more than one card; put one card per row")
            }
            RefusalReason::NoSeparator => write!(
                f,
                "has no `1` separator: not a card, or a `1` mistyped (as `l` or `I`?)"
            ),
            RefusalReason::NotAscii => write!(
                f,
                "holds a character that is not plain ASCII; cards are ASCII \
                 (a non-breaking space? use plain spaces, or remove them; \
                 a fullwidth or superscript `1`?)"
            ),
            RefusalReason::LaterGroupStartsMs => write!(
                f,
                "a later group starts with `ms`, which may be a second (secret) \
                 card; put one card per row, and if this is one grouped card, \
                 remove the spaces"
            ),
            RefusalReason::TooLong { max } => write!(
                f,
                "is longer than any card of its kind ({max} characters); \
                 put one card per row (a damaged card with an inserted \
                 character, for repair: type it into its field directly)"
            ),
            RefusalReason::Changed => {
                write!(f, "changed while sorting; press Sort again")
            }
            RefusalReason::Ms1NotAtStart => {
                write!(f, "an ms1 card must start its row; put one card per row")
            }
            RefusalReason::UnknownPrefix => {
                write!(f, "does not begin with ms1, mk1 or md1")
            }
            RefusalReason::SecondMs1 => {
                write!(f, "a second ms1 card; this command takes one")
            }
            RefusalReason::Ms1FieldFilled => write!(
                f,
                "--ms1 already holds a card and this command takes one; clear it first"
            ),
            RefusalReason::TargetNotLive { flag } => {
                write!(f, "{flag} is not available on this form now")
            }
        }?;
        if let Some(h) = self.hint {
            write!(f, " ({h})")?;
        }
        Ok(())
    }
}

/// Check one non-empty row against the one-card rule and classify it.
fn classify_row(row: &str) -> Result<(CardKind, Range<usize>), RefusalReason> {
    let t = row.trim();
    let start = t.as_ptr() as usize - row.as_ptr() as usize;
    let trim = start..start + t.len();
    // 1. One line. A paste keeps its newlines in a singleline TextEdit.
    if t.contains(['\r', '\n']) {
        return Err(RefusalReason::LineBreak);
    }
    // 2. Exactly one separator: the bech32/codex32 data charset has no `1`.
    match t.matches('1').count() {
        0 => return Err(RefusalReason::NoSeparator),
        1 => {}
        _ => return Err(RefusalReason::MoreThanOneCard),
    }
    // The toolkit's probe: a lowercased COPY (zeroized on drop); the stored
    // text keeps its original case.
    let probe = Zeroizing::new(t.to_lowercase());
    // 3. No ms1 anywhere but the start.
    if probe.match_indices("ms1").any(|(i, _)| i != 0) {
        return Err(RefusalReason::Ms1NotAtStart);
    }
    // 4. `classify_hrp_prefix`.
    let kind = if probe.starts_with("ms1") {
        CardKind::Ms1
    } else if probe.starts_with("mk1") {
        CardKind::Mk1
    } else if probe.starts_with("md1") {
        CardKind::Md1
    } else {
        return Err(RefusalReason::UnknownPrefix);
    };
    // 5. A PUBLIC row (it lands in a cleartext, persisted field) must not
    // carry a second card whose `1` was damaged (`msl…`, `MSI…`, `ms１…`,
    // `ms¹…`): rules 2-3 see only an ASCII `1`. Fail closed.
    if kind != CardKind::Ms1 {
        public_row_checks(kind, &probe)?;
    }
    Ok((kind, trim))
}

/// Longest string of each public kind, HRP and separator included: mk1's
/// long code `BCH(108,93,8)` caps the data part at 108 symbols (mk-codec
/// `bch_code_for_length`), md1's regular code `BCH(93,80,8)` at 93 (md-codec
/// `REGULAR_CODE_SYMBOLS_MAX`; md1 has no long code). Chunks are strings of
/// the same code, so the cap holds for each chunk.
pub const MK1_MAX_CHARS: usize = 3 + 108;
pub const MD1_MAX_CHARS: usize = 3 + 93;

/// Valid card groups are pure ASCII alphanumeric, so anything else (space,
/// comma, hyphen, `;`, `(`, a quote) separates groups for rule 5 (b).
fn is_group_separator(c: char) -> bool {
    !c.is_ascii_alphanumeric()
}

/// Rule 5 on a lowercased mk1/md1 row (see [`classify_row`]).
fn public_row_checks(kind: CardKind, probe: &str) -> Result<(), RefusalReason> {
    // (a) Cards are ASCII. Any other character (a fullwidth or superscript
    // `1`, a lookalike letter) is refused, whitespace included.
    if !probe.is_ascii() {
        return Err(RefusalReason::NotAscii);
    }
    // (b) No display group after the first starts with `ms` (a second card,
    // possibly an ms1 with a mistyped `1`). Each later group of a grouped
    // valid card starts `ms` with chance 1/1024, so a max-length card in
    // groups of 4 is refused about 2-3% of the time; the refusal says to
    // remove the spaces. An ungrouped valid card is never refused here.
    if probe
        .split(is_group_separator)
        .filter(|g| !g.is_empty())
        .skip(1)
        .any(|g| g.starts_with("ms"))
    {
        return Err(RefusalReason::LaterGroupStartsMs);
    }
    // (c) No longer than the longest card of its kind, separators not
    // counted (catches a glued `mk1…msl0…` with no space between). A
    // max-length chunk with one inserted character (a `repair --max-indel`
    // input) is refused too; the message says to type it into the field.
    let max = match kind {
        CardKind::Mk1 => MK1_MAX_CHARS,
        _ => MD1_MAX_CHARS,
    };
    if probe.chars().filter(|c| !is_group_separator(*c)).count() > max {
        return Err(RefusalReason::TooLong { max });
    }
    Ok(())
}

/// Plan a sort of `rows` (the intake, in order). `ms1_filled` is the number of
/// non-empty rows the `--ms1` field already holds. All or nothing: the first
/// failing row refuses the whole batch.
pub fn plan_sort(
    rows: &[&str],
    ms1_filled: usize,
    live: Live,
    t: &IntakeTargets,
) -> Result<SortPlan, IntakeRefusal> {
    let refuse = |row, reason| IntakeRefusal {
        row,
        reason,
        hint: None,
    };
    let mut plan = SortPlan::default();
    for (i, row) in rows.iter().enumerate() {
        // A blank or whitespace-only row is no card (and holds no secret).
        if row.trim().is_empty() {
            continue;
        }
        let (kind, trim) = classify_row(row).map_err(|r| refuse(i, r))?;
        plan.moves.push(SortMove { row: i, kind, trim });
    }
    for m in &plan.moves {
        if !live.of(m.kind) {
            return Err(IntakeRefusal {
                row: m.row,
                reason: RefusalReason::TargetNotLive {
                    flag: t.flag(m.kind),
                },
                hint: t.dead_hint,
            });
        }
    }
    if t.ms1_single {
        let mut ms1 = plan.moves.iter().filter(|m| m.kind == CardKind::Ms1);
        if let Some(first) = ms1.next() {
            if ms1_filled > 0 {
                return Err(refuse(first.row, RefusalReason::Ms1FieldFilled));
            }
            if let Some(second) = ms1.next() {
                return Err(refuse(second.row, RefusalReason::SecondMs1));
            }
        }
    }
    Ok(plan)
}

/// Per-kind liveness of `t`'s fields under `sub`'s conditional for `state`.
pub fn live_targets(sub: &SubcommandSchema, state: &FormState, t: &IntakeTargets) -> Live {
    let vis = sub.conditional.map(|f| f(state)).unwrap_or_default();
    // First rule wins, as in the form's own `visibility_of`.
    let live = |flag: &str| {
        !matches!(
            vis.iter().find(|(k, _)| *k == flag).map(|(_, v)| v),
            Some(Visibility::Disabled | Visibility::Hidden)
        )
    };
    Live {
        ms1: live(t.ms1),
        mk1: live(t.mk1),
        md1: live(t.md1),
    }
}

/// The intake rows holding anything (blank rows do not count).
pub fn unsorted_count(cli: &str, sub: &str, state: &FormState) -> usize {
    if targets_for(cli, sub).is_none() {
        return 0;
    }
    state
        .secret_widgets
        .get(INTAKE_KEY)
        .map_or(0, |rows| rows.iter().filter(|w| !is_blank(w)).count())
}

/// Empty or whitespace-only (a row that is not UTF-8 is not blank).
fn is_blank(w: &SecretLineEdit) -> bool {
    std::str::from_utf8(&w.buf).is_ok_and(|s| s.trim().is_empty())
}

/// Sort the intake into its fields. On success returns the number of cards
/// moved; the intake key is removed (blank rows zeroized and dropped). On a
/// refusal nothing changes.
pub fn sort_into_fields(
    cli: &str,
    sub: &SubcommandSchema,
    state: &mut FormState,
) -> Result<usize, IntakeRefusal> {
    let Some(t) = targets_for(cli, sub.name) else {
        return Ok(0);
    };
    let live = live_targets(sub, state, t);
    let ms1_filled = state
        .secret_widgets
        .get(t.ms1)
        .map_or(0, |rows| rows.iter().filter(|w| !w.is_empty()).count());
    let plan = {
        let Some(rows) = state.secret_widgets.get(INTAKE_KEY) else {
            return Ok(0);
        };
        let mut texts: Vec<&str> = Vec::with_capacity(rows.len());
        for (i, w) in rows.iter().enumerate() {
            match std::str::from_utf8(&w.buf) {
                Ok(s) => texts.push(s),
                Err(_) => {
                    return Err(IntakeRefusal {
                        row: i,
                        reason: RefusalReason::NotText,
                        hint: None,
                    })
                }
            }
        }
        plan_sort(&texts, ms1_filled, live, t)?
    };
    // Every planned range must still lie inside its row before anything
    // moves (all or nothing; never store an untrimmed row).
    if let Some(rows) = state.secret_widgets.get(INTAKE_KEY) {
        for m in &plan.moves {
            let ok = rows.get(m.row).is_some_and(|w| {
                m.trim.start <= m.trim.end
                    && m.trim.end <= w.buf.len()
                    && std::str::from_utf8(&w.buf[m.trim.clone()]).is_ok()
            });
            if !ok {
                return Err(IntakeRefusal {
                    row: m.row,
                    reason: RefusalReason::Changed,
                    hint: None,
                });
            }
        }
    }
    // An empty row beside a filled one is a place the holder chose.
    let ms1_placed = state.secret_widgets.get(t.ms1).is_some_and(|rows| {
        rows.iter().any(|w| w.is_empty()) && rows.iter().any(|w| !w.is_empty())
    });
    let ms1_sorted = plan.moves.iter().any(|m| m.kind == CardKind::Ms1);
    let rows = state.secret_widgets.remove(INTAKE_KEY).unwrap_or_default();
    let mut moves = plan.moves.into_iter().peekable();
    let mut moved = 0;
    for (i, mut w) in rows.into_iter().enumerate() {
        let Some(m) = moves.next_if(|m| m.row == i) else {
            w.zeroize(); // a blank row left behind
            continue;
        };
        let trimmed = w.trim_in_place(m.trim.clone());
        debug_assert!(trimmed, "a range checked above");
        moved += 1;
        match m.kind {
            CardKind::Ms1 => {
                let target = state.secret_widgets.entry(t.ms1.to_string()).or_default();
                if t.ms1_single {
                    // `plan_sort` checked every row is empty; the scalar
                    // render shows only rows[0], so never push behind it.
                    match target.first_mut() {
                        Some(slot) => *slot = w,
                        None => target.push(w),
                    }
                } else {
                    target.push(w);
                }
            }
            CardKind::Mk1 | CardKind::Md1 => {
                let text = w.as_string();
                state.values.push((
                    t.flag(m.kind).to_string(),
                    FlagValue::Text(text.to_string()),
                ));
                w.zeroize();
            }
        }
    }
    if ms1_sorted
        && !ms1_placed
        && crate::form::invocation::empty_row_is_a_value(cli, sub.name, t.ms1)
    {
        put_ms1_at_their_keys(state, t.ms1);
    }
    Ok(moved)
}

/// Review of #111: the tool counts these cards by their place, so the one seed
/// card of a wallet whose first key is watch-only belongs in the second row.
/// With one card for each seed slot of the form, in the order of the keys,
/// the rows of the other keys stay empty. Otherwise nothing moves. The cards
/// may come in several sorts, so rows that are still empty do not count.
fn put_ms1_at_their_keys(state: &mut FormState, ms1: &str) {
    let seeds: std::collections::BTreeSet<u8> = state
        .slots
        .rows
        .iter()
        .filter(|r| r.subkey.is_secret_bearing())
        .map(|r| r.index)
        .collect();
    let Some(cards) = state.secret_widgets.get_mut(ms1) else {
        return;
    };
    if cards.iter().filter(|w| !w.is_empty()).count() != seeds.len() {
        return;
    }
    let mut left = std::mem::take(cards).into_iter().filter(|w| !w.is_empty());
    for at in 0..=seeds.last().copied().unwrap_or(0) {
        let card = if seeds.contains(&at) { left.next() } else { None };
        cards.push(card.unwrap_or_default());
    }
}

impl SecretLineEdit {
    /// Keep only `range` of the buffer, in place: the kept bytes move to the
    /// front of the same allocation and the vacated tail is zeroized before
    /// the length shrinks. No second buffer holds the text. Returns `false`,
    /// leaving the buffer unchanged, for a range that is not inside it.
    #[must_use]
    pub fn trim_in_place(&mut self, range: Range<usize>) -> bool {
        if range.start > range.end || range.end > self.buf.len() {
            return false;
        }
        if range.start == 0 && range.end == self.buf.len() {
            return true;
        }
        let len = range.end - range.start;
        self.buf.copy_within(range, 0);
        zeroize::Zeroize::zeroize(&mut self.buf[len..]);
        self.buf.truncate(len);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bytes a trim vacates are zero in the same allocation.
    #[test]
    fn trim_in_place_zeroizes_the_vacated_tail() {
        let mut w = SecretLineEdit::from_text("  abcd  ");
        let old_len = w.buf.len();
        let ptr = w.buf.as_ptr();
        assert!(w.trim_in_place(2..6));
        assert_eq!(w.buf.as_slice(), b"abcd");
        assert_eq!(w.buf.as_ptr(), ptr, "no reallocation");
        // SAFETY: bytes `len..old_len` were initialised before the truncate,
        // which neither frees nor rewrites them.
        let tail = unsafe { std::slice::from_raw_parts(ptr.add(4), old_len - 4) };
        assert!(tail.iter().all(|b| *b == 0), "vacated tail not zeroed");
    }

    #[test]
    fn trim_in_place_refuses_a_range_outside_the_buffer() {
        let mut w = SecretLineEdit::from_text("abcd");
        assert!(!w.trim_in_place(2..9));
        #[allow(clippy::reversed_empty_ranges)]
        let backwards = 3..1;
        assert!(!w.trim_in_place(backwards));
        assert_eq!(w.buf.as_slice(), b"abcd", "unchanged on refusal");
    }
}
