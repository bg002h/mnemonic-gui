//! Keep sealed payload hashes and systemwide digests in separate flows.
use super::{
    files::Source,
    public::*,
    reading::{checks::field, public_row, WRONG_DESK},
    CliTab,
};
use crate::secrets;
use egui::Ui;
use std::path::Path;
use zeroize::Zeroizing;

const STATUS: &str = "Was an encrypted section present? Choose Yes or No.";
const OFFLINE: &str = "Use the offline computer. No records will follow you.";
const DIFFERENT: &str = "Keep the original. Check type, order and completeness.";

fn number(s: &str) -> Check<String> {
    let v: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if !secrets::is_hex_of(&v, &[32]) {
        return Err("Check the whole number. Enter all 32 hexadecimal digits.".into());
    }
    Ok(v.to_ascii_lowercase())
}
fn records(s: &str) -> Check<Vec<String>> {
    if secrets::text_holds_private_key(s) || secrets::task_private_words(s) {
        return Err(WRONG_DESK.into());
    }
    let mut rows = vec![];
    for (i, line) in s.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some(row) = public_row(line) else {
            return Err(format!(
                "Check row {}. Expected one public mk1, md1 or mr1 part.",
                i + 1
            ));
        };
        rows.push(row);
    }
    if rows.is_empty() || rows.len() > 256 {
        return Err("Add between 1 and 256 public parts.".into());
    }
    Ok(rows)
}
fn container(path: &str) -> Check<Zeroizing<Vec<u8>>> {
    let bytes = Source::binary(Path::new(path))?;
    // Only the public, unencrypted MNEMSYSW v1 subset. The released reader
    // checks the container and reports the digest. No unknown body goes to it.
    if bytes.len() < 52
        || !bytes.starts_with(b"MNEMSYSW\x01")
        || bytes[9..44].iter().chain(&bytes[48..52]).any(|&x| x != 0)
    {
        return Err(OFFLINE.into());
    }
    let n = u32::from_be_bytes(bytes[44..48].try_into().unwrap()) as usize;
    if bytes.len() != 52 + n || n > 32768 {
        return Err(OFFLINE.into());
    }
    records(std::str::from_utf8(&bytes[52..]).map_err(|_| OFFLINE)?).map_err(|_| OFFLINE)?;
    Ok(bytes)
}

#[derive(Default)]
pub(super) struct Compare {
    pub run: Run,
    system: Option<bool>,
    chosen: bool,
    sealed: Option<bool>,
    text: String,
    path: String,
    loaded: Option<Zeroizing<Vec<u8>>>,
    reading: String,
    computed: String,
    closed: bool,
    matched: Option<bool>,
    undo: Option<usize>,
}
impl Compare {
    pub fn screen(&self) -> &'static str {
        if !self.computed.is_empty() {
            "compare/3"
        } else if self.chosen {
            "compare/2"
        } else {
            "compare/1"
        }
    }
    fn plan(&self, p: &Programs) -> Check<Plan> {
        let (operation, call, details) = if self.system.ok_or("Choose one check.")? {
            let mut call = Call::new(p, CliTab::Me, "sysw", &["show", "-"])?;
            call.binary = self
                .loaded
                .clone()
                .ok_or("Choose a public systemwide file.")?;
            ("digest",call,vec!["Systemwide digest · Verified public records only · Unencrypted · Network unchecked".into()])
        } else {
            let sealed = self.sealed.ok_or(STATUS)?;
            let parts = records(&self.text)?;
            let mut c = Call::new(
                p,
                CliTab::Me,
                "hash",
                &[if sealed { "--sealed" } else { "--unsealed" }],
            )?;
            let mut lines = vec![format!(
                "Public hash · Encrypted section {} · Network unchecked",
                if sealed { "Yes" } else { "No" }
            )];
            for (i, v) in parts.iter().enumerate() {
                lines.push(format!("Part {} · {v}", i + 1))
            }
            c.args.extend(parts);
            ("hash", c, lines)
        };
        Ok(Plan {
            operation,
            calls: vec![call],
            details,
        })
    }
    fn current(&self) -> bool {
        self.system != Some(true)
            || self
                .loaded
                .as_ref()
                .is_some_and(|b| container(&self.path).is_ok_and(|v| &v == b))
    }
    fn extract(&self, r: &Reply) -> Check<String> {
        let s = std::str::from_utf8(&r.output).map_err(|_| UNKNOWN)?;
        let value = if self.system == Some(true) {
            s.lines()
                .find_map(|l| l.strip_prefix("digest:"))
                .ok_or(UNKNOWN)?
        } else {
            s
        };
        number(value)
    }
    fn reset(&mut self) {
        self.computed.clear();
        self.reading.clear();
        self.matched = None;
        self.run = Run::default()
    }
    pub fn show(&mut self, ui: &mut Ui, p: &Programs) -> bool {
        if self.closed {
            ui.label(WRONG_DESK);
            return false;
        }
        ui.label("These numbers measure different things.");
        if !self.chosen {
            ui.selectable_value(&mut self.system, Some(false), "Public hash");
            ui.selectable_value(&mut self.system, Some(true), "Systemwide digest");
            if ui
                .add_enabled(self.system.is_some(), egui::Button::new("Choose check"))
                .clicked()
            {
                self.chosen = true
            }
            return false;
        }
        ui.strong(if self.system == Some(true) {
            "Systemwide digest"
        } else {
            "Public hash"
        });
        if self.run.reviewing() {
            if !self.run.busy() && !self.current() {
                self.reset();
                self.loaded = None;
                self.run.error = Some("Input file changed. Review again.".into());
                return false;
            }
            if let Some(mut replies) = self.run.show(ui) {
                if !self.current() {
                    self.run.error = Some("Input file changed. Review again.".into());
                    self.loaded = None;
                } else {
                    match self.extract(&replies.remove(0)) {
                        Ok(v) => self.computed = v,
                        Err(e) => self.run.error = Some(e),
                    }
                }
            }
            return false;
        }
        if !self.computed.is_empty() {
            ui.label("Completed · Program status 0 · Calculated number");
            ui.monospace(
                self.computed
                    .as_bytes()
                    .chunks(4)
                    .map(|x| std::str::from_utf8(x).unwrap())
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            let before = self.reading.clone();
            if field(ui, "Display reading", &mut self.reading, false) {
                *self = Self::default();
                self.closed = true;
                return false;
            }
            if self.reading != before {
                self.matched = None;
                self.run.error = None
            }
            if ui.button("Compare whole number").clicked() {
                match number(&self.reading) {
                    Ok(v) => self.matched = Some(v == self.computed),
                    Err(e) => self.run.error = Some(e),
                }
            }
            if let Some(matches) = self.matched {
                ui.strong(if matches { "Matches" } else { "Differs" });
                ui.label(if matches {
                    "Public data matches. Private contents and recovery unchecked."
                } else {
                    DIFFERENT
                });
            }
            if ui.button("Edit").clicked() {
                self.reset()
            }
            self.run.show(ui);
            return ui.button("Finish").clicked();
        }
        let stop = if self.system == Some(true) {
            let before = self.path.clone();
            let stop = field(ui, "Systemwide file", &mut self.path, false);
            if before != self.path {
                self.loaded = None
            }
            if !stop && ui.button("Choose file").clicked() {
                if self.path.is_empty() {
                    if let Some(f) = rfd::FileDialog::new().pick_file() {
                        self.path = f.display().to_string()
                    }
                }
                match container(&self.path) {
                    Ok(b) => {
                        self.loaded = Some(b);
                        self.run.error = None
                    }
                    Err(e) => {
                        self.loaded = None;
                        self.run.error = Some(e)
                    }
                }
            }
            if self.loaded.is_some() && ui.button("Read systemwide digest").clicked() {
                self.run.review(self.plan(p))
            }
            stop
        } else {
            ui.label(
                "One public key, policy or Refugium card part per line. Keep the original order.",
            );
            let before = self.text.clone();
            let stop = field(ui, "Public records", &mut self.text, true);
            if before != self.text {
                // Other records may come from another payload: ask again.
                self.sealed = None;
                self.undo = None;
                self.run.error = None
            }
            let mut rows: Vec<_> = self.text.lines().collect();
            let mut swap = None;
            for i in 0..rows.len().min(256) {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("Part {}", i + 1));
                        if i > 0 && ui.button("Move up").clicked() {
                            swap = Some(i - 1)
                        }
                        if i + 1 < rows.len() && ui.button("Move down").clicked() {
                            swap = Some(i)
                        }
                    })
                });
            }
            if let Some(i) = self.undo {
                if ui.button("Undo order").clicked() {
                    swap = Some(i)
                }
            }
            if let Some(i) = swap {
                rows.swap(i, i + 1);
                self.text = rows.join("\n");
                self.undo = Some(i)
            }
            ui.label(STATUS);
            ui.selectable_value(&mut self.sealed, Some(true), "Yes");
            ui.selectable_value(&mut self.sealed, Some(false), "No");
            if !stop && ui.button("Calculate public hash").clicked() {
                self.run.review(self.plan(p))
            }
            stop
        };
        if stop {
            *self = Self::default();
            self.closed = true;
            return false;
        }
        self.run.show(ui);
        if ui.button("Back").clicked() {
            *self = Self::default()
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    const CARDS: &str = include_str!("../../tests/fixtures/tasks/mk.txt");
    #[test]
    #[ignore = "requires released me"]
    fn compare_modes_order_and_coverage() {
        let exe = std::env::var_os("ME_BIN").unwrap();
        let p = [(
            CliTab::Me,
            super::super::program::Program {
                executable: Some(exe.clone().into()),
                ..Default::default()
            },
        )]
        .into_iter()
        .collect();
        let mut page = Compare {
            system: Some(false),
            text: CARDS.into(),
            ..Default::default()
        };
        assert!(page.plan(&p).err().unwrap().contains(STATUS));
        let compute = |page: &Compare| {
            page.extract(
                &page
                    .plan(&p)
                    .unwrap()
                    .execute(&AtomicBool::new(false))
                    .unwrap()[0],
            )
            .unwrap()
        };
        page.sealed = Some(true);
        assert_eq!(
            compute(&page),
            number("696c 459c b9ea 97c8 41a8 9e43 1f2c 90e0").unwrap()
        );
        for (parts, expected) in [
            (
                include_str!("../../tests/fixtures/tasks/spellings/after.pol"),
                "65A5A8865AE36C38417FAC163BB54CB3",
            ),
            (
                include_str!("../../tests/fixtures/tasks/spellings/hash.pol"),
                "083C3D79FB2DA40A7E9624AF4113A112",
            ),
            (
                include_str!("../../tests/fixtures/tasks/spellings/one.untied"),
                "6B083AAF208871C1A4D8A17DDD02B36F",
            ),
        ] {
            page.text = parts.into();
            assert_eq!(compute(&page), number(expected).unwrap());
        }
        page.text = CARDS.into();
        page.sealed = Some(false);
        assert_eq!(
            compute(&page),
            number("c388 0d72 e0ef 17c4 d9c3 6856 b85a f2d8").unwrap()
        );
        page.text = CARDS.lines().rev().collect::<Vec<_>>().join("\n");
        assert_eq!(
            compute(&page),
            number("5e83 989d f27e 326f 8b18 fd89 dbfb f034").unwrap()
        );
        assert!(records("ms1").is_err() && records("text:00").is_err() && number("c388").is_err());
        let packed = std::process::Command::new(exe)
            .args([
                "sysw",
                "pack",
                "--no-now",
                "--no-passphrase",
                "--in",
                "tests/fixtures/tasks/mk.txt",
            ])
            .output()
            .unwrap();
        assert!(packed.status.success());
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), packed.stdout).unwrap();
        page.path = file.path().display().to_string();
        page.system = Some(true);
        page.loaded = Some(container(&page.path).unwrap());
        assert_eq!(
            compute(&page),
            number("126b b246 d246 eb5e 982b 9b3c 629e f3db").unwrap()
        );
        std::fs::write(file.path(), b"unknown").unwrap();
        assert!(!page.current());
    }
}
