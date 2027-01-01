//! Explicit public key bindings. Never publish a partial set.
use super::{
    files::{name_ok, Source, Stage},
    public::*,
    reading::{
        checks::{field, parts, valid_origin},
        WRONG_DESK,
    },
    CliTab,
};
use crate::secrets;
use bitcoin::bip32::{DerivationPath, Xpub};
use egui::Ui;
use serde_json::Value;
use std::path::Path;
const RECHECK: &str = "Input file changed. Review again.";
pub(super) const HOT:&str="Has the hot device of this set, or anything synced with it, been lost, stolen or out of your control?";
pub(super) const CONSEQUENCE: &str =
    "This can describe a different wallet. Compare an independent address.";
const UNTIED:&str="Make a shorter card that names no wallet. Nothing on it will show if it is mixed up with a card of another wallet of the same kind. Not together with `--tie`, `--from-md1` or `--from-md1-set`";
#[derive(Default, PartialEq, Clone, Copy)]
enum Input {
    #[default]
    Cards,
    One,
    File,
}
#[derive(Default)]
struct Sheet {
    folder: String,
    name: String,
    selected: Vec<bool>,
    stage: Option<Stage>,
    done: bool,
    error: Option<String>,
    written: usize,
}
type Choices = (
    Input,
    Option<&'static str>,
    String,
    String,
    String,
    String,
    bool,
    Option<Source>,
);
#[derive(Default)]
pub(crate) struct Keys {
    mode: Input,
    pub(super) run: Run,
    input: String,
    source: Option<Source>,
    records: Vec<Key>,
    pub flag: Option<&'static str>,
    cards: String,
    xpub: String,
    origin: String,
    privacy: bool,
    tie: String,
    untied: bool,
    ask: bool,
    hot: Option<bool>,
    closed: bool,
    outputs: Vec<Card>,
    sheet: Option<Sheet>,
    #[cfg(feature = "test-hooks")]
    pub pause: bool,
    #[cfg(feature = "test-hooks")]
    pub interrupt: bool,
}
#[derive(Clone, Debug)]
struct Key {
    pubkey: String,
    fp: String,
    path: String,
}
struct Card {
    key: Key,
    parts: Vec<String>,
    ties: Vec<String>,
}
fn path(s: &str) -> Check<String> {
    let d = s
        .trim_start_matches("m/")
        .parse::<DerivationPath>()
        .map_err(|_| "Check the origin path.")?;
    if d.is_empty() {
        return Err("Check the origin path.".into());
    }
    Ok(d.to_string().trim_start_matches("m/").into())
}
impl Key {
    fn parse(x: &str, origin: &str, privacy: bool, n: usize) -> Check<Self> {
        let key = x
            .parse::<Xpub>()
            .map_err(|_| format!("Check key in row {n}. Expected a public key."))?;
        let (fp, raw) = if privacy {
            ("", origin)
        } else {
            if !valid_origin(origin) {
                return Err(format!(
                    "Row {n} needs an origin or an explicit privacy choice."
                ));
            }
            origin.split_once('/').unwrap()
        };
        let path = path(raw)?;
        if key.depth as usize != path.split('/').count() {
            return Err(format!("Check origin in row {n}. Expected the key depth."));
        }
        Ok(Self {
            pubkey: key.to_string(),
            fp: fp.to_lowercase(),
            path,
        })
    }
    fn canonical(&self) -> String {
        format!("[{}/{}]{}", self.fp, self.path, self.pubkey)
    }
}
fn check_binding(previous: &[Key], key: &Key, n: usize) -> Check<()> {
    for (i, other) in previous.iter().enumerate() {
        if other.pubkey == key.pubkey
            || other.fp == key.fp && other.path == key.path && !key.fp.is_empty()
        {
            let problem = if other.canonical() == key.canonical() {
                "Duplicate key"
            } else {
                "Conflicting bindings"
            };
            return Err(format!("{problem} · rows {} and {n}.", i + 1));
        }
    }
    Ok(())
}
fn parse(text: &str) -> Check<Vec<Key>> {
    if secrets::text_holds_private_key(text) || secrets::task_private_words(text) {
        return Err(WRONG_DESK.into());
    }
    let mut result = vec![];
    for (i, row) in text.lines().enumerate() {
        let row = row.trim();
        if row.is_empty() || row.starts_with('#') {
            continue;
        }
        let n = i + 1;
        let Some((origin, x)) = row.strip_prefix('[').and_then(|r| r.split_once(']')) else {
            return Err(format!(
                "Row {n} needs an origin or an explicit privacy choice."
            ));
        };
        let key = Key::parse(x, origin, false, n)?;
        check_binding(&result, &key, n)?;
        result.push(key);
    }
    if result.is_empty() || result.len() > 256 {
        return Err("Choose a file with 1 to 256 key records.".into());
    }
    Ok(result)
}
fn strings(v: &Value) -> Check<Vec<String>> {
    v.as_array()
        .ok_or(UNKNOWN)?
        .iter()
        .map(|s| s.as_str().map(str::to_owned).ok_or(UNKNOWN.into()))
        .collect()
}
pub(super) fn encoded(value: &Value) -> Check<Vec<Vec<String>>> {
    let cards = if let Some(cards) = value["cards"].as_array() {
        if cards.is_empty() || cards.len() > 256 || value["card_count"] != cards.len() {
            return Err(UNKNOWN.into());
        }
        cards.iter().collect()
    } else {
        vec![value]
    };
    cards
        .into_iter()
        .map(|c| {
            let group = strings(&c["mk1_strings"])?;
            if group.is_empty()
                || c["chunk_count"] != group.len()
                || !group
                    .iter()
                    .all(|s| s.starts_with("mk1") && s.bytes().all(|b| b.is_ascii_alphanumeric()))
            {
                return Err(UNKNOWN.into());
            }
            Ok(group)
        })
        .collect()
}
impl Keys {
    fn choices(&self) -> Choices {
        (
            self.mode,
            self.flag,
            self.input.clone(),
            self.xpub.clone(),
            self.origin.clone(),
            self.tie.clone(),
            self.privacy,
            self.source.clone(),
        )
    }
    pub fn file(&mut self, flag: &'static str) {
        self.mode = Input::File;
        self.flag = Some(flag);
    }
    pub fn busy(&self) -> bool {
        self.run.busy() || self.sheet.as_ref().is_some_and(|s| s.stage.is_some())
    }
    fn current(&self) -> Check<()> {
        if self.mode == Input::File {
            let src = self.source.as_ref().ok_or("Choose file first.")?;
            if src.path != Path::new(&self.input) {
                return Err(RECHECK.into());
            }
            src.current()?
        }
        Ok(())
    }
    fn load(&mut self) -> Check<()> {
        self.source = None;
        self.records.clear();
        let (src, data) = Source::read(Path::new(&self.input))?;
        self.records = parse(&data)?;
        self.source = Some(src);
        Ok(())
    }
    fn build(&mut self, p: &Programs) -> Check<Plan> {
        let mut details = vec!["Network · Not specified by this record · Public keys only".into()];
        if self.mode == Input::Cards {
            let mut calls = vec![];
            for (i, line) in self.cards.lines().enumerate() {
                let row = parts(line);
                if row.is_empty()
                    || !row.iter().all(|k| {
                        k.starts_with("mk1") && k.bytes().all(|b| b.is_ascii_alphanumeric())
                    })
                {
                    return Err(format!("Check key card in row {}.", i + 1));
                }
                details.push(format!("Row {} · {}", i + 1, line));
                calls.push(
                    Call::new(p, CliTab::Mk, "decode", &["--json", "--in", "-"])?
                        .with_lines(row)?,
                );
            }
            if calls.is_empty() {
                return Err("Add a key card.".into());
            }
            return Ok(Plan {
                operation: "comparison",
                calls,
                details,
            });
        }
        self.current()?;
        if self.hot != Some(false) {
            return Err("Check the hot device before making a card.".into());
        }
        let mut c = Call::new(p, CliTab::Mk, "encode", &["--json"])?;
        if self.untied {
            if !self.tie.is_empty() {
                return Err("Choose a tie or Untied.".into());
            }
            c.args.push("--untied".into());
            details.push("Exception used · Untied".into())
        } else {
            if !secrets::is_hex_of(&self.tie, &[8]) {
                return Err("Enter an eight-digit wallet tie.".into());
            }
            c.args.extend(["--tie".into(), self.tie.to_lowercase()]);
            details.push(format!(
                "Wallet tie {} · Not checked against the wallet.",
                self.tie
            ))
        }
        if self.mode == Input::File {
            let flag = self.flag.ok_or("Choose the file spelling.")?;
            c.args.extend([flag.into(), "-".into()]);
            c = c.with_lines(self.records.iter().map(Key::canonical).collect())?;
            details.push(format!(
                "Public keys file · {flag} · Standard input · {} rows",
                self.records.len()
            ));
        } else {
            let key = Key::parse(&self.xpub, &self.origin, self.privacy, 1)?;
            c.args.extend([
                "--xpub".into(),
                key.pubkey.clone(),
                "--origin-path".into(),
                format!("m/{}", key.path),
            ]);
            if self.privacy {
                c.args.push("--privacy-preserving".into())
            } else {
                c.args
                    .extend(["--origin-fingerprint".into(), key.fp.clone()]);
            }
            self.records = vec![key];
        }
        details.push(
            "Hot device loss · No · Check every output again with mk decode. No file saved yet."
                .into(),
        );
        for (i, key) in self.records.iter().enumerate() {
            details.push(format!("Row {} · {}", i + 1, key.canonical()))
        }
        Ok(Plan {
            operation: "encoding",
            calls: vec![c],
            details,
        })
    }
    fn verify(&self, replies: &[Reply]) -> Check<Vec<Card>> {
        self.current()?;
        let (groups, decoded) = if self.mode == Input::Cards {
            (self.cards.lines().map(parts).collect::<Vec<_>>(), replies)
        } else {
            let groups = encoded(&replies.first().ok_or(UNKNOWN)?.json()?)?;
            if groups.len() != self.records.len() {
                return Err(UNKNOWN.into());
            }
            (groups, &replies[1..])
        };
        if groups.is_empty() || groups.len() != decoded.len() {
            return Err(UNKNOWN.into());
        }
        let mut result = vec![];
        let mut seen = vec![];
        for (i, (parts, r)) in groups.into_iter().zip(decoded).enumerate() {
            let v = r.json()?;
            if r.warning || v["corrected"] != false || v["chunks"] != parts.len() {
                return Err(UNKNOWN.into());
            }
            let pubkey = v["xpub"].as_str().ok_or(UNKNOWN)?;
            let fp = v["origin_fingerprint"].as_str().unwrap_or("");
            let path = v["origin_path"].as_str().ok_or(UNKNOWN)?;
            let origin = if fp.is_empty() {
                path.into()
            } else {
                format!("{fp}/{path}")
            };
            let key = Key::parse(pubkey, &origin, fp.is_empty(), i + 1)?;
            let ties = strings(&v["wallet_ties"])?;
            if self.mode != Input::Cards
                && (key.canonical() != self.records[i].canonical()
                    || if self.untied {
                        !ties.is_empty()
                    } else {
                        ties != [self.tie.to_lowercase()]
                    })
            {
                return Err(format!("Key {} conflicts with this policy.", i + 1));
            }
            check_binding(&seen, &key, i + 1)?;
            seen.push(key.clone());
            result.push(Card { key, parts, ties });
        }
        Ok(result)
    }
    pub(super) fn show(&mut self, ui: &mut Ui, p: &Programs) -> bool {
        if self.closed {
            ui.label(WRONG_DESK);
            return false;
        }
        if self.sheet.is_some() {
            self.save(ui);
            return false;
        }
        if self.run.reviewing() {
            if !self.run.busy() && self.current().is_err() {
                self.run = Run::default();
                self.run.error = Some(RECHECK.into());
                self.untied = false;
                self.hot = None;
                return false;
            }
            if let Some(replies) = self.run.show(ui) {
                match self.verify(&replies) {
                    Ok(cards) => self.outputs = cards,
                    Err(e) => self.run.error = Some(e),
                }
                self.hot = None;
            }
            if !self.run.reviewing() && self.outputs.is_empty() {
                self.untied = false;
                self.hot = None;
            }
            return false;
        }
        if !self.outputs.is_empty() {
            ui.heading("Completed with warnings");
            ui.label("Program status 0 · Compare the key origins with the wallet. Their ownership and wallet bindings remain unchecked.");
            if self.untied {
                ui.label("Exception used · Untied");
            }
            for (i, c) in self.outputs.iter().enumerate() {
                // Entered cards are only read. New cards are compared with their rows.
                let state = if self.mode == Input::Cards {
                    "Readable"
                } else {
                    "Matches"
                };
                ui.strong(format!("Row {} · {state}", i + 1));
                ui.label(c.key.canonical());
                ui.label(format!(
                    "Wallet tie · {} · {} parts",
                    if c.ties.is_empty() {
                        "Untied".into()
                    } else {
                        c.ties.join(", ")
                    },
                    c.parts.len()
                ));
                for part in &c.parts {
                    ui.label(part);
                }
            }
            ui.label(format!("{} cards", self.outputs.len()));
            if ui.button("Save selected files").clicked() {
                self.sheet = Some(Sheet {
                    selected: vec![false; self.outputs.len()],
                    ..Default::default()
                })
            }
            if ui.button("Edit").clicked() {
                self.outputs.clear();
                self.untied = false;
            }
            return ui.button("Finish").clicked();
        }
        let before_edit = self.choices();
        let mut stop = false;
        for (mode, label) in [
            (Input::Cards, "Key cards"),
            (Input::One, "Single key"),
            (Input::File, "Public keys file"),
        ] {
            if ui.selectable_label(self.mode == mode, label).clicked() && self.mode != mode {
                *self = Self {
                    mode,
                    ..Default::default()
                };
            }
        }
        match self.mode {
            Input::Cards => {
                ui.label("Enter one whole key card per row. Separate its parts with spaces.");
                stop |= field(ui, "Key cards in order", &mut self.cards, true);
            }
            Input::One => {
                stop |= field(ui, "Public key", &mut self.xpub, false);
                ui.checkbox(&mut self.privacy, "Privacy-preserving");
                ui.label(if self.privacy {
                    "Enter the origin path without a fingerprint."
                } else {
                    "Enter fingerprint/path."
                });
                stop |= field(ui, "Origin", &mut self.origin, false);
            }
            Input::File => {
                for flag in ["--in", "--keys"] {
                    ui.selectable_value(&mut self.flag, Some(flag), flag);
                }
                let before = self.input.clone();
                stop |= field(ui, "Input file", &mut self.input, false);
                if self.input != before {
                    self.records.clear();
                    self.source = None;
                }
                if !stop && ui.button("Choose file").clicked() {
                    if self.input.is_empty() {
                        if let Some(f) = rfd::FileDialog::new().pick_file() {
                            self.input = f.display().to_string()
                        }
                    }
                    if !self.input.is_empty() {
                        self.run.error = self.load().err();
                        stop = self.run.error.as_deref() == Some(WRONG_DESK);
                    }
                }
                for (i, k) in self.records.iter().enumerate() {
                    ui.label(format!("Row {} · {}", i + 1, k.canonical()));
                }
            }
        }
        if self.mode != Input::Cards {
            stop |= field(ui, "Wallet tie", &mut self.tie, false);
            if self.choices() != before_edit {
                self.untied = false;
                self.hot = None;
                self.ask = false
            }
            if ui.button("Untied").clicked() {
                self.ask = true;
            }
            if self.ask {
                ui.strong("Untied changes this check");
                ui.label(format!(
                    "All {} rows · No wallet tie",
                    self.records.len().max(1)
                ));
                ui.label(CONSEQUENCE);
                ui.label(UNTIED);
                if ui.button("Apply Untied once").clicked() {
                    self.untied = true;
                    self.ask = false;
                    self.tie.clear();
                }
                if ui.button("Go back").clicked() {
                    self.ask = false;
                    self.untied = false
                }
            }
            if self.untied {
                ui.label("Exception used · Untied");
            }
            ui.label(HOT);
            ui.selectable_value(&mut self.hot, Some(false), "No");
            ui.selectable_value(&mut self.hot, Some(true), "Yes or not sure");
        }
        if stop {
            *self = Self::default();
            self.closed = true;
            return false;
        }
        if !self.ask && ui.button("Check each key").clicked() {
            let plan = self.build(p);
            self.run.review(plan);
        }
        self.run.show(ui);
        false
    }
    fn save(&mut self, ui: &mut Ui) {
        let valid = self.current().is_ok();
        let sheet = self.sheet.as_mut().unwrap();
        ui.heading("Save selected files");
        if sheet.done {
            if let Some(e) = &sheet.error {
                ui.label(e);
            } else {
                ui.label("Saved");
            }
            ui.label(
                Path::new(&sheet.folder)
                    .join(&sheet.name)
                    .display()
                    .to_string(),
            );
            if ui.button("Back").clicked() {
                self.sheet = None
            }
            return;
        }
        if let Some(stage) = &mut sheet.stage {
            ui.label(format!("{} files staged.", sheet.written));
            if ui.button("Stop").clicked() || !valid {
                sheet.stage = None;
                sheet.error = Some(if valid { "Stopped" } else { RECHECK }.into());
                return;
            }
            #[cfg(feature = "test-hooks")]
            if self.pause && sheet.written == 1 {
                return;
            }
            match stage.advance(
                #[cfg(feature = "test-hooks")]
                self.interrupt,
            ) {
                Ok(false) => {
                    sheet.written += 1;
                }
                Ok(true) => {
                    sheet.done = true;
                    sheet.stage = None;
                }
                Err(e) => {
                    sheet.stage = None;
                    sheet.done = e.starts_with("Saving interrupted.");
                    sheet.error = Some(e);
                }
            }
            ui.ctx().request_repaint();
            return;
        }
        if !valid {
            ui.label(RECHECK);
        }
        let stop = field(ui, "Destination folder", &mut sheet.folder, false)
            | field(ui, "Name", &mut sheet.name, false);
        if stop {
            *self = Self::default();
            self.closed = true;
            return;
        }
        if ui.button("Choose folder").clicked() {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                sheet.folder = folder.display().to_string()
            }
        }
        let dest = Path::new(&sheet.folder).join(&sheet.name);
        if ui.button("Select all").clicked() {
            sheet.selected.fill(true)
        }
        let mut files = vec![];
        for (i, (record, take)) in self.outputs.iter().zip(&mut sheet.selected).enumerate() {
            let name = format!("key-{:03}.mk1", i + 1);
            ui.checkbox(take, dest.join(&name).display().to_string());
            if *take {
                files.push((name, record.parts.join("\n") + "\n"))
            }
        }
        ui.label(format!(
            "{} public key files · UTF-8 · Only you can read them · Folder 0700 · Files 0600",
            files.len()
        ));
        if let Some(e) = &sheet.error {
            ui.label(e);
        }
        let available = dest.is_absolute()
            && name_ok(&sheet.name)
            && Path::new(&sheet.folder).is_dir()
            && std::fs::symlink_metadata(&dest).is_err();
        if !available && !sheet.name.is_empty() {
            ui.label("Choose an existing directory and a new name. Nothing saved.");
        }
        if ui
            .add_enabled(
                available && valid && !files.is_empty(),
                egui::Button::new("Save"),
            )
            .clicked()
        {
            sheet.written = 0;
            sheet.error = None;
            match Stage::start(Path::new(&sheet.folder), &sheet.name, files) {
                Ok(stage) => sheet.stage = Some(stage),
                Err(e) => sheet.error = Some(e),
            }
        }
        if ui.button("Back").clicked() {
            self.sheet = None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires released mk"]
    fn single_key_round_trip_and_explicit_privacy() {
        let p = [(
            CliTab::Mk,
            crate::tasks::program::Program {
                executable: Some(std::env::var_os("MK_BIN").unwrap().into()),
                ..Default::default()
            },
        )]
        .into_iter()
        .collect();
        let mut page=Keys{mode:Input::One,xpub:"tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M".into(),tie:"cdd1a3e4".into(),hot:Some(false),..Default::default()};
        assert!(page.build(&p).is_err());
        for (origin, privacy) in [("73c5da0a/84'/1'/0'", false), ("84'/1'/0'", true)] {
            page.origin = origin.into();
            page.privacy = privacy;
            let replies = page
                .build(&p)
                .unwrap()
                .execute(&std::sync::atomic::AtomicBool::new(false))
                .unwrap();
            let cards = page.verify(&replies).unwrap();
            assert_eq!(cards[0].key.fp.is_empty(), privacy);
            assert_eq!(cards[0].key.pubkey, page.xpub);
        }
    }
}
