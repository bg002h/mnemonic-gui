use super::super::program::Program;
use super::*;
use crate::form::secret_file_read::open_regular_nofollow;
use egui::{Button, TextEdit, Ui};
use std::{collections::BTreeMap, io::Read, path::Path};

const FILE_ERROR: &str =
    "Choose a regular UTF-8 text file of at most 256 KiB, with one part per line.";

fn load(path: &Path, kind: Kind) -> Result<Vec<String>, &'static str> {
    let file = open_regular_nofollow(path).map_err(|_| FILE_ERROR)?;
    let mut buf = Zeroizing::new(Vec::new());
    file.take((MAX_FILE + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|_| FILE_ERROR)?;
    if buf.len() > MAX_FILE {
        return Err(FILE_ERROR);
    }
    let text = std::str::from_utf8(&buf).map_err(|_| FILE_ERROR)?;
    if text.contains('\0') || text.trim().is_empty() {
        return Err(FILE_ERROR);
    }
    if private(kind, text) || text.lines().any(|s| private(kind, s)) {
        return Err(WRONG_DESK);
    }
    let rows: Vec<_> = text.lines().collect();
    if rows.len() > MAX_ROWS
        || rows
            .iter()
            .any(|s| s.len() > MAX_ROW || s.trim().is_empty())
    {
        return Err(FILE_ERROR);
    }
    Ok(rows.into_iter().map(str::to_owned).collect())
}

pub(super) const KINDS: [(Kind, &str); 6] = [
    (Kind::Key, "Key card"),
    (Kind::Policy, "Policy card"),
    (Kind::Refugium, "Refugium card"),
    (Kind::Transaction, "Transaction parts"),
    (Kind::KeyWords, "Word Card · key"),
    (Kind::PolicyWords, "Word Card · policy"),
];

impl Reader {
    pub(in crate::tasks) fn comparing(&self) -> bool {
        self.comparing
    }
    pub(in crate::tasks) fn show(&mut self, ui: &mut Ui, programs: &BTreeMap<CliTab, Program>) {
        if self.closed {
            ui.colored_label(ui.visuals().warn_fg_color, WRONG_DESK);
            return;
        }
        ui.label("Only enter public records here. Keep seed cards, seed words and shares off this computer.");
        ui.label("Transaction parts can reveal a signed payment. Keep them offline.");
        let Some(kind) = self.kind else {
            ui.horizontal_wrapped(|ui| {
                for (k, label) in KINDS {
                    let program = &programs[&k.tool()];
                    if ui
                        .add_enabled(program.executable.is_some(), Button::new(label))
                        .clicked()
                    {
                        self.kind = Some(k);
                        self.first.push(String::new());
                        self.second.push(String::new());
                    }
                }
            });
            return;
        };
        let name = KINDS.iter().find(|(k, _)| *k == kind).unwrap().1;
        ui.strong(name);
        if programs[&kind.tool()].executable.is_none() {
            ui.label(programs[&kind.tool()].notice(kind.tool()));
            return;
        }
        if kind.words() {
            ui.label("Only use a Word Card marked key or policy. Enter a whole plate on each row. The words stay hidden until the plate can be read.");
        } else {
            ui.label(
                "Enter one complete part per row, with its prefix. Keep different sets separate.",
            );
        }
        let second = self.comparing;
        ui.strong(if second {
            "Expected record"
        } else {
            "Original"
        });
        if second {
            ui.label(
                "Read the original plate again independently. Do not copy your first reading.",
            );
        }
        self.rows(ui, kind, second);
        if self.closed {
            ui.colored_label(ui.visuals().warn_fg_color, WRONG_DESK);
            return;
        }
        if let Some(e) = &self.error {
            ui.colored_label(ui.visuals().warn_fg_color, e);
        }
        if !second {
            if ui.button("Read parts").clicked() {
                self.check(kind, false)
            }
            if let Some(first) = &self.original {
                ui.label(format!(
                    "{} parts read. Wallet identity and network remain unchecked.",
                    first.parts.len()
                ));
                if first.corrected {
                    ui.label(UNRESOLVED);
                }
                if ui.button("Independent reading").clicked() {
                    self.comparing = true;
                    self.undo = None;
                    self.error = None;
                }
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Back").clicked() {
                    self.comparing = false;
                    self.undo = None;
                    self.error = None;
                }
                if ui.button("Compare with the plate").clicked() {
                    self.check(kind, true)
                }
            });
            if let (Some(a), Some(b)) = (&self.original, &self.reading) {
                for (name, r) in [("Original", a), ("Expected record", b)] {
                    ui.strong(name);
                    for (i, p) in r.parts.iter().enumerate() {
                        ui.label(format!("Part {}", i + 1));
                        ui.add(egui::Label::new(egui::RichText::new(p).monospace()).wrap());
                    }
                }
                match compare(a, b) {
                    Verdict::Different(i) => {
                        ui.label(format!("Part {i} differs."));
                    }
                    Verdict::Unresolved => {
                        ui.label(UNRESOLVED);
                    }
                    Verdict::Same => {
                        ui.label("Both readings match. Wallet identity, ownership and network remain unchecked.");
                        if self.confirmed {
                            ui.strong("Reading confirmed");
                        } else if ui.button("Confirm reading").clicked() {
                            self.confirmed = true;
                        }
                    }
                }
            }
        }
    }

    pub(super) fn check(&mut self, kind: Kind, second: bool) {
        self.invalidate(second);
        let rows = if second { &self.second } else { &self.first };
        match read(kind, rows) {
            Ok(value) if second => self.reading = Some(value),
            Ok(value) => self.original = Some(value),
            Err(e) if e == WRONG_DESK => self.close_private(),
            Err(e) => self.error = Some(e),
        }
    }

    fn rows(&mut self, ui: &mut Ui, kind: Kind, second: bool) {
        let mut changed = false;
        let mut stop = None;
        let mut edit = None;
        let rows = if second {
            &mut self.second
        } else {
            &mut self.first
        };
        let n = rows.len();
        for (i, dst) in rows.iter_mut().enumerate() {
            ui.push_id(("read-part", second, i), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Row {}", i + 1));
                    if ui.add_enabled(i > 0, Button::new("Move up")).clicked() {
                        edit = Some(Edit::Swap(i, i - 1))
                    }
                    if ui
                        .add_enabled(i + 1 < n, Button::new("Move down"))
                        .clicked()
                    {
                        edit = Some(Edit::Swap(i, i + 1))
                    }
                    if ui.add_enabled(n > 1, Button::new("Remove")).clicked() {
                        edit = Some(Edit::Remove(i))
                    }
                });
                let mut input = Checked {
                    kind,
                    dst,
                    stop: &mut stop,
                };
                let response = TextEdit::singleline(&mut input)
                    .password(kind.words())
                    .desired_width(f32::INFINITY)
                    .hint_text("Enter")
                    .show(ui);
                let mut state = response.state;
                state.clear_undoer();
                state.store(ui.ctx(), response.response.id);
                changed |= response.response.changed();
            });
            if let Some(reason) = stop {
                if reason == WRONG_DESK {
                    self.close_private();
                } else {
                    self.changed(second);
                    self.error = Some(reason.into());
                }
                return;
            }
        }
        if changed {
            self.changed(second);
            if self.closed {
                return;
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(n < MAX_ROWS, Button::new("Add part"))
                .clicked()
            {
                edit = Some(Edit::Add)
            }
            if ui
                .add_enabled(
                    self.undo.is_some_and(|(side, _, _)| side == second),
                    Button::new("Undo order"),
                )
                .clicked()
            {
                edit = Some(Edit::Undo)
            }
            if ui.button("Choose file").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    self.append_file(kind, second, &path);
                }
            }
        });
        if let Some(edit) = edit {
            self.edit(second, edit)
        }
    }

    pub(super) fn append_file(&mut self, kind: Kind, second: bool, path: &Path) {
        self.invalidate(second);
        self.undo = None;
        let rows = if second {
            &mut self.second
        } else {
            &mut self.first
        };
        match load(path, kind) {
            Ok(parts) => {
                let empty = rows.len() == 1 && rows[0].is_empty();
                if parts.len() + if empty { 0 } else { rows.len() } > MAX_ROWS {
                    self.error = Some("Too many parts. Keep different sets separate.".into());
                    return;
                }
                if empty {
                    rows.clear()
                }
                rows.extend(parts);
                self.changed(second);
            }
            Err(WRONG_DESK) => self.close_private(),
            Err(e) => self.error = Some(e.into()),
        }
    }
}
