//! Secret-handling modals + zeroize sweep (SPEC §9 + §10 + Phase 7).
//!
//! `SECRET_NODE_TYPES` and `SECRET_SLOT_SUBKEYS` are re-exported from
//! `mnemonic_toolkit::secret_taxonomy` (v0.14.0+). The toolkit owns
//! the single source of truth via per-variant parity tests on its
//! private `NodeType::is_secret_bearing()` /
//! `SlotSubkey::is_secret_bearing()` predicates; the GUI consumes the
//! canonical taxonomy as a library import. See toolkit FOLLOWUPS entry
//! `secret-taxonomy-public-api-promotion` for the full architectural
//! rationale.
//!
//! Prior to v0.4.0 the GUI's `build.rs` (now deleted) scraped the
//! toolkit's private source via `syn::parse_file`. That codegen path
//! emitted empty `&[]` arrays under `cargo install --git` (cargo's
//! sandbox has no adjacent toolkit checkout), silently disabling
//! `persistence::redact_for_persistence` and leaking BIP-39 phrases to
//! `~/.config/mnemonic-gui/state.json` in plaintext (HIGH-severity bug
//! in v0.3.0..v0.3.2; tactically patched in v0.3.3 with a committed
//! fallback in build.rs; structurally retired here).
//!
//! ### Belt-and-suspenders (one-cycle overlap, v0.4.0 only)
//!
//! Per the architect's recommendation in the toolkit FOLLOWUP, this
//! release retains the v0.3.3 `CANONICAL_FALLBACK_*` snapshot AND
//! adds a compile-time assertion that the snapshot equals the
//! toolkit-imported constants. This catches a supply-chain class of
//! regression where the GUI's pinned toolkit tag could (in principle)
//! resolve to a build with empty / unexpected `SECRET_*` arrays. The
//! snapshot will be removed in v0.5.0 once the new contract has been
//! exercised through one release cycle.
//!
//! Modal copy texts are pinned byte-exact per SPEC §9.

pub use mnemonic_toolkit::secret_taxonomy::{
    SECRET_NODE_TYPES, SECRET_NODE_TYPES_ARGV, SECRET_SLOT_SUBKEYS,
};

/// One-cycle belt-and-suspenders snapshot. Removed in v0.5.0.
mod v0_3_canonical_fallback {
    /// Snapshot of `SECRET_NODE_TYPES` as it shipped in mnemonic-gui
    /// v0.3.3 (committed fallback in the now-deleted `build.rs`).
    /// Asserted byte-equal to the toolkit-imported `SECRET_NODE_TYPES`
    /// at compile time below.
    pub const SECRET_NODE_TYPES: &[&str] = &[
        "phrase",
        "entropy",
        "xprv",
        "wif",
        "ms1",
        "bip38",
        "electrum-phrase",
        // v0.16.2 (toolkit v0.31.6): `seedqr` added as a NodeType (decodes
        // to a BIP-39 phrase; secret-bearing). Closes the supply-chain
        // drift fired by the toolkit pin bump v0.31.3 → v0.31.6.
        "seedqr",
    ];

    /// Snapshot of `SECRET_SLOT_SUBKEYS`. Maintained in lockstep with
    /// toolkit pin bumps that change the secret-class set.
    /// History:
    /// - v0.3.3 baseline: `["phrase", "entropy", "xprv", "wif"]`
    /// - v0.16.1 (toolkit v0.31.3): `seedqr` added (new SlotSubkey
    ///   variant; secret-bearing because it decodes to a BIP-39 phrase).
    /// - v0.22.0 (toolkit v0.41.0): `ms1` added (new SlotSubkey variant;
    ///   secret-bearing — a raw BIP-93 codex32 secret decoded inline to
    ///   entropy). Lockstep with toolkit `--slot @N.ms1=`. The
    ///   compile-time drift guard below stays consistent only once the
    ///   `mnemonic-toolkit` Cargo.toml pin is bumped to >= v0.41.0.
    pub const SECRET_SLOT_SUBKEYS: &[&str] =
        &["phrase", "seedqr", "entropy", "ms1", "xprv", "wif"];
}

// Compile-time supply-chain guard: the v0.3.3 snapshot must equal the
// toolkit-imported constants. If a future GUI Cargo.toml tag bump
// resolves to a toolkit release with different SECRET_* arrays, this
// `const _: () = assert!(...)` block fails to compile and the maintainer
// must explicitly acknowledge the change (drift gate). To drop the
// belt-and-suspenders in v0.5.0, delete `v0_3_canonical_fallback` mod
// and these two assertions.
const _: () = assert!(
    secret_slice_eq(
        SECRET_NODE_TYPES,
        v0_3_canonical_fallback::SECRET_NODE_TYPES,
    ),
    "supply-chain drift: mnemonic_toolkit::secret_taxonomy::SECRET_NODE_TYPES \
     diverged from the v0.3.3 committed snapshot. Either update \
     v0_3_canonical_fallback::SECRET_NODE_TYPES to match the new toolkit \
     pin (and document the change in CHANGELOG), or revert the toolkit \
     dep tag bump.",
);
const _: () = assert!(
    secret_slice_eq(
        SECRET_SLOT_SUBKEYS,
        v0_3_canonical_fallback::SECRET_SLOT_SUBKEYS,
    ),
    "supply-chain drift: mnemonic_toolkit::secret_taxonomy::SECRET_SLOT_SUBKEYS \
     diverged from the v0.3.3 committed snapshot. Either update \
     v0_3_canonical_fallback::SECRET_SLOT_SUBKEYS to match the new toolkit \
     pin (and document the change in CHANGELOG), or revert the toolkit \
     dep tag bump.",
);

/// Const-compatible `&[&str]` equality. Stable Rust does not implement
/// `==` for slices in `const` context; this is the standard workaround.
const fn secret_slice_eq(a: &[&str], b: &[&str]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if !const_str_eq(a[i], b[i]) {
            return false;
        }
        i += 1;
    }
    true
}

const fn const_str_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

use zeroize::Zeroize;

use crate::form::slot_model::SlotSubkey;
use crate::schema::{FlagSchema, SubcommandSchema};

/// Hard-coded flag names with no upstream is-secret accessor (SPEC §10
/// R1 I-4 fold). The GUI hand-maintains these; the schema_mirror gate
/// keeps the `NodeType` / `SlotSubkey` sets aligned with upstream.
pub const SECRET_FLAG_NAMES: &[&str] = &[
    "--passphrase",
    "--bip38-passphrase",
    "--passphrase-stdin",
];

/// The passphrase-class flags: the only secret fields that stay masked on
/// screen (design/FIX_seed_visible.md R2/R4). Every other secret field is a
/// seed field and shows what the holder types.
pub const PASSPHRASE_FLAG_NAMES: &[&str] =
    &["--passphrase", "--bip38-passphrase", "--decrypt-password"];

/// True iff `flag` is a passphrase-class field (masked, with the reveal eye).
pub fn flag_is_passphrase(flag: &FlagSchema) -> bool {
    PASSPHRASE_FLAG_NAMES.contains(&flag.name)
}

/// True iff `flag` is secret-bearing in v0.1. Checks both
/// `FlagSchema.secret` and the hand-maintained `SECRET_FLAG_NAMES` set.
pub fn flag_is_secret(flag: &FlagSchema) -> bool {
    flag.secret || SECRET_FLAG_NAMES.contains(&flag.name)
}

/// True iff `subkey` is in the toolkit-imported secret-class set
/// (`mnemonic_toolkit::secret_taxonomy::SECRET_SLOT_SUBKEYS`).
pub fn slot_subkey_is_secret(subkey: SlotSubkey) -> bool {
    SECRET_SLOT_SUBKEYS.contains(&subkey.as_str())
}

/// True iff `node` (e.g. `"phrase"`, `"xpub"`) is in the NARROW secret-class
/// set (`SECRET_NODE_TYPES`). Kept for any persistence-narrow semantics; the
/// argv/redaction surfaces use [`node_type_is_argv_secret`] (the wider set).
pub fn node_type_is_secret(node: &str) -> bool {
    SECRET_NODE_TYPES.contains(&node)
}

/// True iff `node` is in the WIDER argv/redaction secret set
/// (`SECRET_NODE_TYPES_ARGV` = narrow + `minikey`). cycle-3 H3: use for
/// argv-mask / run-confirm / persistence-redact / paste-warn. The toolkit ships
/// the two sets as INTENTIONALLY distinct (`minikey`, a Casascius mini private
/// key, is argv-secret but is omitted from the narrow persistence-historical
/// set); two named predicates keep each call site self-documenting about which
/// semantic it wants and prevent a "simplify back to one set" re-narrowing.
pub fn node_type_is_argv_secret(node: &str) -> bool {
    SECRET_NODE_TYPES_ARGV.contains(&node)
}

/// True iff a plain-Text value has the shape `<node>=<value>` with an
/// argv-secret node ([`node_type_is_argv_secret`]), WHATEVER the value is
/// (DESIGN §A4.1). This is the node-only SOURCE classifier: `restore --from
/// ms1=<card>` is `FlagKind::Text`, `secret: false`, and is a secret source by
/// content. What the value MEANS — `-` or `@env:VAR` name a channel, and the
/// GUI resolves or refuses them — is C1's business (`form::channels`), not
/// this classifier's; `ms1=-` is a source that C1 refuses. Used by the argv
/// mask, [`should_confirm_run`] and `persistence::redact_for_persistence`;
/// the Text widget no longer masks it (FIX seed-visible R1). Node matching is exact, as the toolkit's
/// is (`MS1=` is refused upstream as an unknown node).
pub fn text_value_is_secret_source(value: &str) -> bool {
    crate::form::channels::text_value_names_secret_node(value).is_some()
}

/// DESIGN §B2–B4 (`*`): PUBLIC key/descriptor fields where a pasted private
/// descriptor or key (`xprv…`, WIF) is masked on screen and never persisted,
/// by content — the way Phase 1a treats `restore --from ms1=…`. The CLI
/// itself refuses the value (md: "public keys must be …", exit 2; toolkit
/// xpub-search: intake refusal, exit 2), but by then it would have shown and
/// persisted. Keyed `"<cli> <subcommand argv tokens>"` × field
/// (`positional:<name>` for a positional); [`field_masks_private_key_content`]
/// also accepts the schema name (`mnemonic xpub-search-address-of-seed`).
pub const PRIVATE_KEY_CONTENT_FIELDS: &[(&str, &str)] = &[
    ("md shape-key", "--descriptor"),
    ("md descriptor", "--key"),
    ("md decompose", "positional:descriptors"),
    ("mnemonic xpub-search address-of-seed", "--descriptor"),
    ("mnemonic xpub-search address-of-seed", "--cosigner"),
    // Final review M2: free-text fields of the form that take no private
    // key (an address, a path template, an md1 template).
    ("mnemonic xpub-search address-of-seed", "--target-address"),
    ("mnemonic xpub-search address-of-seed", "--add-path"),
    ("mnemonic xpub-search address-of-seed", "--descriptor-from"),
    ("mnemonic xpub-search account-of-descriptor", "--descriptor"),
    ("mnemonic xpub-search address-of-xpub", "--xpub"),
    ("mnemonic xpub-search path-of-xpub", "--target-xpub"),
    ("mnemonic xpub-search passphrase-of-xpub", "--target-xpub"),
];

/// True iff `field` of `"<cli> <subcommand>"` is one of
/// [`PRIVATE_KEY_CONTENT_FIELDS`]. `base` may name the subcommand by its argv
/// tokens (`mnemonic xpub-search address-of-seed`, as the argv assembler
/// does) or by its schema name (`mnemonic xpub-search-address-of-seed`, as
/// the widgets do).
pub fn field_masks_private_key_content(base: &str, field: &str) -> bool {
    let canonical = canonical_form(base);
    PRIVATE_KEY_CONTENT_FIELDS
        .iter()
        .any(|(b, f)| *b == canonical && *f == field)
}

/// `"<cli> <subcommand>"` with the subcommand as its argv tokens, whichever
/// spelling `base` uses (see [`field_masks_private_key_content`]).
fn canonical_form(base: &str) -> String {
    match base.split_once(' ') {
        Some((cli, sub)) => {
            let mut s = cli.to_string();
            for t in crate::form::invocation::subcommand_tokens(sub) {
                s.push(' ');
                s.push_str(t);
            }
            s
        }
        None => base.to_string(),
    }
}

/// A Text field whose value is `<kind>=<value>` (journey 2026-12-23 c1). The
/// GUI cannot know what a value without a kind is, so it is a secret: see
/// [`public_text_refusal`].
pub struct KindValueField {
    /// `"<cli> <subcommand argv tokens>"`.
    pub form: &'static str,
    pub flag: &'static str,
    /// The PUBLIC kinds the tool takes here (measured on the pinned toolkit).
    pub public: &'static [&'static str],
    /// The sentence that asks for the kind; it names only kinds the field takes.
    pub ask: &'static str,
}

const ASK_SEED: &str =
    "Write what this is in front of the value: phrase= for seed words, ms1= for a seed card.";

/// Every `<kind>=<value>` Text field. `word-card --from` (a bare mk1/md1 card)
/// and `mt encode --from` (a wallet label) take no kind.
pub const KIND_VALUE_FIELDS: &[KindValueField] = &[
    KindValueField { form: "mnemonic restore", flag: "--from", public: &[], ask: ASK_SEED },
    KindValueField { form: "mnemonic verify-bundle", flag: "--from", public: &[], ask: ASK_SEED },
    KindValueField { form: "mnemonic verify-nonce", flag: "--from", public: &[], ask: ASK_SEED },
    KindValueField {
        form: "mnemonic addresses",
        flag: "--from",
        public: &["xpub"],
        ask: "Write what this is in front of the value: phrase= for seed words, xpub= for an \
              account key.",
    },
    KindValueField {
        form: "mnemonic xpub-search account-of-descriptor",
        flag: "--descriptor-from",
        public: &["md1", "literal", "bip388"],
        ask: "Write what this is in front of the value: md1= for a descriptor card, literal= for \
              a descriptor.",
    },
    KindValueField {
        form: "mnemonic xpub-search address-of-seed",
        flag: "--descriptor-from",
        public: &["md1"],
        ask: "Write what this is in front of the value: md1= for a descriptor card.",
    },
];

impl KindValueField {
    /// Does `value` name a public kind this field takes (spaces around the
    /// kind and letter case ignored)?
    fn names_public_kind(&self, value: &str) -> bool {
        value.split_once('=').is_some_and(|(label, _)| {
            self.public.iter().any(|k| label.trim().eq_ignore_ascii_case(k))
        })
    }

    /// Neither a secret kind (its private route) nor a public one.
    fn is_unnamed(&self, value: &str) -> bool {
        !value.is_empty() && !text_value_is_secret_source(value) && !self.names_public_kind(value)
    }
}

/// Why a value typed into a PUBLIC text field is treated as a secret. Such a
/// value is masked in every command display, refuses Run and both Copy
/// buttons, and is never saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublicTextRefusal {
    /// A `<kind>=<value>` field without a kind it takes; the sentence asks for it.
    Unnamed(&'static str),
    /// A public node label over a value that is not that node.
    InvalidNode,
    /// Seed words.
    SeedWords,
    /// An xprv, a WIF or an ms1 card.
    PrivateKey,
}

/// Judge `value`, typed into the public Text field `flag` of `form`
/// (`"<cli> <subcommand>"`, either spelling). `None`: public, empty, or a
/// named secret (`phrase=…`, which has its private route).
pub fn public_text_refusal(form: &str, flag: &str, value: &str) -> Option<PublicTextRefusal> {
    if value.is_empty() || text_value_is_secret_source(value) {
        return None;
    }
    let canonical = canonical_form(form);
    if canonical.starts_with("mnemonic ") && flag == "--from" && text_public_node_value_invalid(value) {
        return Some(PublicTextRefusal::InvalidNode);
    }
    if let Some(f) = KIND_VALUE_FIELDS.iter().find(|f| f.form == canonical && f.flag == flag) {
        if f.is_unnamed(value) {
            return Some(PublicTextRefusal::Unnamed(f.ask));
        }
        let rest = value.split_once('=').map_or("", |(_, r)| r);
        if holds_seed_word_run(rest) {
            return Some(PublicTextRefusal::SeedWords);
        }
        if text_holds_private_key(rest) {
            return Some(PublicTextRefusal::PrivateKey);
        }
    }
    if bare_seed_words(value) {
        return Some(PublicTextRefusal::SeedWords);
    }
    let base64 = matches!(flag, "--ciphertext" | "--signature");
    holds_whole_private_key(value, !base64).then_some(PublicTextRefusal::PrivateKey)
}

/// [`public_text_refusal`] for a public positional.
pub fn public_positional_refusal(value: &str) -> Option<PublicTextRefusal> {
    if bare_seed_words(value) {
        Some(PublicTextRefusal::SeedWords)
    } else {
        holds_whole_private_key(value, true).then_some(PublicTextRefusal::PrivateKey)
    }
}

/// [`public_text_refusal`] for a Path field: only a value that is itself a
/// secret. A path that merely contains `ms1` (`cards/ms1-backup.txt`) is a path.
pub fn path_refusal(value: &str) -> Option<PublicTextRefusal> {
    let t = value.trim();
    if t.contains(['/', '\\', '.']) {
        return None;
    }
    public_positional_refusal(t)
}

/// Should the draft drop the Text `value` of `flag`? `key` is the form key
/// `"<cli>:<subcommand>"`. With an unknown key a kind-value flag is judged by
/// every field of that name: it stays only where at least one takes it.
pub fn draft_text_is_secret(key: &str, flag: &str, value: &str) -> bool {
    if text_value_is_secret_source(value) {
        return true;
    }
    let form = key.replacen(':', " ", 1);
    // A wallet label has no spaces; anything else there is judged as a node.
    if form == "mt encode"
        && flag == "--from"
        && value.contains(char::is_whitespace)
        && text_public_node_value_invalid(value)
    {
        return true;
    }
    let known = KIND_VALUE_FIELDS.iter().any(|f| f.form == canonical_form(&form) && f.flag == flag);
    let takes_no_kind = matches!(form.as_str(), "mt encode" | "mnemonic word-card");
    let mut same_flag = KIND_VALUE_FIELDS.iter().filter(|f| f.flag == flag).peekable();
    if !known && !takes_no_kind && same_flag.peek().is_some() {
        return same_flag.all(|f| public_text_refusal(f.form, flag, value).is_some());
    }
    public_text_refusal(&form, flag, value).is_some()
}

/// Shortest xprv or ms1 word that counts as one in a field no kind guards
/// (`--wallet-name "ms1 backup"` is a label).
const WHOLE_KEY_MIN: usize = 20;

/// A word that is an xprv, an ms1 card or (when `wif`) a WIF, not just a start of one.
fn holds_whole_private_key(value: &str, wif: bool) -> bool {
    value.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        (w.len() >= WHOLE_KEY_MIN
            && (crate::form::tree_model::is_xprv_like(w)
                || w.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ms1"))))
            || (wif && word_holds_wif_shape(w))
    })
}

/// Three or more seed words in a row, in one language: no value of a public
/// kind holds that, so it is a phrase, whole or in part.
fn holds_seed_word_run(value: &str) -> bool {
    let words: Vec<&str> = value.split_whitespace().collect();
    words.windows(3).any(all_seed_words)
}

/// True iff `value` holds private-key or seed material by SHAPE (never by
/// checksum: a mistyped key is still a key, and the toolkit refuses it as
/// one — `address_of_seed.rs` `private_key_re`). Per word (split on
/// everything that is not ASCII alphanumeric: `(`, `,`, `=`, `[`, `]`, `/`,
/// …), any of:
/// - xprv-like by the tree form's classifier (`tree_model::is_xprv_like`:
///   `?prv` at the word's start);
/// - an `ms1` card (any case; the seed's entropy, final review I2);
/// - a WIF by shape ([`word_holds_wif_shape`]).
pub fn text_holds_private_key(value: &str) -> bool {
    value.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        crate::form::tree_model::is_xprv_like(w)
            || w.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ms1"))
            || word_holds_wif_shape(w)
    })
}

/// Shortest base58 run that counts as a WIF being typed: one longer than
/// the longest legacy address (35, P2SH testnet). A full WIF is 51
/// (uncompressed) or 52 (compressed) characters.
const WIF_SHAPE_MIN: usize = 36;

/// True iff the alphanumeric `word` holds a base58 run (bounded by the
/// non-base58 `0`, `O`, `I`, `l`, as the toolkit's pattern is) that starts
/// with a WIF's first character (`5`, `K`, `L` mainnet; `9`, `c` testnet)
/// and is at least [`WIF_SHAPE_MIN`] long — a full WIF with any checksum,
/// one being typed, or two glued. Legacy addresses start `1`/`3`/`m`/`n`/`2`
/// and stop at 35; extended keys start with a letter outside the set. Two
/// word kinds are skipped because their `0`/`l` split can leave such a run:
/// a bech32/bech32m string (addresses, md1/mk1 cards; single case, data part
/// in the bech32 charset) and raw hex (pubkeys). A WIF is neither (it is
/// mixed-case base58, and `I`, `O`, `b`, `i`, `o` are outside both sets).
pub fn word_holds_wif_shape(word: &str) -> bool {
    if word.len() < WIF_SHAPE_MIN
        || is_bech32_shaped(word)
        || word.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return false;
    }
    word.split(|c: char| !is_base58_char(c)).any(|run| {
        run.len() >= WIF_SHAPE_MIN && matches!(run.as_bytes()[0], b'5' | b'K' | b'L' | b'9' | b'c')
    })
}

fn is_base58_char(c: char) -> bool {
    c.is_ascii_alphanumeric() && !matches!(c, '0' | 'O' | 'I' | 'l')
}

/// BIP-173 shape only (no checksum): one case throughout, a non-empty HRP
/// before the last `1`, and a data part in the bech32 charset.
fn is_bech32_shaped(word: &str) -> bool {
    const CHARSET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let lower = word.bytes().all(|b| !b.is_ascii_uppercase());
    let upper = word.bytes().all(|b| !b.is_ascii_lowercase());
    if !(lower || upper) {
        return false;
    }
    match word.rfind('1') {
        Some(i) if i > 0 => word[i + 1..]
            .chars()
            .all(|c| CHARSET.contains(c.to_ascii_lowercase())),
        _ => false,
    }
}

/// SLIP-0132 version prefixes the toolkit's `convert --from xpub=` accepts
/// beside the BIP-32 `xpub` / `tpub` (toolkit `slip0132::normalize_xpub_prefix`:
/// ypub Ypub zpub Zpub map to xpub, upub Upub vpub Vpub map to tpub).
const SLIP0132_TO_XPUB: [[u8; 4]; 4] =
    [[0x04, 0x9D, 0x7C, 0xB2], [0x02, 0x95, 0xB4, 0x3F], [0x04, 0xB2, 0x47, 0x46], [0x02, 0xAA, 0x7E, 0xD3]];
const SLIP0132_TO_TPUB: [[u8; 4]; 4] =
    [[0x04, 0x4A, 0x52, 0x62], [0x02, 0x42, 0x89, 0xEF], [0x04, 0x5F, 0x1C, 0xF6], [0x02, 0x57, 0x54, 0x83]];

/// An extended public key as the toolkit reads one: BIP-32 `xpub` / `tpub`,
/// or a SLIP-0132 prefix variant (swapped to the neutral prefix first).
fn parses_as_extended_public_key(value: &str) -> bool {
    if value.parse::<bitcoin::bip32::Xpub>().is_ok() {
        return true;
    }
    let Ok(mut raw) = bitcoin::base58::decode_check(value).map(zeroize::Zeroizing::new) else {
        return false;
    };
    if raw.len() != 78 {
        return false;
    }
    let prefix: [u8; 4] = [raw[0], raw[1], raw[2], raw[3]];
    let neutral = if SLIP0132_TO_XPUB.contains(&prefix) {
        [0x04, 0x88, 0xB2, 0x1E]
    } else if SLIP0132_TO_TPUB.contains(&prefix) {
        [0x04, 0x35, 0x87, 0xCF]
    } else {
        return false;
    };
    raw[0..4].copy_from_slice(&neutral);
    let swapped = zeroize::Zeroizing::new(bitcoin::base58::encode_check(&raw));
    swapped.parse::<bitcoin::bip32::Xpub>().is_ok()
}

/// codex-gui-conv-persist: does a node-labelled value parse as the PUBLIC node
/// type its label names? An older editor kept the typed text when the holder
/// changed the node selector, so a private phrase could sit under a public
/// label. A value that does not parse is never saved, never put on argv and
/// never shown in the Copy preview. An argv-secret node is never public.
pub fn public_composite_value(node: &str, value: &str) -> bool {
    if SECRET_NODE_TYPES_ARGV.contains(&node) {
        return false;
    }
    if value.is_empty() {
        return true;
    }
    match node {
        "xpub" => parses_as_extended_public_key(value),
        "fingerprint" => value.parse::<bitcoin::bip32::Fingerprint>().is_ok(),
        "path" => value.parse::<bitcoin::bip32::DerivationPath>().is_ok(),
        "address" => value
            .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
            .is_ok(),
        "mk1" => {
            // Same cleaning as the toolkit's convert: strip the `-` and `,`
            // grouping marks; whitespace separates chunks.
            let cleaned = zeroize::Zeroizing::new(value.replace(['-', ','], ""));
            mk_codec::decode(&cleaned.split_whitespace().collect::<Vec<_>>()).is_ok()
        }
        // Not a conversion node type at all: the mr/mt/me tabs' seat rows use the
        // seat number as the "node" and hold a path or a public value, never
        // a node-labelled secret. `public_node_vocabulary_covers_every_schema_node`
        // pins that every named node in a schema is a secret node or one of the
        // five above.
        _ => true,
    }
}

/// A plain-Text `<node>=<value>` (`restore --from xpub=...`) whose node is one of
/// the five judged public nodes and whose value does not parse as that node:
/// the plain-text twin of [`public_composite_value`] (a phrase typed under a
/// public label is not saved and does not run). An `@env:NAME` reference (the
/// toolkit reads the variable itself) passes when `NAME` is a plain variable
/// name; a value with surrounding spaces does not (the toolkit refuses it too).
pub fn text_public_node_value_invalid(s: &str) -> bool {
    let Some((label, value)) = s.split_once('=') else {
        return false;
    };
    // Recognize a mistyped public label only to refuse it. Do not silently
    // change the node chosen by the holder or the value sent to the CLI.
    ["xpub", "fingerprint", "path", "mk1", "address"].into_iter().any(|node| {
        let matches = label.chars().filter(|c| !c.is_whitespace())
            .map(|c| c.to_ascii_lowercase()).eq(node.chars());
        matches && (label != node || !(is_env_reference(value) || public_composite_value(node, value)))
    })
}

/// Guard a bare paste into a public Text field, including a phrase with a
/// mistaken checksum. Never derive, validate or log a seed. This does not
/// attempt to recognize prose containing a phrase or an incomplete entry.
pub(crate) fn bare_seed_words(value: &str) -> bool {
    let words: Vec<&str> = value.split_whitespace().take(25).collect();
    (12..=24).contains(&words.len()) && all_seed_words(&words)
}

/// Every word is in one BIP-39 word list (any language, any letter case).
fn all_seed_words(words: &[&str]) -> bool {
    use unicode_normalization::UnicodeNormalization;
    bip39::Language::ALL.iter().any(|lang| {
        words.iter().all(|word| {
            let normalized = zeroize::Zeroizing::new(
                word.chars().flat_map(char::to_lowercase).nfkd().collect::<String>(),
            );
            lang.find_word(&normalized).is_some()
        })
    })
}

/// `@env:NAME` with a plain variable name (`[A-Za-z_][A-Za-z0-9_]*`): a pointer,
/// never the value, so it carries no secret text.
fn is_env_reference(v: &str) -> bool {
    v.strip_prefix("@env:").is_some_and(|name| {
        let mut c = name.chars();
        c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_')
            && c.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    })
}

/// The shared tail of both paste-warn texts.
macro_rules! paste_warn_tail {
    () => {
        "\
macOS and Windows now suppress OS screenshot APIs (App Switcher / Task View) for
this window. Linux remains unmitigated; see FOLLOWUPS
`gui-os-snapshot-secret-occlusion`.

The GUI holds the primary secret buffer in `Zeroizing<Vec<u8>>`, zeroed on drop.
Transient `String` copies used for argv assembly are also wrapped in `Zeroizing`
per call. egui's undo ring is cleared every frame for secret fields; the cleared
`String` snapshots are dropped, not zeroed, a second-tier allocator residue
documented in FOLLOWUPS `gui-secret-buffer-allocator-residue`."
    };
}

/// Paste-warn modal copy text (SPEC §9 — one-shot per session, per
/// secret-class flag) for an OS outside the channel policy's
/// `private_channels_on` (macOS, Windows): Run does not send a secret there
/// (codex-gui-child-argv-env, policy P1/P3; DESIGN §A6), so the text says the
/// value is not sent anywhere and names B1's remedy. Pick the text with
/// [`paste_warn_modal_text`].
pub const PASTE_WARN_MODAL_TEXT: &str = concat!(
    "\
You are pasting potentially secret material (BIP-39 phrase, entropy hex, WIF, xprv,
ms1 share, BIP-38 ciphertext, or Electrum native seed).

On this system Run does not send this value to the binary: secret input over a
private channel is Linux-only in this release. Use a file flag such as --in, or
the CLI directly. ",
    paste_warn_tail!()
);

/// G4 (bug hunt 2026-11-25): the paste-warn text on the PRIVATE-channel path
/// (an OS in `private_channels_on`, e.g. Linux), where Run sends a secret
/// over stdin, a pipe or (as a fallback) the child's own environment and never
/// on argv (a plan that cannot is refused, DESIGN §A8). Same tail as
/// [`PASTE_WARN_MODAL_TEXT`].
pub const PASTE_WARN_MODAL_TEXT_PRIVATE: &str = concat!(
    "\
You are pasting potentially secret material (BIP-39 phrase, entropy hex, WIF, xprv,
ms1 share, BIP-38 ciphertext, or Electrum native seed).

On this OS the GUI sends the value you pasted to the binary over a private
channel (stdin, a pipe or, as a fallback, an environment variable of the child
only), not as a command-line argument, so it is not shown in process tables. ",
    paste_warn_tail!()
);


/// The paste-warn text for `os` (`channels::current_os()`): the private-path
/// text on an OS in the channel policy's `private_channels_on`, else the
/// no-Run text — the same test the planner and the run-confirm dialog use.
pub fn paste_warn_modal_text(os: &str) -> &'static str {
    if crate::form::channels::policy()
        .private_channels_on
        .iter()
        .any(|o| o == os)
    {
        PASTE_WARN_MODAL_TEXT_PRIVATE
    } else {
        PASTE_WARN_MODAL_TEXT
    }
}

/// Run-confirm modal prefix for a run that holds secret-bearing input but
/// sends no secret on a private channel (a private key typed into a public
/// field is refused outright since P1, so this is the confirm for secret-class
/// flags whose value the planner does not own; DESIGN §A6). The full command
/// preview follows in body rendering at the call site.
pub const RUN_CONFIRM_MODAL_PREFIX: &str = "\
This invocation passes secret-bearing arguments to ";

/// Run-confirm modal prefix for the PRIVATE-channel path (DESIGN §A7, Q1):
/// the dialog stays, and its first sentence says the secrets go privately.
pub const RUN_CONFIRM_PRIVATE_PREFIX: &str = "\
This invocation sends these secrets privately to ";

/// Minimum paste length that triggers the paste-warn modal (SPEC §9).
pub const PASTE_WARN_THRESHOLD: usize = 8;

/// Decide whether a paste-event into the given flag's widget should
/// trigger the paste-warn modal: paste length ≥ threshold AND the flag
/// is in the secret class.
pub fn should_warn_on_paste(flag: &FlagSchema, paste_len: usize) -> bool {
    flag_is_secret(flag) && paste_len >= PASTE_WARN_THRESHOLD
}

/// Decide whether a Run-button click should trigger the run-confirm
/// modal: any secret-class flag in the subcommand has a non-empty value.
pub fn should_confirm_run(
    subcommand: &SubcommandSchema,
    state: &crate::schema::FormState,
) -> bool {
    // Check flag-level secrets via the FlagSchema flag (or hand-coded set).
    for flag in subcommand.flags {
        if flag_is_secret(flag) && state.has_value(flag.name) {
            return true;
        }
    }
    // Check slot-level secrets via SECRET_SLOT_SUBKEYS.
    for row in &state.slots.rows {
        if !row.value.is_empty() && slot_subkey_is_secret(row.subkey) {
            return true;
        }
    }
    // v0.34.0 (audit I5): check secret POSITIONALS — their rows live in
    // secret_widgets under the "positional:<name>" reserved key.
    for pos in subcommand.positional_args {
        if pos.secret {
            if let Some(rows) = state.secret_widgets.get(&format!("positional:{}", pos.name)) {
                if rows.iter().any(|w| !w.is_empty()) {
                    return true;
                }
            }
        }
    }
    // Check NodeValueComposite values — secrecy is node-dependent. cycle-3 H3:
    // route through the WIDE set so a `--from minikey=…` confirms.
    for (_, v) in &state.values {
        if let crate::schema::FlagValue::NodeValueComposite { node, value } = v {
            if !value.is_empty() && node_type_is_argv_secret(node) {
                return true;
            }
        }
        // A plain Text value whose secrecy is node-dependent
        // (`restore --from ms1=<card>`).
        if let crate::schema::FlagValue::Text(s) = v {
            if text_value_is_secret_source(s) {
                return true;
            }
        }
    }
    false
}

/// Best-effort zero-on-drop wrapper for secret-bearing String buffers.
/// `Zeroize` overwrites the bytes with 0; the heap allocator may still
/// hold residue (v0.2 deferred per FOLLOWUPS
/// `gui-secret-buffer-allocator-residue`).
#[derive(Default)]
pub struct SecretBuffer(pub String);

impl std::fmt::Debug for SecretBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretBuffer").finish_non_exhaustive()
    }
}

impl SecretBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_text(s: &str) -> Self {
        Self(s.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Zeroize for SecretBuffer {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl Drop for SecretBuffer {
    fn drop(&mut self) {
        self.zeroize();
    }
}

/// App-exit sweep — call from main.rs / app shutdown. Walks the form
/// state and zeroes every secret-class buffer. Best-effort caveat per
/// SPEC §9 (allocator residue + OS snapshots unaffected; deferred to v0.2).
pub fn zeroize_form_state(state: &mut crate::schema::FormState) {
    for (_, v) in &mut state.values {
        match v {
            crate::schema::FlagValue::Text(s)
            | crate::schema::FlagValue::Dropdown(s)
            | crate::schema::FlagValue::Path(s) => {
                s.zeroize();
            }
            crate::schema::FlagValue::NodeValueComposite { value, .. } => {
                value.zeroize();
            }
            _ => {}
        }
    }
    for row in &mut state.slots.rows {
        row.value.zeroize();
    }
    for pos in &mut state.positionals {
        pos.zeroize();
    }
    // v0.2 Phase B.1: sweep SecretLineEdit buffers. Each widget owns a
    // `Zeroizing<Vec<u8>>` (zeroed on Drop), but the explicit zeroize()
    // call here drops the bytes ahead of the BTreeMap's own Drop pass,
    // ensuring the secret memory is overwritten as early as possible on
    // app shutdown.
    //
    // v0.31.1 (SPEC §4, R0-r1 I1): per-row sweep — the map value is now
    // `Vec<SecretLineEdit>` (one widget per repeating-secret row), so the
    // sweep flattens over every row of every flag.
    for widget in state.secret_widgets.values_mut().flatten() {
        widget.zeroize();
    }
    // M9 (cycle-11a): scrub the node-tree builder's in-RAM key material.
    // `TreeNode.key`/`.keys[i]` accept xprv/WIF/raw-hex private keys; the
    // recursive `zeroize_keys` walks `children` and leaves the public `hex`
    // digest untouched (parity with the on-disk redactor). Brings
    // `state.tree` to the same in-RAM scrub parity as values/slots/
    // positionals/secret_widgets above.
    if let Some(tree) = state.tree.as_mut() {
        tree.root.zeroize_keys();
    }
}

/// cycle-15 Lane G (slugs `gui-last-run-result-argv-stdout-not-zeroized` +
/// `gui-pending-confirm-argv-not-zeroized`): scrub the app-level run holders.
///
/// `last_run` (`RunResult`) and `pending_confirm_argv` (`PendingConfirm`) sit
/// OUTSIDE `FormState`, so the `zeroize_form_state` exit sweep — which iterates
/// only `form_state.values_mut()` — never reaches them. `on_exit` calls this
/// in the SAME post-save block (D3) for early RAM overwrite at shutdown. Both
/// holders impl `Zeroize + Drop`, so `.take()`ing each `Option` drops the taken
/// value → its `Drop` scrubs the secret bytes; we `drop()` the taken value
/// explicitly (the drop IS the scrub). Neither holder is serialized (no
/// `Serialize` on `RunResult`/`PendingConfirm`) so order vs the state.json save
/// is moot.
pub fn scrub_app_run_holders(
    last_run: &mut Option<crate::runner::RunResult>,
    pending: &mut Option<crate::runner::PendingConfirm>,
) {
    // `.take()` → the taken value drops here → its `Drop` impl zeroizes.
    drop(last_run.take());
    drop(pending.take());
}

/// v0.31.1 (SPEC §3): the union of every flag NAME declared `secret: true`
/// in ANY of the 4 CLI schemas, plus the hand-maintained
/// [`SECRET_FLAG_NAMES`]. Extracted from the schema STRUCTS' `secret`
/// FIELD (never a text grep — R0-r3 m-NEW2: comment lines in mnemonic.rs
/// contain the literal `secret: true`).
///
/// Consumed by `persistence::redact_for_persistence` as a belt-and-
/// suspenders NAME-level net: any `state.values` entry under a
/// secret-anywhere name is dropped at persist. This is NOT a guarantee
/// that secrets never enter `values` — it is a name net. Deliberate side
/// effects (SPEC §3):
/// - the 6 Boolean `secret: true` `*-stdin` toggles join the union, so
///   their persisted checkbox state resets across restarts (accepted —
///   the `--passphrase-stdin` precedent; a stale-persisted stdin toggle
///   is itself a foot-gun);
/// - the cross-CLI name collisions `--phrase` (3 mnemonic xpub-search
///   `secret: false` sites) and `--ms1` (`ms repair`, `secret: false`)
///   silently stop persisting — accepted and WELCOMED: both were live
///   plaintext-persistence leaks of master-secret material (FOLLOWUPs
///   `xpub-search-inline-phrase-not-secret-classified` +
///   `ms-repair-ms1-not-secret-classified` track the underlying
///   mis-classifications).
pub fn schema_secret_flag_names() -> &'static std::collections::BTreeSet<&'static str> {
    static NAMES: std::sync::OnceLock<std::collections::BTreeSet<&'static str>> =
        std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        let mut names: std::collections::BTreeSet<&'static str> =
            SECRET_FLAG_NAMES.iter().copied().collect();
        for schema in [
            &crate::schema::mnemonic::SCHEMA,
            &crate::schema::md::SCHEMA,
            &crate::schema::ms::SCHEMA,
            &crate::schema::mk::SCHEMA,
            &crate::schema::mr::SCHEMA,
            &crate::schema::mt::SCHEMA,
            &crate::schema::me::SCHEMA,
        ] {
            for sub in schema.subcommands {
                for flag in sub.flags {
                    if flag.secret {
                        names.insert(flag.name);
                    }
                }
            }
        }
        names
    })
}
