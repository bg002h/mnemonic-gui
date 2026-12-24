//! Several card lines pasted into one box (journey 2026-12-23 i4, i7, m9).
//!
//! egui turns the line breaks of a paste into spaces, so a copied result came
//! back as one long value. In a field that takes several cards each line is a
//! value of its own: the first goes into the box, the others into new rows
//! after it. Empty lines are dropped, and nothing is split at a space (cards
//! are printed in groups). A comment or label line that a tool prints between
//! cards (`# ms1 …`, `chunk-set-id: …`) is dropped only where a field takes
//! cards and nothing else, and [`note`] tells the holder which rows came out.

use eframe::egui;
use zeroize::Zeroizing;

use crate::value_forms::{value_form, ValueForm};

/// What a field does with a paste of several lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardRows {
    /// One value for each line; else the lines are the strings of one card
    /// (`mr --card`) and stay one value with spaces between them.
    pub split: bool,
    /// Comment and label lines are dropped.
    pub cards_only: bool,
    /// The field takes secret cards. A public one does not take a secret apart.
    pub secret: bool,
}

/// The "Cards (any kind)" box.
pub const INTAKE: CardRows = CardRows { split: true, cards_only: true, secret: true };

/// How the repeating `field` (a flag, or `<name>`) of `"<cli> <sub>"` takes
/// pasted lines; `None` for a field that takes no cards.
pub fn card_rows(form: &str, field: &str) -> Option<CardRows> {
    let rows = |cards_only| Some(CardRows { split: true, cards_only, secret: false });
    match (form, field) {
        // One card, whatever the number of its lines.
        (_, "--card" | "--sibling" | "<ms1>") => {
            Some(CardRows { split: false, cards_only: true, secret: field == "<ms1>" })
        }
        // Secret cards: an ms1 seed card or a codex32 share of one.
        (_, "--ms1" | "<shares>") | ("mnemonic ms-shares-combine", "--share") => {
            Some(CardRows { split: true, cards_only: true, secret: true })
        }
        // Cards, or keys and items in words.
        (_, "--keys" | "--cosigner" | "<mr1 strings and ITEMs>" | "<template|mr1>") => rows(false),
        _ => match value_form(form, field)? {
            ValueForm::Cards(_) => rows(true),
            _ => None,
        },
    }
}

/// A paste taken apart.
#[derive(Default)]
pub struct Lines {
    pub kept: Vec<Zeroizing<String>>,
    pub dropped: Vec<Zeroizing<String>>,
}

/// The values in `text`, line by line.
pub fn lines(text: &str, rule: CardRows) -> Lines {
    let mut out = Lines::default();
    for l in text.split(['\n', '\r']).map(str::trim).filter(|l| !l.is_empty()) {
        let l = Zeroizing::new(l.to_string());
        if rule.cards_only && is_label(&l) {
            out.dropped.push(l);
        } else {
            out.kept.push(l);
        }
    }
    if !rule.split && out.kept.len() > 1 {
        let one = Zeroizing::new(out.kept.iter().map(|l| l.as_str()).collect::<Vec<_>>().join(" "));
        out.kept = vec![one];
    }
    out
}

/// `# …`, or `label: …` with no card in it.
fn is_label(line: &str) -> bool {
    let card = |w: &str| {
        w.get(..3).is_some_and(|p| ["ms1", "mk1", "md1", "mr1", "mt1"].iter().any(|c| p.eq_ignore_ascii_case(c)))
    };
    line.starts_with('#') || (line.contains(':') && !line.split_whitespace().any(card))
}

/// Call before drawing the box `id`, which holds `text`: takes a paste of
/// several lines out of the input. The box itself gets the first value (when
/// it is empty or its text is selected); the caller puts the returned ones
/// into new rows after it.
pub fn take(ui: &egui::Ui, id: egui::Id, empty: bool, rule: CardRows) -> Vec<Zeroizing<String>> {
    if !ui.memory(|m| m.has_focus(id)) {
        return Vec::new();
    }
    let typed = |e: &egui::Event| matches!(e, egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Cut);
    if ui.input(|i| i.events.iter().any(typed)) {
        forget(ui.ctx(), id);
    }
    let selected = egui::TextEdit::load_state(ui.ctx(), id)
        .and_then(|s| s.cursor.char_range())
        .is_some_and(|r| r.primary.index != r.secondary.index);
    let taken = ui.input_mut(|i| {
        let at = i
            .events
            .iter()
            .position(|e| matches!(e, egui::Event::Paste(t) if t.contains(['\n', '\r'])))?;
        // A secret pasted into a public field stays whole: taken apart, no row
        // would show what it is.
        if !rule.secret
            && matches!(&i.events[at], egui::Event::Paste(t) if crate::secrets::text_has_secret_shape(t))
        {
            return None;
        }
        let egui::Event::Paste(text) = i.events.remove(at) else {
            return None;
        };
        let mut l = lines(&Zeroizing::new(text), rule);
        let note = note_text(l.kept.len(), &l.dropped);
        if !l.kept.is_empty() && (empty || selected) {
            i.events.insert(at, egui::Event::Paste(l.kept.remove(0).to_string()));
        }
        Some((l.kept, note))
    });
    // Outside the closure: it holds the context's lock.
    let Some((rest, note)) = taken else {
        return Vec::new();
    };
    ui.ctx().data_mut(|d| d.insert_temp(note_id(id), note));
    rest
}

/// Raise the notice after a pasted secret for rows that [`take`] returned: they
/// never pass through a text box, which raises it for its own text.
pub fn raise_paste_notice(ctx: &egui::Context, rows: &[Zeroizing<String>]) {
    if rows.iter().map(|r| r.chars().count()).sum::<usize>() >= crate::secrets::PASTE_WARN_THRESHOLD {
        ctx.data_mut(|d| d.insert_temp(crate::form::secret_widget::paste_warn_id(), true));
    }
}

fn note_id(id: egui::Id) -> egui::Id {
    id.with("card_paste_note")
}

/// "Pasted 3 lines into rows." and the lines that were left out. A line with
/// the shape of a secret is counted, not repeated.
fn note_text(kept: usize, dropped: &[Zeroizing<String>]) -> String {
    let mut s = match kept {
        0 => "No card in the pasted text.".to_string(),
        1 => "Pasted 1 row.".to_string(),
        n => format!("Pasted {n} rows, one for each line."),
    };
    let together = Zeroizing::new(dropped.iter().map(|l| l.as_str()).collect::<Vec<_>>().join(" "));
    // What follows a label, for a key cut into labelled lines.
    let values = dropped.iter().map(|l| l.rsplit([':', '#']).next().unwrap_or("").trim());
    if crate::secrets::text_has_secret_shape(&together) || crate::secrets::pieces_hold_private_key(values) {
        s.push_str(" Left out: lines that may hold a secret.");
    } else if !dropped.is_empty() {
        let names: Vec<String> = dropped
            .iter()
            .map(|l| {
                if crate::secrets::text_has_secret_shape(l) {
                    "a line that may hold a secret".to_string()
                } else {
                    format!("\"{}\"", l.as_str())
                }
            })
            .collect();
        s.push_str(&format!(" Left out, not a card: {}.", names.join(", ")));
    }
    s
}

/// Draw the note of the last paste into the box `id`; an edit ends it.
pub fn note(ui: &mut egui::Ui, id: egui::Id) {
    if let Some(t) = ui.data(|d| d.get_temp::<String>(note_id(id))) {
        ui.weak(t);
    }
}

/// Forget the note of the box `id` (its row went away or moved).
pub fn forget(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.remove::<String>(note_id(id)));
}
