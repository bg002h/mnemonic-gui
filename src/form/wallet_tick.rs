//! A tick that lets another wallet's keys through holds for the cards and keys
//! that stood on the form when it was given. When one of them changes, the box
//! goes off and the line under it says so.
//!
//! Only consents on the question "do these keys belong together" are kept here.
//! The others (a path, a lock, a passphrase as typed) stay as set for the session.

use std::collections::hash_map::RandomState;
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hash, Hasher};

use crate::form::invocation::{
    assemble_argv_with_secret_mask, is_never_saved_flag, ACCEPT_TIE_MISMATCH, PASSPHRASE_EXACT, UNTIED,
};
use crate::schema::{FlagKind, FormState, Schema, SeatValue, SubcommandSchema};

const ON_THE_WALLET: [&str; 4] = [
    UNTIED,
    ACCEPT_TIE_MISMATCH,
    // mnemonic restore: goes on when a recorded value is another wallet's.
    "--allow-mismatch",
    // mr: seeds that nothing on the card confirms.
    "--accept-unconfirmed-seeds",
];

/// Fields that only say how, or how much of, the answer is written. One that is
/// missing here costs a tick; one that should not be here would keep it.
const HOW_IT_IS_WRITTEN: [&str; 10] = [
    "--json",
    "--out",
    "--format",
    "--emit",
    "--count",
    "--index",
    "--chain",
    "--change",
    "--group-size",
    "--separator",
];

pub const WENT_OFF: &str = "This box went off: a field that decides the wallet changed after you ticked it. Tick it again only if it holds for what the form says now.";

/// Is this box such a consent? `mk verify --untied` is a question, and gives
/// nothing up.
fn is_on_the_wallet(cli: &str, sub: &str, flag: &str) -> bool {
    ON_THE_WALLET.contains(&flag) && (cli, sub) != ("mk", "verify")
}

/// What became of the ticks of every form in this session. Never saved.
#[derive(Default)]
pub struct WalletTicks {
    /// Keyed for this session only, so that a number says nothing of a seed.
    keys: RandomState,
    /// By form and flag: the number of what the tick was given for, or `None`
    /// for a box that went off.
    of: BTreeMap<(String, &'static str), Option<u64>>,
}

impl WalletTicks {
    /// Take off every tick that was given for something else. Called on each
    /// frame after the fields, before the command is read from them. True when the form must be drawn again.
    pub fn check(
        &mut self,
        form: &str,
        sch: &Schema,
        sub: &SubcommandSchema,
        state: &mut FormState,
    ) -> bool {
        let mut changed = false;
        for flag in sub.flags {
            if !is_on_the_wallet(sch.cli_name, sub.name, flag.name) {
                continue;
            }
            let key = (form.to_string(), flag.name);
            if !state.has_value(flag.name) {
                // Taken off by hand: nothing to say. One that went off keeps its line.
                if self.of.get(&key).is_some_and(Option::is_some) {
                    self.of.remove(&key);
                }
                continue;
            }
            let now = self.number(sch, sub, state);
            match self.of.get(&key) {
                Some(Some(then)) if *then != now => {
                    state.values.retain(|(k, _)| k != flag.name);
                    self.of.insert(key, None);
                    changed = true;
                }
                Some(Some(_)) => {}
                // Ticked in this frame, or again: then the line is still drawn.
                before => {
                    changed |= before.is_some();
                    self.of.insert(key, Some(now));
                }
            }
        }
        changed
    }

    /// The line for a box that went off and was not ticked again.
    pub fn line(&self, form: &str, flag: &'static str) -> Option<&'static str> {
        let of = self.of.get(&(form.to_string(), flag))?;
        of.is_none().then_some(WENT_OFF)
    }

    /// A number for all that the command says of the wallet, the files it reads
    /// included.
    fn number(&self, sch: &Schema, sub: &SubcommandSchema, state: &FormState) -> u64 {
        let (argv, _) = assemble_argv_with_secret_mask(sch, sub, state);
        let argv: Vec<zeroize::Zeroizing<String>> =
            argv.into_iter().map(zeroize::Zeroizing::new).collect();
        let mut hasher = self.keys.build_hasher();
        let mut tokens = argv.iter().map(|t| t.as_str());
        while let Some(token) = tokens.next() {
            let name = token.split('=').next().unwrap_or(token);
            let Some(flag) = sub.flags.iter().find(|f| f.name == name) else {
                token.hash(&mut hasher);
                continue;
            };
            let value = match flag.kind {
                FlagKind::Boolean => None,
                _ if token.len() > name.len() => Some(&token[name.len() + 1..]),
                _ => tokens.next(),
            };
            // On recovery the same text or file can select a different
            // wallet when spaces are kept. The exact box stays set for the
            // session, but changing it cancels approval of the previous wallet.
            let changes_passphrase = name == PASSPHRASE_EXACT
                && matches!((sch.cli_name, sub.name), ("mnemonic", "restore") | ("mr", _));
            if HOW_IT_IS_WRITTEN.contains(&name)
                || (!changes_passphrase && is_never_saved_flag(sch.cli_name, sub.name, name))
            {
                continue;
            }
            (name, value).hash(&mut hasher);
            let path = value.and_then(|v| match flag.kind {
                FlagKind::Path { .. } => Some(v),
                // `N=PATH`: mr's passphrase file of a seed.
                FlagKind::SeatRow(SeatValue::Path) => v.split_once('=').map(|(_, p)| p),
                // An md1 card, or a file that holds one.
                _ if name == "--verify-against" => Some(v),
                _ => None,
            });
            if let Some(path) = path {
                let file = std::fs::metadata(path).ok();
                file.map(|m| (m.len(), m.modified().ok(), which(&m)))
                    .hash(&mut hasher);
            }
        }
        hasher.finish()
    }
}

/// What tells a file from another one of the same length and time, which a copy can
/// have: where it is stored, and when that last changed.
#[cfg(unix)]
fn which(m: &std::fs::Metadata) -> impl Hash {
    use std::os::unix::fs::MetadataExt;
    (m.dev(), m.ino(), m.ctime(), m.ctime_nsec())
}

#[cfg(not(unix))]
fn which(m: &std::fs::Metadata) -> impl Hash {
    m.created().ok()
}
