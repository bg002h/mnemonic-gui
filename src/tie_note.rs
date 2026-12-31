//! What a run says of key cards and the wallet they name
//! (`SPEC_mk1_optional_wallet_tie` v0.4, 5.1 to 5.5).
//!
//! A program may end with 0 and still say that a card names another wallet, that
//! no card names one, or that a card's tie was not compared. The window then shows
//! those lines above the output, whatever "show stdout" and "show stderr" say, and
//! its exit line does not read as a plain "done".
//!
//! Silence is never "compared". A tie counts as compared only where the program
//! says so in a form that is known here; a run on key cards that says nothing, or
//! says it in another form, reads as "not compared", with a line that tells why.

use serde_json::Value;

/// The exit line of a run that ended with 0 and warned of a key card.
pub const WARNED: &str = "exit: 0 — done, but with a warning on the key cards: read it below";

/// The same where a tie was not compared. A card that names no wallet gets no
/// word that sounds like a check that passed.
pub const NOT_COMPARED: &str =
    "exit: 0 — done, but the wallet tie of a key card was not compared: read why below";

/// The lines of the window's own, where the program gives none.
const SILENT: &str = "The program said nothing of a key card's wallet tie that this window can read: take the tie as not compared.";
const EVERY_KEY: &str = "The policy card holds every key. The program compared the key cards with it and gave no warning on the wallets they name.";
const NOT_ASKED: &str = "The card names a wallet, and no wallet was given to compare it with: --tie, --from-md1 or --from-md1-set.";
const UNTIED_CARD: &str = "The card names no wallet, so there was no tie to compare.";

/// The row of `verify-bundle`; `[i]` follows in a multisig.
const ROW: &str = "mk1_wallet_tie";
/// The row on the key of the same card, which stands beside it.
const KEY_ROW: &str = "mk1_xpub_match";

/// `mr`: two xpub texts of one key state different parent fingerprints, a warning
/// on the key cards. Its line says that "the addresses are the same", so it asks
/// for no comparison of them.
const TWO_PARENTS: &str = "of the two xpub texts is the signer's own";

/// Every text on a tie holds one of these. Each has a word (or a mark) that is in
/// no BIP-39 list, so a line that shows a generated passphrase holds none.
const ON_TIES: [&str; 20] = [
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
    // `mr` says "key plate" where the others say "key card".
    "no plate names it",
    "key plates name",
    "no key plate names",
    TWO_PARENTS,
];
/// The refusals of a card that is damaged, or of an older version.
const NOT_READ: [&str; 2] = ["names a wallet, and names none", "mk1 version "];

/// A warning, or a note that a holder must not pass over (N1), beside exit 0.
const WARNS: [&str; 9] = [
    "names another wallet (",
    "no plate names it",
    "no key card names it",
    "no key card names its wallet",
    "the key card names no wallet, so",
    "make a wallet that a key card names",
    "By the wallet they name",
    "name different wallets",
    TWO_PARENTS,
];
/// The key was compared, its tie was not.
const COMPARED_LESS: [&str; 4] = [
    "the wallet that the key plates name was not compared",
    "wallet tie not compared",
    "only its key and path were compared",
    "only the values you gave were compared",
];
/// V1: a card names the wallet that the keys make.
const NAMED: [&str; 2] = ["key cards name it: ", "and the key card names it: "];
/// `mk verify` on a card and on every value it was given.
const VERIFIED: &str = "OK: mk1 string(s) decode ";
const ALL_MATCH: &str = " inputs match)";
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

    /// A warning tells the holder to compare addresses. [`TWO_PARENTS`] is not
    /// that warning, and its line is not read for the word.
    pub fn asks_for_addresses(&self) -> bool {
        let others = || self.lines.iter().filter(|l| !l.contains(TWO_PARENTS));
        let warns = |l: &String| WARNS.iter().any(|w| l.contains(w)) || l.contains(ANOTHER_CARD);
        others().any(warns) && others().any(|l| l.contains(" address"))
    }

    fn not_compared(&mut self, why: &str) {
        self.not_compared = true;
        self.lines.push(why.to_string());
    }

    fn take(&mut self, line: &str) {
        let has = |of: &[&str]| of.iter().any(|t| line.contains(t));
        let row = row_of(line, ROW);
        if row.is_none() && !has(&ON_TIES) && !has(&NOT_READ) && !has(&COMPARED_LESS) {
            return;
        }
        self.warns |= has(&WARNS) || line.contains(ANOTHER_CARD);
        self.not_compared |= has(&COMPARED_LESS) || row.is_some_and(|r| !r.ran);
        self.lines.push(line.to_string());
    }

    /// `verify-bundle`: every card whose key has a row needs one on its tie that ran.
    fn take_bundle(&mut self, out: &str, err: &str) {
        let (mut keys, mut ties) = (Vec::new(), Vec::new());
        match serde_json::from_str::<Value>(out) {
            Ok(v) => self.take_checks(&v, &mut keys, &mut ties),
            Err(_) => out.lines().for_each(|l| self.take(l)),
        }
        for line in out.lines().chain(err.lines()) {
            keys.extend(row_of(line, KEY_ROW).map(|r| r.of));
            ties.extend(row_of(line, ROW).map(|r| r.of));
        }
        if ties.is_empty() || keys.iter().any(|k| !ties.contains(k)) {
            self.not_compared(SILENT);
        }
    }

    fn take_checks(&mut self, v: &Value, keys: &mut Vec<String>, ties: &mut Vec<String>) {
        for check in v["checks"].as_array().into_iter().flatten() {
            let text = |k: &str| check[k].as_str().filter(|t| !t.is_empty());
            let Some(name) = text("name") else { continue };
            if let Some(of) = name.strip_prefix(KEY_ROW) {
                keys.push(of.into());
            }
            let Some(of) = name.strip_prefix(ROW) else {
                continue;
            };
            let detail = text("detail").unwrap_or_default();
            let error = text("decode_error");
            match check["passed"].as_bool() {
                Some(false) => self
                    .lines
                    .push(format!("{name}: failed: {}", error.unwrap_or(detail))),
                Some(true)
                    if error.is_none()
                        && matches!(text("status"), None | Some("ok"))
                        && says_it_names(detail) =>
                {
                    self.warns |= detail.contains(ANOTHER_CARD);
                    self.lines.push(format!("{name}: {detail}"));
                }
                _ => {
                    let why = error.unwrap_or(detail);
                    let why = why.strip_prefix("skipped: ").unwrap_or(why);
                    let why = if why.is_empty() { SILENT } else { why };
                    self.not_compared(&format!("{name}: not compared: {why}"));
                }
            }
            ties.push(of.into());
        }
    }

    /// `mk verify`: what was asked decides what an answer means.
    fn take_verify(&mut self, args: &[String], out: &str) {
        let given = |f: &str| args.iter().any(|a| a == f);
        let policy = given("--from-md1") || given("--from-md1-set");
        let (tie, untied) = (given("--tie"), given("--untied"));
        let Ok(v) = serde_json::from_str::<Value>(out) else {
            out.lines().for_each(|l| self.take(l));
            let ok = |l: &str| l.starts_with(VERIFIED) && l.ends_with(ALL_MATCH);
            if !self.not_compared && !out.lines().any(ok) {
                self.not_compared(SILENT);
            } else if !self.not_compared && !(policy || tie || untied) {
                self.not_compared(NOT_ASKED);
            }
            return;
        };
        let ties = v["wallet_ties"].as_array();
        let checked = |m: &Value| m["result"].as_str() == Some("checked");
        match ties {
            Some(of) if of.is_empty() && untied && !policy => {}
            Some(of) if of.is_empty() => self.not_compared(UNTIED_CARD),
            Some(of) if !of.iter().all(|t| t.as_str().is_some_and(|t| !t.is_empty())) => {
                self.not_compared(SILENT)
            }
            Some(_) if policy => match v["membership"].as_array() {
                Some(m) if !m.is_empty() && m.iter().all(checked) => {}
                _ => self.not_compared(SILENT),
            },
            Some(_) if tie => {}
            Some(_) => self.not_compared(NOT_ASKED),
            None => self.not_compared(SILENT),
        }
    }
}

fn says_it_names(detail: &str) -> bool {
    detail.contains("the card names ")
}

struct Row {
    /// `[i]`, or nothing in a wallet of one key.
    of: String,
    ran: bool,
}

/// The row `name` in text: `mk1_wallet_tie[0]: ok ...`, `✓ mk1_wallet_tie: ...`.
fn row_of(line: &str, name: &str) -> Option<Row> {
    let line = line.trim_start();
    // Escapes: these marks are read from the tools' text, never drawn.
    let marked = ["\u{2713} ", "\u{2717} "]
        .iter()
        .find_map(|m| line.strip_prefix(m));
    let row = marked
        .or_else(|| line.strip_prefix("- "))
        .unwrap_or(line)
        .strip_prefix(name)?;
    let (of, says) = row.split_once(':').unwrap_or((row, ""));
    let ran =
        marked.is_some() || matches!(says.trim_start().split(' ').next(), Some("ok" | "fail"));
    Some(Row {
        of: of.to_string(),
        ran: ran && (name != ROW || says_it_names(says)),
    })
}

/// Whether key cards were given to a run whose word on them is on stderr.
fn has_key_cards(
    bin: crate::app::CliTab,
    verb: &str,
    args: &[String],
    out: &str,
    err: &str,
) -> bool {
    use crate::app::CliTab::{Md, Me, Mnemonic};
    match (bin, verb) {
        (Md, "address" | "descriptor") => args
            .iter()
            .any(|a| a == "--from-mk1" || a == "--from-mk1-file"),
        // `--cosigner` also takes an xpub: `mk1...`, or `@N=mk1...`.
        (Mnemonic, "restore") => args.windows(2).any(|w| {
            let card = w[1].rsplit('=').next().unwrap_or_default();
            w[0] == "--cosigner" && card.trim_start().to_ascii_lowercase().starts_with("mk1")
        }),
        // The cards are in a file: the manifest lists them, or the plates on stderr.
        (Me, "bundle") => {
            let kinds = |v: &Value, list: &str| -> Option<bool> {
                let of = v[list].as_array()?;
                let is_key = |x: &Value| x["kind"].as_str().map(|k| k.starts_with("mk1"));
                of.iter().map(is_key).try_fold(false, |a, k| Some(a | k?))
            };
            match serde_json::from_str::<Value>(out) {
                Ok(v) => match (kinds(&v, "sets"), kinds(&v, "plates")) {
                    (None, None) => true,
                    (sets, plates) => sets == Some(true) || plates == Some(true),
                },
                Err(_) => !err.contains("  plate ") || err.contains("  mk1 ["),
            }
        }
        _ => false,
    }
}

/// Whether the program compared the key cards with a policy card that holds every
/// key. It is silent then on cards that all name the wallet. No text of stdout
/// leaves here.
fn has_every_key(bin: crate::app::CliTab, verb: &str, stdout: &[u8], err: &str) -> bool {
    use crate::app::CliTab::{Me, Mnemonic};
    let out = String::from_utf8_lossy(stdout);
    match (bin, verb) {
        (Mnemonic, "restore") => {
            let says = |t: &str| out.contains(t) || err.contains(t);
            (says("cross-checked") || says("Cross-checked")) && !says("MISMATCH")
        }
        (Me, "bundle") => serde_json::from_str::<Value>(&out).is_ok_and(|v| {
            v["key_slots"].as_u64().is_some_and(|n| n > 0)
                && v["keyless_template"].as_bool() == Some(false)
                // Left out when no key is missing. In another form it is not known.
                && v.get("missing_keys")
                    .is_none_or(|m| m.as_array().is_some_and(Vec::is_empty))
        }),
        _ => false,
    }
}

/// Read a run's output. stdout is read only for the commands that write of ties or
/// plates there; for others it can be a secret.
pub fn read(argv: &[String], exit_code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> TieNote {
    use crate::app::CliTab::{Me, Mk, Mnemonic};
    let mut note = TieNote::default();
    let bin = argv
        .first()
        .and_then(|b| crate::app::CliTab::from_bin_name(b));
    let verb = argv.get(1).map_or("", String::as_str);
    let args = argv.get(2..).unwrap_or_default();
    let err = String::from_utf8_lossy(stderr);
    // The sums of 4 and 16 are results too: "verify this", "a correction was applied".
    let done = exit_code.is_some_and(|c| c & !(4 | 16) == 0);
    let reads_stdout = matches!(
        (bin, verb),
        (Some(Mnemonic), "verify-bundle") | (Some(Mk), "verify") | (Some(Me), "bundle")
    );
    let out = match reads_stdout {
        true => String::from_utf8_lossy(stdout),
        false => "".into(),
    };
    match (bin, verb) {
        (Some(Mnemonic), "verify-bundle") if done => note.take_bundle(&out, &err),
        (Some(Mk), "verify") if done => note.take_verify(args, &out),
        // A check that said no: its rows, and nothing on what is not there.
        (Some(Mnemonic), "verify-bundle") => match serde_json::from_str::<Value>(&out) {
            Ok(v) => note.take_checks(&v, &mut Vec::new(), &mut Vec::new()),
            Err(_) => out.lines().for_each(|l| note.take(l)),
        },
        _ => {}
    }
    err.lines().for_each(|l| note.take(l));
    let named = || err.lines().any(|l| NAMED.iter().any(|n| l.contains(n)));
    if let Some(bin) = bin.filter(|_| done && !note.warns && !note.not_compared) {
        if has_key_cards(bin, verb, args, &out, &err) && !named() {
            // V7: the policy holds the keys, and a line says that a card names none.
            // No line at all: every card names the wallet. A line that is not known
            // here may say the opposite.
            if note.lines.iter().any(|l| l.contains("names no wallet")) {
                note.not_compared = true;
            } else if note.lines.is_empty() && has_every_key(bin, verb, stdout, &err) {
                note.lines.push(EVERY_KEY.to_string());
            } else {
                note.not_compared(SILENT);
            }
        }
    }
    if note.warns {
        // The warning asks for two addresses, and stderr names them.
        let shown = err.lines().filter(|l| l.contains(ADDRESS));
        note.lines.extend(shown.map(String::from));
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
