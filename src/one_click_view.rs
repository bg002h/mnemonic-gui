//! The one-click wallet in the window: the button, the lines beside it, the
//! help window and the result (design/SPEC_gui_one_click_wallet.md §8).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use zeroize::Zeroizing;

use crate::form::path_picker::{picker_for, PickPurpose, PickRequest};
use crate::form::secret_file::secrets_enabled;
use crate::help::seed_in_ram::{Part, PARTS};
use crate::one_click::{default_folder, Job, Outcome, SEED_FILE};
use crate::schema::PathDialog;
use crate::seed_place::{look, SeedStatus};

const TITLE: &str = "One-click wallet";
const MAKE: &str = "Make the wallet";
const HELP_NAME: &str = "How to keep the seed file in RAM";
const CHANGE_FOLDER: &str = "Change folder…";
const HELP_TITLE: &str = "Keep the seed file in RAM";
const PASSPHRASE: &str =
    "If your seed has a passphrase, don't use this button: it would make a different wallet.";
const NO_FOLDER: &str = "Choose a folder for the two wallet files first.";
const LINUX_ONLY: &str = "This button works on Linux only for now.";
const NO_SEED: &str = "There is no seed file yet. The ? button says how to make one.";
const SEED_IN_RAM: &str = "The seed file is there, in RAM only.";
const SWAP_NOTICE: &str = "This program could not switch swap off for itself. When memory runs short, the seed could reach the disk from its memory. To prevent that, run: sudo swapoff -a";
const DONE: &str = "Done. The cards are made and checked, and the wallet files are written.";
const COPY_CORE: &str = "Copy the command for Bitcoin Core's console";
const USE_SPARROW: &str = "To use it, choose File > Import Wallet in Sparrow. Scroll down to \"Sparrow\" and press its \"Import File...\" button.";
const EARLIER_BELOW: &str = "The result of the earlier run is still below.";
const WATCH_ONLY: &str = "Neither file holds the seed. Whoever has one can see all your addresses and amounts, but cannot spend.";
const SEED_CARD: &str = "Seed card (ms1): whoever has it can spend everything";

const AMBER: egui::Color32 = egui::Color32::from_rgb(220, 165, 0);
const RED: egui::Color32 = egui::Color32::from_rgb(220, 60, 60);
const GREEN: egui::Color32 = egui::Color32::from_rgb(60, 180, 75);

/// The status and the swap notice are looked at again after this.
const LOOK_AGAIN: Duration = Duration::from_secs(1);
/// The button takes no click this long after a run: the second click of a
/// double-click must not wipe the result.
const DEAF: Duration = Duration::from_secs(1);

/// The button's state. None of it is saved.
pub struct OneClick {
    /// [`SEED_FILE`]; tests set another.
    pub seed_file: PathBuf,
    pub folder: Option<PathBuf>,
    /// Whether to say that swap stayed on: the real program only.
    pub check_swap: bool,
    /// What `check_swap` asks; tests set another.
    pub notice: fn() -> bool,
    pub outcome: Option<Outcome>,
    /// The newest press, when it made no cards and `outcome` is of an earlier one.
    pub refused: Option<Outcome>,
    pub help_open: bool,
    status: SeedStatus,
    swap_notice: bool,
    looked: Option<Instant>,
    /// When the last run ended.
    ended: Option<Instant>,
    /// The folder dialog's answer, not yet taken.
    answer: Arc<Mutex<Option<Option<PathBuf>>>>,
    folder_waiting: bool,
}

pub enum Asked {
    Run(Job),
}

impl OneClick {
    pub fn new() -> Self {
        OneClick {
            seed_file: PathBuf::from(SEED_FILE),
            folder: default_folder(),
            check_swap: false,
            notice: crate::no_swap::needs_notice,
            outcome: None,
            refused: None,
            help_open: false,
            status: SeedStatus::Missing,
            swap_notice: false,
            looked: None,
            ended: None,
            answer: Arc::default(),
            folder_waiting: false,
        }
    }

    /// Call after each run of the button.
    pub fn run_ended(&mut self) {
        self.ended = Some(Instant::now());
    }

    /// Take a press's result. `earlier` is the result with cards that was on
    /// the screen at the press: it stays when the new one has no cards.
    pub fn take_result(&mut self, earlier: Option<Outcome>, new: Outcome) {
        match earlier {
            Some(earlier) if new.cards.is_none() => {
                self.refused = Some(new);
                self.outcome = Some(earlier);
            }
            _ => self.outcome = Some(new),
        }
    }
}

impl Default for OneClick {
    fn default() -> Self {
        Self::new()
    }
}

fn what_it_makes(seed_file: &Path) -> String {
    format!(
        "Mainnet, native segwit, one signature, account 0, no passphrase. Seed from {}.",
        seed_file.display()
    )
}

/// The line under the wallet file for Bitcoin Core. The terminal command is
/// for bash, zsh and fish; the button runs on Linux only.
fn use_core(file: &Path) -> String {
    format!(
        "To use it, make a new wallet in Bitcoin Core with private keys disabled. Then paste the copied command in Window > Console, with that wallet chosen. In a terminal it is: bitcoin-cli -rpcwallet=NAME importdescriptors \"$(cat {})\"",
        shell_word(file)
    )
}

/// `path` as one word in bash, zsh and fish. A `'` and a `\` stand outside the
/// quotes, since fish reads a `\` inside them as an escape.
fn shell_word(path: &Path) -> String {
    let mut word = String::from("'");
    for c in path.display().to_string().chars() {
        if c == '\'' || c == '\\' {
            word.extend(['\'', '\\', c, '\'']);
        } else {
            word.push(c);
        }
    }
    word.push('\'');
    word
}

/// The group above the `bundle` form.
pub fn show(ui: &mut egui::Ui, one: &mut OneClick) -> Option<Asked> {
    let answer = one.answer.lock().ok().and_then(|mut a| a.take());
    if let Some(answer) = answer {
        one.folder_waiting = false;
        if let Some(folder) = answer {
            one.folder = Some(folder);
        }
    }
    let linux = secrets_enabled(ui.ctx());
    if linux && one.looked.is_none_or(|t| t.elapsed() > LOOK_AGAIN) {
        one.status = look(&one.seed_file);
        one.swap_notice = one.check_swap && (one.notice)();
        one.looked = Some(Instant::now());
    }
    let mut asked = None;
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.strong(TITLE);
            let make = ui
                .add_enabled(linux && one.folder.is_some(), egui::Button::new(MAKE));
            let make = if linux { make } else { make.on_disabled_hover_text(LINUX_ONLY) };
            let deaf = one.ended.is_some_and(|t| t.elapsed() <= DEAF);
            if make.clicked() && !deaf {
                if let Some(folder) = one.folder.clone() {
                    asked = Some(Asked::Run(Job {
                        seed_file: one.seed_file.clone(),
                        folder,
                        shown: one.status.clone(),
                    }));
                }
            }
            let help = ui.add(egui::Button::new("?").small());
            help.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, HELP_NAME)
            });
            if help.on_hover_text(HELP_NAME).clicked() {
                one.help_open = true;
            }
            let may_ask = linux && !one.folder_waiting;
            if ui.add_enabled(may_ask, egui::Button::new(CHANGE_FOLDER)).clicked() {
                ask_folder(ui.ctx(), one);
            }
        });
        ui.label(what_it_makes(&one.seed_file));
        ui.label(PASSPHRASE);
        match &one.folder {
            Some(folder) => ui.label(format!(
                "The two wallet files go to {}. They hold no seed. An existing file is never replaced. The form below is not used.",
                folder.display()
            )),
            None => ui.label(NO_FOLDER),
        };
        if !linux {
            ui.weak(LINUX_ONLY);
            return;
        }
        match &one.status {
            SeedStatus::Missing => {
                ui.weak(NO_SEED);
            }
            SeedStatus::Refused(why) => {
                ui.colored_label(AMBER, why);
            }
            SeedStatus::Ready(place) => match place.warning() {
                Some(warning) => {
                    ui.colored_label(AMBER, warning);
                }
                None => {
                    ui.weak(SEED_IN_RAM);
                }
            },
        }
        if one.swap_notice {
            ui.colored_label(AMBER, SWAP_NOTICE);
        }
    });
    asked
}

fn ask_folder(ctx: &egui::Context, one: &mut OneClick) {
    one.folder_waiting = true;
    let request = PickRequest {
        dialog: PathDialog::Directory,
        flag: "wallet files",
        start_dir: one.folder.clone(),
        file_name: None,
        purpose: PickPurpose::Browse,
    };
    let (answer, ctx_later) = (one.answer.clone(), ctx.clone());
    picker_for(ctx).pick(
        request,
        Box::new(move |folder| {
            if let Ok(mut slot) = answer.lock() {
                *slot = Some(folder);
            }
            ctx_later.request_repaint();
        }),
    );
}

/// The help window, while it is open.
pub fn show_help(ctx: &egui::Context, one: &mut OneClick) {
    if !one.help_open {
        return;
    }
    let screen = ctx.screen_rect();
    egui::Window::new(HELP_TITLE)
        .open(&mut one.help_open)
        .collapsible(false)
        .default_width(620.0)
        .max_width((screen.width() - 48.0).max(0.0))
        .max_height((screen.height() - 48.0).max(0.0))
        .vscroll(true)
        .show(ctx, |ui| {
            for part in PARTS {
                match part {
                    Part::Text(text) => {
                        ui.label(*text);
                    }
                    Part::Commands(commands) => {
                        ui.monospace(*commands);
                        if ui.button("Copy").clicked() {
                            ui.ctx().copy_text(commands.to_string());
                        }
                    }
                }
                ui.add_space(6.0);
            }
        });
}

/// The error and the warnings of a press that made no cards, above the result
/// that stays.
pub fn show_refused(ui: &mut egui::Ui, refused: &Outcome) {
    if let Some(error) = &refused.error {
        ui.colored_label(RED, error);
    }
    for warning in &refused.warnings {
        ui.colored_label(AMBER, warning);
    }
    ui.label(EARLIER_BELOW);
}

/// One run's result. Returns the text of a secret to copy, which the caller
/// asks about first.
pub fn show_outcome(
    ui: &mut egui::Ui,
    outcome: &Outcome,
    reveal: &mut bool,
) -> Option<Zeroizing<String>> {
    let mut copy = None;
    match &outcome.error {
        Some(error) => ui.colored_label(RED, error),
        None => ui.colored_label(GREEN, DONE),
    };
    for warning in &outcome.warnings {
        ui.colored_label(AMBER, warning);
    }
    if let Some(cards) = &outcome.cards {
        ui.label(what_it_makes(&outcome.seed_file));
        ui.label(format!("Fingerprint: {}", cards.fingerprint));
        if let Some(address) = &outcome.first_address {
            ui.label(format!("First address: {address}"));
        }
    }
    if let Some(files) = &outcome.files {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Wallet file for Bitcoin Core: {}", files.core.display()));
            if ui.button(COPY_CORE).clicked() {
                ui.ctx().copy_text(files.console.clone());
            }
        });
        ui.label(use_core(&files.core));
        ui.label(format!("Wallet file for Sparrow: {}", files.sparrow.display()));
        ui.label(USE_SPARROW);
        ui.label(WATCH_ONLY);
    }
    if let Some(cards) = &outcome.cards {
        public_card(ui, "Key card (mk1)", "Copy mk1", &cards.mk1);
        public_card(ui, "Wallet card (md1)", "Copy md1", &cards.md1);
        ui.horizontal_wrapped(|ui| {
            ui.label(SEED_CARD);
            ui.checkbox(reveal, "reveal");
            if ui.button("Copy ms1").clicked() {
                copy = Some(cards.ms1.clone());
            }
        });
        if *reveal {
            let text = egui::RichText::new(cards.ms1.as_str()).monospace();
            ui.add(egui::Label::new(text).selectable(false));
        } else {
            ui.monospace(crate::output_secrecy::mask_text(&cards.ms1));
        }
    }
    ui.label(format!(
        "This program did not change or delete the seed file {}.",
        outcome.seed_file.display()
    ));
    copy
}

fn public_card(ui: &mut egui::Ui, title: &str, button: &str, strings: &[String]) {
    ui.horizontal(|ui| {
        ui.label(title);
        if ui.button(button).clicked() {
            ui.ctx().copy_text(strings.join("\n"));
        }
    });
    for string in strings {
        ui.monospace(string);
    }
}
