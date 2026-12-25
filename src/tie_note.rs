//! What a run says of key cards and the wallet they name
//! (`SPEC_mk1_optional_wallet_tie` v0.4, 5.1 to 5.5).
//!
//! A program may end with 0 and still say that a card names another wallet, that
//! no card names one, or that a card's tie was not compared. The window then shows
//! those lines above the output, whatever "show stdout" and "show stderr" say, and
//! its exit line does not read as a plain "done".
//!
//! The row `mk1_wallet_tie` of `mnemonic verify-bundle` is read so that only a row
//! that says it ran counts as one: `skipped` beside `"passed": true`, `not checked`
//! beside `"passed": null` and any form not known here are all "not compared".

/// The exit line of a run that ended with 0 and warned of a key card.
pub const WARNED: &str = "exit: 0 — done, but with a warning on the key cards: read it below";

/// The same where a tie was not compared. A card that names no wallet gets no
/// word that sounds like a check that passed.
pub const NOT_COMPARED: &str =
    "exit: 0 — done, but the wallet tie of a key card was not compared: read why below";

/// The row of `verify-bundle`; `[i]` follows in a multisig.
const ROW: &str = "mk1_wallet_tie";

/// Every text on a tie holds one of these. Each has a word (or a mark) that is in
/// no BIP-39 list, so a line that shows a generated passphrase holds none.
const ON_TIES: [&str; 16] = [
    "do not restore a wallet together",
    "names no wallet",
    "name no wallet",
    "names wallet",
    "names another wallet",
    "key card names",
    "key cards name",
    "key cards for",
    "name different wallets",
    "also names",
    "wallet tie",
    "wallet_tie",
    "accept-tie-mismatch",
    "holds no key for @",
    "can name it; use --untied",
    "wallets on the card are",
];
/// The refusals of a card that is damaged, or of an older version.
const NOT_READ: [&str; 2] = ["names a wallet, and names none", "mk1 version "];

/// A warning, or a note that a holder must not pass over (N1), beside exit 0.
const WARNS: [&str; 7] = [
    "names another wallet (",
    "no key card names it",
    "no key card names its wallet",
    "the key card names no wallet, so",
    "make a wallet that a key card names",
    "By the wallet they name",
    "name different wallets",
];
/// The key was compared, its tie was not.
const COMPARED_LESS: [&str; 3] = [
    "wallet tie not compared",
    "only its key and path were compared",
    "only the values you gave were compared",
];
/// `note: address 1 (chain 0, index 1) is ...`: an address that stdout does not show.
const ADDRESS: &str = "note: address ";
/// A row that passes beside a card that names only other wallets.
const ANOTHER_CARD: &str = "another card names this wallet";

/// What a run says of the ties of its key cards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TieNote {
    /// The lines, whole and in order: stdout's, then stderr's.
    pub lines: Vec<String>,
    /// A line is a warning.
    pub warns: bool,
    /// A tie was not compared.
    pub not_compared: bool,
}

impl TieNote {
    /// The exit line of a run that ended with 0, if it is not a plain "done".
    pub fn exit_line(&self) -> Option<&'static str> {
        match (self.warns, self.not_compared) {
            (true, _) => Some(WARNED),
            (_, true) => Some(NOT_COMPARED),
            _ => None,
        }
    }

    /// A warning tells the holder to compare addresses.
    pub fn asks_for_addresses(&self) -> bool {
        self.warns && self.lines.iter().any(|l| l.contains(" address"))
    }

    fn take(&mut self, line: &str) {
        let has = |of: &[&str]| of.iter().any(|t| line.contains(t));
        let row = row_of(line);
        if row.is_none() && !has(&ON_TIES) && !has(&NOT_READ) && !has(&COMPARED_LESS) {
            return;
        }
        self.warns |= has(&WARNS) || line.contains(ANOTHER_CARD);
        self.not_compared |= has(&COMPARED_LESS) || row == Some(Row::NotCompared);
        self.lines.push(line.to_string());
    }

    fn take_json(&mut self, v: &serde_json::Value) {
        match v {
            serde_json::Value::Array(of) => of.iter().for_each(|v| self.take_json(v)),
            serde_json::Value::Object(o) => {
                let text = |k: &str| o.get(k).and_then(|v| v.as_str()).filter(|t| !t.is_empty());
                match text("name").filter(|n| n.starts_with(ROW)) {
                    Some(name) => {
                        self.take_json_row(name, text, o.get("passed").and_then(|p| p.as_bool()));
                    }
                    None => o.values().for_each(|v| self.take_json(v)),
                }
            }
            _ => {}
        }
    }

    fn take_json_row<'a>(
        &mut self,
        name: &str,
        text: impl Fn(&str) -> Option<&'a str>,
        passed: Option<bool>,
    ) {
        let detail = text("detail").unwrap_or_default();
        let ran = text("decode_error").is_none() && matches!(text("status"), None | Some("ok"));
        self.lines.push(match passed {
            Some(true) if ran => {
                self.warns |= detail.contains(ANOTHER_CARD);
                format!("{name}: {detail}")
            }
            Some(false) => format!("{name}: failed: {}", text("decode_error").unwrap_or(detail)),
            _ => {
                self.not_compared = true;
                let why = text("decode_error").unwrap_or(detail);
                let why = why.strip_prefix("skipped: ").unwrap_or(why);
                format!("{name}: not compared: {why}")
            }
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    Ran,
    NotCompared,
}

/// A row on a tie in text: `mk1_wallet_tie[0]: ok ...`, `✓ mk1_wallet_tie: ...`.
fn row_of(line: &str) -> Option<Row> {
    let line = line.trim_start();
    let marked = ["✓ ", "✗ "].iter().find_map(|m| line.strip_prefix(m));
    let row = marked
        .or_else(|| line.strip_prefix("- "))
        .unwrap_or(line)
        .strip_prefix(ROW)?;
    let says = row
        .split_once(':')
        .map_or("", |(_, says)| says.trim_start());
    let ran = marked.is_some() || matches!(says.split(' ').next(), Some("ok" | "fail"));
    Some(if ran { Row::Ran } else { Row::NotCompared })
}

/// Read a run's output. stdout is read only for the two commands that write of
/// ties there; for others it can be a secret.
pub fn read(argv: &[String], stdout: &[u8], stderr: &[u8]) -> TieNote {
    let mut note = TieNote::default();
    let bin = argv
        .first()
        .and_then(|b| crate::app::CliTab::from_bin_name(b));
    let verb = argv.get(1).map(String::as_str);
    use crate::app::CliTab::{Mk, Mnemonic};
    if matches!(
        (bin, verb),
        (Some(Mnemonic), Some("verify-bundle")) | (Some(Mk), Some("verify"))
    ) {
        let out = String::from_utf8_lossy(stdout);
        match serde_json::from_str::<serde_json::Value>(&out) {
            Ok(v) => note.take_json(&v),
            Err(_) => out.lines().for_each(|l| note.take(l)),
        }
    }
    let err = String::from_utf8_lossy(stderr);
    err.lines().for_each(|l| note.take(l));
    if note.warns {
        // The warning asks for two addresses; the program names the second here.
        note.lines.extend(
            err.lines()
                .filter(|l| l.contains(ADDRESS))
                .map(String::from),
        );
    }
    note
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `sysw pack` prints its new passphrase on stderr. No text looked for can
    /// stand in it, so the lines shown in clear never hold one.
    #[test]
    fn no_text_looked_for_can_be_words_of_a_passphrase() {
        let words = bip39::Language::English.word_list();
        for text in ON_TIES.iter().chain(&NOT_READ).chain(&COMPARED_LESS) {
            // The text may begin and end inside a word.
            let parts: Vec<&str> = text.trim_end().split(' ').collect();
            let last = parts.len() - 1;
            let fits = |i: usize| {
                words.iter().any(|w| match (i == 0, i == last) {
                    (true, true) => w.contains(parts[i]),
                    (true, false) => w.ends_with(parts[i]),
                    (false, true) => w.starts_with(parts[i]),
                    _ => *w == parts[i],
                })
            };
            assert!(!(0..=last).all(fits), "{text:?}");
        }
    }
}
