//! Opt-in, memory-only task navigation. The original form state is never a
//! source for a task. Only closing the job can return to those forms.
mod catalog;
mod compare;
mod files;
mod keys;
mod papers;
mod policy;
mod program;
mod public;
mod reading;
mod transaction;

use crate::{
    app::{AppState, CliTab},
    path_detect::Detected,
};
use catalog::{entries, screens, Entry, Screen, TOOLS};
use egui::{Button, CentralPanel, Context, RichText, ScrollArea, Ui};
use program::{required, Program, COMPILER_NOTICE};
use std::collections::BTreeMap;

const PUBLIC: &str = "Public records";
const PRIVATE: &str = "Private work on an offline computer";
const WARNING: &str = "Public keys and addresses can reveal wallet activity. Keep words, shares, passwords and private keys out of this desk.";
const CLOSE: &str = "End this job? Unsaved results will be lost. Files already kept will remain.";
const OFFLINE: &str = "Use the offline computer. No records will follow you.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Page {
    #[default]
    Tasks,
    Index,
    Manual(CliTab, Option<&'static str>),
    Job,
    Close,
    Leave,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Next {
    #[default]
    Home,
    Forms,
    Desk(bool),
}

#[derive(Default)]
pub(crate) struct Desk {
    private: bool,
    page: Page,
    job: Option<Screen>,
    pending: Next,
    query: String,
    reader: reading::Reader,
    checks: reading::checks::Checks,
    pub(crate) keys: keys::Keys,
    policy: policy::Policy,
    compare: compare::Compare,
    papers: papers::Papers,
    tx: transaction::Transfer,
    #[cfg(feature = "test-hooks")]
    pub(crate) node_stub: Option<std::path::PathBuf>,
    transfer: Option<bool>,
    programs: BTreeMap<CliTab, Program>,
}

impl Desk {
    pub fn new(state: &AppState) -> Self {
        Self {
            programs: TOOLS
                .into_iter()
                .map(|tool| (tool, Program::check(tool, state.detect_for(tool))))
                .collect(),
            ..Self::default()
        }
    }

    fn begin(&mut self, screen: Screen) {
        self.reader = reading::Reader::default();
        self.checks = Default::default();
        self.keys = Default::default();
        self.policy = Default::default();
        self.compare = Default::default();
        self.papers = Default::default();
        self.tx = Default::default();
        self.transfer = None;
        #[cfg(feature = "test-hooks")]
        {
            self.tx.test_node = self.node_stub.clone();
        }
        self.job = Some(screen);
        self.page = Page::Job;
        self.query.clear();
    }

    fn request(&mut self, next: Next) {
        self.pending = next;
        self.page = Page::Close;
    }

    /// Drop everything associated with this job, even when the next one
    /// happens to have the same title. Nothing is copied into the old forms.
    fn end(&mut self) -> bool {
        self.reader = reading::Reader::default();
        self.checks = Default::default();
        self.keys = Default::default();
        self.policy = Default::default();
        self.compare = Default::default();
        self.papers = Default::default();
        self.tx = Default::default();
        self.transfer = None;
        self.job = None;
        self.page = Page::Tasks;
        self.query.clear();
        match std::mem::take(&mut self.pending) {
            Next::Forms => return true,
            Next::Desk(private) => self.private = private,
            Next::Home => self.private = false,
        }
        false
    }

    pub fn in_job(&self) -> bool {
        self.job.is_some()
    }

    pub fn show(&mut self, ctx: &Context, experts: &str) -> bool {
        if self.policy.run.busy() {
            CentralPanel::default().show(ctx, |ui| {
                self.policy.show(ui, &self.programs, self.job.unwrap().id);
            });
            return false;
        }
        if self.tx.run.busy() {
            CentralPanel::default().show(ctx, |ui| {
                self.tx.show(ui, &self.programs, self.job.unwrap().id);
            });
            return false;
        }
        if self.papers.run.busy() {
            CentralPanel::default().show(ctx, |ui| {
                self.papers.show(ui, &self.programs, self.job.unwrap().id);
            });
            return false;
        }
        if self.compare.run.busy() {
            CentralPanel::default().show(ctx, |ui| {
                self.compare.show(ui, &self.programs);
            });
            return false;
        }
        if self.keys.busy() {
            CentralPanel::default().show(ctx, |ui| {
                self.keys.show(ui, &self.programs);
            });
            return false;
        }
        if self.checks.run.busy() {
            CentralPanel::default().show(ctx, |ui| {
                self.checks.show(
                    ui,
                    &self.programs,
                    self.job.is_some_and(|s| s.id == "read/4"),
                );
            });
            return false;
        }
        let old = self.page;
        let mut forms = false;
        egui::TopBottomPanel::top("task-header").show(ctx, |ui| {
            ui.label(experts);
            ui.horizontal_wrapped(|ui| {
                ui.strong("mnemonic-gui");
                ui.separator();
                ui.strong(if self.private {
                    "Offline private work"
                } else {
                    PUBLIC
                });
                if !matches!(self.page, Page::Close | Page::Leave) {
                    if self.page != Page::Index && ui.button("Seven tools").clicked() {
                        self.query.clear();
                        self.page = Page::Index;
                    }
                    if self.job.is_some() {
                        if ui.button("End job").clicked() {
                            self.request(Next::Home)
                        }
                    } else if ui.button("Current forms").clicked() {
                        forms = true
                    }
                }
            });
            ui.add_space(5.);
        });
        CentralPanel::default().show(ctx, |ui| {
            ScrollArea::vertical()
                .id_salt(("tasks", self.page, self.job.map(|s| s.id)))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 7.;
                    match self.page {
                        Page::Tasks => self.home(ui),
                        Page::Job => self.question(ui),
                        Page::Manual(tool, at) => self.manual(ui, tool, at),
                        Page::Index => self.index(ui),
                        Page::Close => {
                            ui.heading(CLOSE);
                            ui.horizontal(|ui| {
                                if ui.button("End job").clicked() {
                                    forms = self.end()
                                }
                                if ui.button("Return").clicked() {
                                    self.pending = Next::Home;
                                    self.page = Page::Job;
                                }
                            });
                        }
                        Page::Leave => {
                            ui.heading(OFFLINE);
                            if ui.button("Leave this job").clicked() {
                                self.request(Next::Desk(true))
                            }
                            if ui.button("Stay").clicked() {
                                self.page = Page::Job
                            }
                        }
                    }
                });
        });
        if self.page != old {
            ctx.request_repaint();
        }
        forms
    }

    fn home(&mut self, ui: &mut Ui) {
        ui.heading("What do you want to do?");
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(!self.private, PUBLIC).clicked() {
                self.private = false
            }
            if ui.selectable_label(self.private, PRIVATE).clicked() {
                self.private = true
            }
        });
        if self.private {
            ui.label("Offline private work");
            ui.label("Do not enter private information. The offline desk is not ready.");
        } else {
            ui.label(WARNING);
        }
        ui.add_space(4.);
        let all: Vec<_> = screens().collect();
        let columns = if ui.available_width() >= 620. { 2 } else { 1 };
        for pair in all.chunks(4 * columns) {
            ui.columns(columns, |cols| {
                for (col, group) in cols.iter_mut().zip(pair.as_chunks::<4>().0) {
                    let first = group[0];
                    col.push_id(first.id, |ui| {
                        if ui
                            .add_sized(
                                [ui.available_width(), 34.],
                                Button::new(RichText::new(first.title).strong()).wrap(),
                            )
                            .clicked()
                        {
                            self.begin(first)
                        }
                        ui.menu_button("I’m starting with…", |ui| {
                            for &screen in group {
                                if ui.button(screen.shortcut).clicked() {
                                    self.begin(screen);
                                    ui.close_menu();
                                }
                            }
                        });
                    });
                }
            });
        }
    }

    fn question(&mut self, ui: &mut Ui) {
        let start = self.job.expect("job on question page");
        let reader = !self.private && start.id == "read/1";
        // Without the required mt the page is a guide and accepts no transaction.
        let tx = !self.private
            && start.id.starts_with("transaction/")
            && self.programs[&CliTab::Mt].executable.is_some();
        let papers = !self.private
            && matches!(
                start.id,
                "inherit/1"
                    | "inherit/2"
                    | "issue/1"
                    | "issue/2"
                    | "inherit/3"
                    | "inherit/4"
                    | "issue/4"
            );
        let compare = !self.private && matches!(start.id, "compare/1" | "compare/2" | "compare/3");
        let screen = if compare {
            screens().find(|s| s.id == self.compare.screen()).unwrap()
        } else if reader && self.reader.comparing() {
            screens().find(|s| s.id == "read/2").unwrap()
        } else {
            start
        };
        let step = screen.id.split_once('/').unwrap().1;
        ui.label(format!("{}   ·   Step {step} of 4", screen.title));
        ui.heading(screen.question);
        ui.label(screen.inputs);
        if self.private {
            ui.label("Do not enter private information. The offline desk is not ready.");
        } else if ui.button(PRIVATE).clicked() {
            self.page = Page::Leave;
        }
        let checks = !self.private && matches!(screen.id, "read/3" | "read/4");
        let keys = !self.private && screen.id == "policy/1";
        let policy = !self.private && matches!(screen.id, "policy/2" | "policy/3" | "policy/4");
        if papers {
            if screen.id == "inherit/3"
                && self.papers.run.error.as_deref() == Some(papers::DEADLINE)
            {
                self.begin(screens().find(|s| s.id == "inherit/2").unwrap());
                self.papers.run.error = Some(papers::DEADLINE.into());
                ui.ctx().request_repaint();
                return;
            }
            if self.papers.show(ui, &self.programs, screen.id) {
                self.request(Next::Home)
            }
            if self.papers.run.reviewing() {
                return;
            }
        } else if tx {
            if self.tx.show(ui, &self.programs, screen.id) {
                self.request(Next::Home)
            }
            if self.tx.run.reviewing() {
                return;
            }
        } else if compare {
            if self.compare.show(ui, &self.programs) {
                self.request(Next::Home)
            }
            if self.compare.run.reviewing() {
                return;
            }
        } else if policy {
            if self.policy.show(ui, &self.programs, screen.id) {
                self.request(Next::Home)
            }
            if self.policy.run.reviewing() {
                return;
            }
        } else if keys {
            if self.keys.show(ui, &self.programs) {
                self.request(Next::Home)
            }
            if self.keys.run.reviewing() {
                return;
            }
        } else if checks {
            if self.checks.show(ui, &self.programs, screen.id == "read/4") {
                self.request(Next::Home)
            }
            if self.checks.run.reviewing() {
                return;
            }
        } else if reader {
            if let Some(take) = &mut self.transfer {
                ui.label("Choose what goes to Does the reading belong here?");
                ui.checkbox(take, "Confirmed record");
                ui.label("Public record · Original order · Network and ownership unchecked");
                ui.label("Everything else stays behind.");
                if ui
                    .add_enabled(*take, Button::new("Take these items"))
                    .clicked()
                {
                    let mut next = reading::checks::Checks::default();
                    next.take(&self.reader);
                    self.begin(screens().find(|s| s.id == "read/3").unwrap());
                    self.checks = next;
                } else if ui.button("Back").clicked() {
                    self.transfer = None;
                }
                return;
            }
            self.reader.show(ui, &self.programs);
        } else if step != "1" {
            ui.label("Start with the required records. No earlier check has been completed.");
            let first = screens().find(|s| s.title == screen.title).unwrap();
            if ui.button(first.question).clicked() {
                self.begin(first)
            }
        }
        if keys || policy || tx || papers {
            for target in screens().filter(|s| s.title == screen.title && s.id != screen.id) {
                if ui.button(target.question).clicked() {
                    self.begin(target);
                    return;
                }
            }
        }
        if reader || checks {
            for target in
                screens().filter(|s| matches!(s.id, "read/3" | "read/4") && s.id != screen.id)
            {
                if ui.button(target.question).clicked() {
                    if reader && self.reader.confirmed && target.id == "read/3" {
                        self.transfer = Some(false)
                    } else {
                        self.begin(target)
                    }
                    return;
                }
            }
        }
        ui.separator();
        let mut listed = Vec::new();
        for e in entries().filter(|e| e.has(screen)) {
            let program = &self.programs[&e.tool];
            if !listed.contains(&e.tool) {
                listed.push(e.tool);
                if program.executable.is_none() {
                    ui.colored_label(ui.visuals().warn_fg_color, program.notice(e.tool));
                }
                if program.minimal
                    && entries().any(|v| {
                        v.tool == e.tool
                            && v.has(screen)
                            && matches!(v.command, "compile" | "encode")
                    })
                {
                    ui.label(COMPILER_NOTICE);
                }
            }
            ui.push_id((e.tool, e.command), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("{} {}", e.tool.bin_name(), e.command)).monospace(),
                    );
                    if !program.available(e.command) {
                        ui.weak("Unavailable");
                    }
                    if ui.button("Help").clicked() {
                        self.page = Page::Manual(e.tool, Some(e.command))
                    }
                });
            });
        }
        if !reader && !checks && !keys && !policy && !compare && !tx && !papers {
            ui.label("This step is a guide. End the job to use the current forms.");
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Back to tasks").clicked() {
                if reader
                    || checks
                    || keys
                    || policy
                    || compare
                    || papers
                    || tx
                    || entries()
                        .any(|e| e.has(screen) && self.programs[&e.tool].available(e.command))
                {
                    self.request(Next::Home)
                } else {
                    // An unavailable task has no input, results or pending action.
                    self.end();
                }
            }
            if ui.button("Current forms").clicked() {
                self.request(Next::Forms)
            }
        });
    }

    fn index(&mut self, ui: &mut Ui) {
        ui.heading("Seven tools");
        if ui.button("Back to tasks").clicked() {
            self.page = if self.job.is_some() {
                Page::Job
            } else {
                Page::Tasks
            };
            self.query.clear();
        }
        ui.label("Search by task or command name. Do not enter a record.");
        self.search(ui);
        for tool in TOOLS {
            let hits: Vec<_> = entries()
                .filter(|e| e.tool == tool && e.matches(&self.query.to_lowercase()))
                .collect();
            if hits.is_empty() {
                continue;
            }
            ui.push_id(tool, |ui| {
                let active = &self.programs[&tool];
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.strong(tool.bin_name());
                    ui.label(format!(
                        "Installed {}   ·   Required {}",
                        active.found(),
                        required(tool)
                    ));
                    if ui.button("Manual").clicked() {
                        self.page = Page::Manual(tool, None)
                    }
                });
                if active.executable.is_none() {
                    ui.label(active.notice(tool));
                }
                if active.minimal {
                    ui.label(COMPILER_NOTICE);
                }
                if self.job.is_none()
                    && active.executable.is_none()
                    && ui.button("Choose installation").clicked()
                {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        let hit = AppState::probe_found(tool.bin_name(), Detected::Found(path));
                        self.programs.insert(tool, Program::check(tool, &hit));
                    }
                }
                if self.query.is_empty() {
                    ui.collapsing("Tasks", |ui| self.links(ui, &hits));
                } else {
                    self.links(ui, &hits);
                }
            });
        }
    }

    fn links(&mut self, ui: &mut Ui, hits: &[Entry]) {
        if self.job.is_none()
            && hits
                .iter()
                .any(|e| e.tool == CliTab::Mk && e.command == "encode")
        {
            for flag in ["--in", "--keys"] {
                if ui.button(format!("Public keys file {flag}")).clicked() {
                    self.begin(screens().find(|s| s.id == "policy/1").unwrap());
                    self.keys.file(flag);
                }
            }
        }
        for e in hits {
            ui.horizontal_wrapped(|ui| {
                if ui.link(e.command).clicked() {
                    self.page = Page::Manual(e.tool, Some(e.command))
                }
                if self.job.is_none() {
                    for s in screens().filter(|s| e.has(*s)) {
                        if ui
                            .add_enabled(
                                self.programs[&e.tool].available(e.command),
                                Button::new(s.title),
                            )
                            .clicked()
                        {
                            self.begin(s);
                        }
                    }
                }
            });
        }
    }

    fn search(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let response = egui::TextEdit::singleline(&mut NameFilter(&mut self.query))
                .hint_text("Search")
                .id_salt("command-name")
                .show(ui);
            let mut state = response.state;
            state.clear_undoer();
            state.store(ui.ctx(), response.response.id);
            if ui.button("Clear").clicked() {
                self.query.clear();
            }
        });
    }

    fn manual(&mut self, ui: &mut Ui, tool: CliTab, at: Option<&str>) {
        if ui
            .button(if self.job.is_some() {
                "Back to job"
            } else {
                "Back to index"
            })
            .clicked()
        {
            self.page = if self.job.is_some() {
                Page::Job
            } else {
                Page::Index
            };
        }
        ui.heading(format!("{}   ·   Manual", tool.bin_name()));
        let pin = required(tool);
        ui.label(format!("Version {pin}"));
        let mut found = false;
        for e in entries()
            .filter(|e| e.tool == tool && e.version == pin && at.is_none_or(|c| c == e.command))
        {
            found = true;
            ui.separator();
            ui.strong(format!("{} {}", tool.bin_name(), e.command));
            ui.label(e.summary);
            ui.monospace(e.usage);
            if e.old_names != "-" {
                ui.label(e.old_names);
            }
            if tool == CliTab::Md
                && self.programs[&tool].minimal
                && matches!(e.command, "compile" | "encode")
            {
                ui.label(COMPILER_NOTICE);
            }
        }
        if !found {
            ui.label(format!("Manual unavailable. Required version {pin}."));
        }
    }
}

/// Restrict the editor itself, including pasted text and the undo buffer.
/// Only public fragments of known names can enter the field.
struct NameFilter<'a>(&'a mut String);
impl egui::TextBuffer for NameFilter<'_> {
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.0
    }
    fn insert_text(&mut self, value: &str, index: usize) -> usize {
        if value.len() + self.0.len() > 80 || value.chars().any(char::is_control) {
            return 0;
        }
        let mut proposed = self.0.clone();
        let count = egui::TextBuffer::insert_text(&mut proposed, value, index);
        let key = proposed.to_lowercase();
        if entries().any(|entry| entry.matches(&key)) {
            *self.0 = proposed;
            count
        } else {
            0
        }
    }
    fn delete_char_range(&mut self, range: std::ops::Range<usize>) {
        egui::TextBuffer::delete_char_range(self.0, range)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn search_accepts_names_and_rejects_unrelated_text_before_storage() {
        use egui::TextBuffer;
        let mut text = String::new();
        let mut filter = NameFilter(&mut text);
        assert_eq!(filter.insert_text("not-a-command-or-task", 0), 0);
        assert!(filter.as_str().is_empty());
        assert_eq!(filter.insert_text("verify-message", 0), 14);
        assert_eq!(filter.insert_text("\nmore", 4), 0);
        assert_eq!(filter.as_str(), "verify-message");
        filter.clear();
        assert_eq!(filter.insert_text("--archetype", 0), 11);
    }

    #[test]
    fn a_job_can_only_leave_after_confirmation() {
        let mut desk = Desk::new(&AppState::default());
        desk.begin(screens().next().unwrap());
        desk.query = "inspect".into();
        desk.private = true;
        desk.request(Next::Home);
        assert!(desk.job.is_some());
        assert!(!desk.end());
        assert_eq!(desk.page, Page::Tasks);
        assert!(!desk.private && desk.query.is_empty() && desk.job.is_none());
        desk.begin(screens().nth(4).unwrap());
        desk.request(Next::Forms);
        assert!(desk.end() && desk.job.is_none());
    }

    #[test]
    fn a_tool_index_over_a_job_returns_to_that_question() {
        let desk = Desk::new(&AppState::default());
        let mut h = Harness::builder()
            .with_size(egui::vec2(920., 720.))
            .with_max_steps(50)
            .build_state(
                |ctx, desk: &mut Desk| {
                    desk.show(ctx, "Public fixture");
                },
                desk,
            );
        for label in ["Read a damaged backup", "Seven tools", "Back to tasks"] {
            h.get_by_label(label).click();
            h.run();
        }
        assert!(h.query_by_label("Which card is this?").is_some());
        assert!(h.query_by_label("Choose installation").is_none());
        h.get_by_label("End job").click();
        h.run();
        assert!(h.query_by_label(CLOSE).is_some());
        h.get_by_label("Return").click();
        h.run();
        assert!(h.query_by_label("Which card is this?").is_some());
    }
}
