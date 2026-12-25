//! What the public values of each text field look like (journey 2026-12-23 c1).
//!
//! A field whose values have a form takes that form only, and everything else
//! in it is treated as a secret; no list of secrets is needed there. The forms
//! are wide on purpose: a mistyped xpub or card still reaches the tool, which
//! names the fault. Only the [`ValueForm::Free`] fields rest on the shapes
//! that `secrets::secret_shape` looks for.
//!
//! `tests/journey_c1_one_judge.rs` walks every field of the schemas: one
//! without a row here turns it red.

use crate::secrets::{
    all_seed_words, is_env_reference, is_hex_of, is_public_descriptor, is_public_key_text,
    is_public_policy, KeyRule,
};

/// The form of a field's public values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueForm {
    /// Any text or a file path: nothing to accept by.
    Free,
    /// One word of a public word card (each has its own value).
    Word,
    /// The words of one public word card plate. They come from the seed word
    /// lists, so a count that a phrase has is refused by `secret_shape`.
    PlateWords,
    /// `<kind>=<value>` and slot rows, which `secrets` judges by the kind.
    ByKind,
    /// Card strings with one of these prefixes, grouped or not.
    Cards(&'static [&'static str]),
    /// Extended or hex public keys, `[fp/path]key`, `@N=key`, or mk1 cards.
    Keys,
    /// A public key as bare hex of any kind, an npub, or [`ValueForm::Keys`].
    HexKey,
    /// Up to 64 hex digits, after an optional `@N=`.
    Hex,
    Address,
    /// A descriptor, a template or a BIP-388 policy.
    Descriptor,
    /// A policy or miniscript, whose keys may be short names.
    Expression,
    DerivationPath,
    Base64,
    /// Short words and numbers in the tool's own grammar (`2of3,older=9`).
    Terms,
}

/// The form of `field` (a flag, or `<name>` for a positional) of `form`
/// (`"<cli> <subcommand argv tokens>"`); `None` for a field without a row.
pub fn value_form(form: &str, field: &str) -> Option<ValueForm> {
    use ValueForm::*;
    const MK1: ValueForm = Cards(&["mk1"]);
    const MD1: ValueForm = Cards(&["md1"]);
    const MR1: ValueForm = Cards(&["mr1"]);
    let cli = form.split(' ').next().unwrap_or("");
    Some(match (form, field) {
        // Labels, messages and file paths.
        ("mt encode", "--from" | "--to" | "--to-label" | "--separator")
        | ("mnemonic verify-message", "--message")
        | ("mnemonic export-wallet", "--wallet-name")
        | ("mnemonic verify-nonce", "--psbt" | "--signed-tx" | "--unsigned-psbt")
        | ("ms gen-man", "--out")
        | ("mr verify", "--seat-lines")
        | ("md descriptor", "--verify-against")
        | ("me sysw show", "<file>")
        | ("me seal", "--plaintext") => Free,

        ("mnemonic word-card", "--from") => Cards(&["mk1", "md1"]),
        ("mnemonic word-card", "<words>") => Word,
        ("mnemonic word-card", "--decode-plate") => PlateWords,
        ("mnemonic addresses" | "mnemonic restore" | "mnemonic verify-bundle" | "mnemonic verify-nonce", "--from")
        | (_, "--descriptor-from" | "--slot") => ByKind,

        (_, "<md1-strings>" | "<phrases>" | "<strings>" | "--from-md1" | "--md1") => MD1,
        (_, "<mk1-strings>" | "--from-mk1" | "--mk1") => MK1,
        (_, "<mr1>" | "<mr1 strings>" | "--card" | "--sibling") => MR1,
        ("mr verify", "--against") => MD1,

        ("mnemonic nostr", "--pubkey") | ("md compile" | "md encode", "--unspendable-key") => HexKey,
        ("md address" | "md descriptor" | "md encode" | "md verify", "--key")
        | ("mnemonic build-descriptor", "--key" | "--recovery-key" | "--final-key")
        | (_, "--keys" | "--cosigner" | "--xpub" | "--target-xpub" | "--expect-xpub") => Keys,

        (
            _,
            "--fingerprint" | "--expect-fingerprint" | "--origin-fingerprint" | "--policy-id-stub"
            | "--chunk-set-id" | "--expect-wallet-id" | "--hash",
        ) => Hex,

        (_, "<address>" | "--address" | "--search-address" | "--target-address") => Address,
        ("mnemonic compare-cost", "--descriptor" | "--miniscript")
        | (_, "<expr>" | "--from-policy") => Expression,
        ("md encode", "<template>") | (_, "<descriptors>" | "--descriptor" | "--template") => Descriptor,
        // The old name of `--spend-path`, in drafts of earlier versions.
        ("md compose", "--path") => Terms,
        (_, "--path" | "--origin" | "--origin-path" | "--add-path") => DerivationPath,
        (_, "--ciphertext" | "--signature") => Base64,

        (
            _,
            "--allow-search-time" | "--account" | "--address-type" | "--child" | "--count" | "--destroyed"
            | "--digest" | "--electrum-language" | "--epochs" | "--expect" | "--feerate" | "--group"
            | "--grown" | "--held" | "--import" | "--index" | "--input-value" | "--kits-updated" | "--lead"
            | "--min-lead" | "--next" | "--range" | "--root-letters" | "--scheme" | "--script-type" | "--seat"
            | "--seat-check" | "--select-descriptor" | "--set-id" | "--spend-path" | "--timestamp"
            | "--xpub-prefix",
        ) => Terms,
        (_, "<name>" | "<template|mr1>" | "<mr1 strings and ITEMs>") if cli == "mr" => Terms,
        _ => return None,
    })
}

impl ValueForm {
    /// Does `value` have this form? `-` and `@env:NAME` point at a value.
    pub fn holds(self, value: &str) -> bool {
        let v = value.trim();
        if v.is_empty() || v == "-" || is_env_reference(v) {
            return true;
        }
        let keys = |hex: bool| {
            v.split_whitespace().all(|w| {
                let w = after_index(w);
                is_public_key_text(w, KeyRule { any_hex: hex, checked: false }) || is_cards(w, &["mk1"])
            })
        };
        match self {
            ValueForm::Free | ValueForm::ByKind => true,
            ValueForm::Word => v.len() <= 12 && v.bytes().all(|b| b.is_ascii_alphabetic()),
            ValueForm::PlateWords => all_seed_words(&v.split_whitespace().collect::<Vec<_>>()),
            ValueForm::Cards(prefixes) => is_cards(v, prefixes),
            ValueForm::Keys => keys(false) || is_cards(after_index(v), &["mk1"]),
            ValueForm::HexKey => {
                keys(true) || is_cards(v, &["npub1"]) || is_cards(after_index(v), &["mk1"])
            }
            ValueForm::Hex => {
                let h = after_index(v);
                let h = h.strip_prefix("0x").unwrap_or(h);
                h.len() <= 64 && h.bytes().all(|b| b.is_ascii_hexdigit())
            }
            ValueForm::Address => {
                let lower = v.to_ascii_lowercase();
                v.bytes().all(|b| b.is_ascii_alphanumeric())
                    && ((v.len() <= 40 && v.starts_with(['1', '2', '3', 'm', 'n']))
                        || (v.len() <= 100 && ["bc1", "tb1", "bcrt1"].iter().any(|p| lower.starts_with(p))))
            }
            ValueForm::Descriptor => is_public_descriptor(v, false, false) || is_public_policy(v),
            ValueForm::Expression => is_public_descriptor(v, false, true),
            ValueForm::DerivationPath => is_path(after_index(v)),
            // One run, or the lines of a long one; `=` only fills its end.
            ValueForm::Base64 => {
                let lines: Vec<&str> = v.trim_end_matches('=').split_whitespace().collect();
                let (last, full) = lines.split_last().unwrap_or((&"", &[]));
                full.iter().all(|l| l.len() >= 60)
                    && full.iter().chain([last]).all(|l| {
                        l.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/_-".contains(&b))
                    })
            }
            ValueForm::Terms => is_terms(v),
        }
    }
}

/// `@N=` in front of a value names a slot.
fn after_index(v: &str) -> &str {
    v.strip_prefix('@')
        .and_then(|r| r.split_once('='))
        .filter(|(n, _)| (1..=3).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
        .map_or(v, |(_, rest)| rest)
}

/// One or more card strings by shape (a mistyped card stays a card, and the
/// tool names the fault), grouped or not.
pub(crate) fn is_cards(s: &str, prefixes: &[&str]) -> bool {
    const BECH32: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let mut begun = false;
    s.split(|c: char| c.is_whitespace() || matches!(c, '-' | ',')).filter(|w| !w.is_empty()).all(|w| {
        let w = zeroize::Zeroizing::new(w.to_ascii_lowercase());
        if prefixes.iter().any(|p| w.starts_with(p)) {
            begun = true;
            return w.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '?' | '_' | '*'));
        }
        // A group of a card, not a word (`legal` is all card letters too).
        begun
            && !all_seed_words(&[w.as_str()])
            && (w.chars().all(|c| BECH32.contains(c))
                || (w.chars().any(|c| c.is_ascii_digit() || matches!(c, '?' | '_' | '*'))
                    && w.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '?' | '_' | '*'))))
    }) && begun
}

/// A derivation path or a template of one, a named path (`bip84`) or `0xNN`.
fn is_path(v: &str) -> bool {
    let lower = v.to_ascii_lowercase();
    if let Some(n) = lower.strip_prefix("bip").or_else(|| lower.strip_prefix("0x")) {
        return n.len() <= 8 && n.bytes().all(|b| b.is_ascii_hexdigit());
    }
    lower.trim_start_matches('/').split('/').enumerate().all(|(i, step)| {
        let step = step.strip_suffix(['\'', 'h']).unwrap_or(step);
        (i == 0 && step == "m")
            || matches!(step, "account" | "{account}" | "*" | "**" | "<0;1>")
            || ((1..=10).contains(&step.len()) && step.bytes().all(|b| b.is_ascii_digit()))
    })
}

fn is_terms(v: &str) -> bool {
    if is_cards(v, &["mr1", "mk1", "md1"]) {
        return true;
    }
    let long_hex = ["sha256=", "hash256=", "ripemd160=", "hash160=", "sc:"].iter().any(|l| v.contains(l));
    // A value of terms is no sentence: at most two words side by side.
    let sentence = |part: &str| {
        part.split_whitespace().filter(|w| w.len() > 2 && w.chars().all(char::is_alphabetic)).count() > 2
    };
    if v.split([',', ';']).any(sentence) {
        return false;
    }
    let mut seed_words = 0;
    v.split(|c: char| c.is_whitespace() || ",:;=/()".contains(c)).all(|part| {
        seed_words += usize::from(part.len() > 2 && all_seed_words(&[part]));
        let short = part.len() <= 24
            && part.chars().all(|c| c.is_ascii_alphanumeric() || "-._#<>@+*'[]".contains(c));
        seed_words < 4
            && (short
                || (long_hex && is_hex_of(part, &[32, 40, 64]))
                // `mr` prints a seat check in groups of four.
                || (v.contains("sc:")
                    && part.split('-').all(|g| g.len() == 4)
                    && is_hex_of(&part.replace('-', ""), &[32]))
                || is_cards(part, &["mr1", "mk1", "md1"]))
    })
}
