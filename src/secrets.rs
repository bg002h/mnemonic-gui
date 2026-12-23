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

/// Why a value typed into a PUBLIC field is treated as a secret. Such a value
/// is masked in every command display, refuses Run and both Copy buttons, and
/// is never saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublicTextRefusal {
    /// A `<kind>=<value>` field without a kind it takes; the sentence asks for it.
    Unnamed(&'static str),
    /// A public node label over a value that is not that node.
    InvalidNode,
    /// Seed words.
    SeedWords,
    /// An xprv, a WIF, a BIP-38 string, an nsec or an ms1 card.
    PrivateKey,
    /// A long hex number: entropy or a raw private key.
    RawHex,
    /// A transaction (hex, a PSBT or an mt1 string): the mt and me tabs take
    /// one as a secret, for whoever has it can send it.
    Transaction,
}

/// The answer to "is this value proven public for this field?".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Public,
    /// `phrase=…` and the like: a secret that names itself. Run sends it over
    /// a private route or refuses it.
    NamedSecret,
    /// Not proven public: no Run, no Copy.
    Refused(PublicTextRefusal),
}

impl Standing {
    pub fn is_public(self) -> bool {
        self == Standing::Public
    }

    pub fn refusal(self) -> Option<PublicTextRefusal> {
        match self {
            Standing::Refused(r) => Some(r),
            _ => None,
        }
    }

    fn of(r: Option<PublicTextRefusal>) -> Self {
        r.map_or(Standing::Public, Standing::Refused)
    }
}

/// THE judge of a flag value outside the secret fields (journey 2026-12-23
/// c1). Run, the preview, the argv echo, both Copy buttons, the draft that is
/// saved and the draft that is loaded all ask here, so they cannot differ; a
/// slot row and a positional have [`judge_slot`] and [`judge_positional`].
///
/// `form` is `"<cli> <subcommand>"`, either spelling, or empty when the caller
/// has no form (a kind-value flag then stays public only where at least one
/// field of that name takes the value).
pub fn judge_flag(form: &str, flag: &str, value: &crate::schema::FlagValue) -> Standing {
    use crate::schema::{FlagValue, TaggedOrIndexedValue};
    match value {
        FlagValue::Text(s) => judge_text(form, flag, s),
        FlagValue::Path(s) => Standing::of(path_refusal(s)),
        // Lists offer no such value; a hand-edited draft could hold one.
        FlagValue::Dropdown(s) | FlagValue::TaggedOrIndexed(TaggedOrIndexedValue::Tag(s)) => {
            Standing::of(labelled_secret(s).or_else(|| secret_shape(s, Shape::ANY)))
        }
        FlagValue::NodeValueComposite { node, value } => {
            if node_type_is_argv_secret(node) {
                Standing::NamedSecret
            } else if public_composite_value(node, value) {
                Standing::Public
            } else if is_seat_number(node) {
                Standing::Refused(path_refusal(value).unwrap_or(PublicTextRefusal::InvalidNode))
            } else {
                Standing::Refused(PublicTextRefusal::InvalidNode)
            }
        }
        _ => Standing::Public,
    }
}

/// [`judge_flag`] for the public positional `name` of `form`.
pub fn judge_positional(form: &str, name: &str, value: &str) -> Standing {
    Standing::of(labelled_secret(value).or_else(|| secret_shape(value, Shape::ANY)).or_else(|| {
        (field_masks_private_key_content(form, &format!("positional:{name}"))
            && text_holds_private_key(value))
        .then_some(PublicTextRefusal::PrivateKey)
    }))
}

/// [`judge_flag`] for a slot row.
pub fn judge_slot(row: &crate::form::slot_model::SlotRow) -> Standing {
    if row.subkey.is_secret_bearing() {
        Standing::NamedSecret
    } else if row.valid_public_value() {
        Standing::Public
    } else {
        Standing::Refused(PublicTextRefusal::InvalidNode)
    }
}

/// The Text fields whose own values are long hex, by the tools' own help: a
/// digest, an x-only key, a wallet id. Only the bare-hex check is off there.
const HEX_VALUE_FIELDS: &[(&str, &str)] = &[
    ("mnemonic build-descriptor", "--hash"),
    ("mnemonic nostr", "--pubkey"),
    ("mnemonic restore", "--expect-wallet-id"),
    ("mnemonic verify-bundle", "--expect-wallet-id"),
    ("md compile", "--unspendable-key"),
    ("md encode", "--unspendable-key"),
    ("mt encode", "--from"),
    ("mt encode", "--to"),
];

fn judge_text(form: &str, flag: &str, value: &str) -> Standing {
    use PublicTextRefusal as R;
    if value.is_empty() {
        return Standing::Public;
    }
    if text_value_is_secret_source(value) {
        return Standing::NamedSecret;
    }
    let canonical = canonical_form(form);
    let takes_no_kind = matches!(canonical.as_str(), "mt encode" | "mnemonic word-card");
    // A wallet id for `mt encode` has no spaces; anything else there is judged as a node.
    let judged_as_node = if canonical == "mt encode" {
        value.contains(char::is_whitespace)
    } else {
        canonical.starts_with("mnemonic ")
    };
    if flag == "--from" && judged_as_node && text_public_node_value_invalid(value) {
        return Standing::Refused(R::InvalidNode);
    }
    if let Some(f) = KIND_VALUE_FIELDS.iter().find(|f| f.form == canonical && f.flag == flag) {
        if f.is_unnamed(value) {
            return Standing::Refused(R::Unnamed(f.ask));
        }
        let (kind, rest) = value.split_once('=').unwrap_or(("", value));
        if let Some(r) = public_kind_refusal(kind, rest) {
            return Standing::Refused(r);
        }
    } else if !takes_no_kind && !canonical.contains(' ') {
        // No form known: public if some field of this name takes it.
        let mut same_flag = KIND_VALUE_FIELDS.iter().filter(|f| f.flag == flag).peekable();
        if same_flag.peek().is_some() {
            let first = same_flag.clone().next().map(|f| judge_text(f.form, flag, value));
            return if same_flag.any(|f| judge_text(f.form, flag, value).is_public()) {
                Standing::Public
            } else {
                first.unwrap_or(Standing::Public)
            };
        }
    }
    let shape = Shape {
        // Base64 text can hold a run that looks like base58.
        base58: !matches!(flag, "--ciphertext" | "--signature"),
        hex: !HEX_VALUE_FIELDS.contains(&(canonical.as_str(), flag)),
    };
    if let Some(r) = secret_shape(value, shape) {
        return Standing::Refused(r);
    }
    if field_masks_private_key_content(&canonical, flag) && text_holds_private_key(value) {
        return Standing::Refused(R::PrivateKey);
    }
    Standing::Public
}

/// A public kind proves nothing by its name (`md1=<seed words>`): `rest` must
/// be what the kind says. `-` and `@env:NAME` point at a value and hold none.
fn public_kind_refusal(kind: &str, rest: &str) -> Option<PublicTextRefusal> {
    if rest == "-" || is_env_reference(rest) {
        return None;
    }
    if holds_seed_word_run(rest) {
        return Some(PublicTextRefusal::SeedWords);
    }
    if text_holds_private_key(rest) {
        return Some(PublicTextRefusal::PrivateKey);
    }
    if let Some(r) = secret_shape(rest, Shape::ANY) {
        return Some(r);
    }
    let holds = match kind.trim().to_ascii_lowercase().as_str() {
        "md1" => is_md1_cards(rest),
        "literal" => is_public_descriptor(rest),
        "bip388" => is_public_policy(rest),
        node => public_composite_value(node, rest),
    };
    (!holds).then_some(PublicTextRefusal::InvalidNode)
}

/// One or more md1 strings by shape (a mistyped card stays a card, and the
/// tool names the fault), grouped or not.
fn is_md1_cards(s: &str) -> bool {
    let mut cards = 0;
    let shaped = s.split_whitespace().all(|w| {
        let w = zeroize::Zeroizing::new(w.replace(['-', ','], "").to_ascii_lowercase());
        let data = match w.strip_prefix("md1") {
            Some(d) => {
                cards += 1;
                d
            }
            // A group of a card, not a word (`legal` is all card letters too).
            None if all_seed_words(&[w.as_str()]) => return false,
            None => w.as_str(),
        };
        cards > 0 && data.chars().all(|c| BECH32_CHARSET.contains(c))
    });
    shaped && cards > 0
}

/// Script and miniscript names, as a descriptor spells them.
const DESCRIPTOR_NAMES: &[&str] = &[
    "pkh", "wpkh", "sh", "wsh", "tr", "rawtr", "combo", "multi", "sortedmulti", "multi_a",
    "sortedmulti_a", "pk", "pk_k", "pk_h", "older", "after", "sha256", "hash256", "ripemd160",
    "hash160", "andor", "and_v", "and_b", "and_n", "or_b", "or_c", "or_d", "or_i", "thresh",
    "musig", "addr",
];

/// The structure of a descriptor with public keys only: known names, balanced
/// brackets, and every argument a number, a digest where one belongs, an
/// address in `addr()`, or a public key.
fn is_public_descriptor(s: &str) -> bool {
    let s = s.trim();
    let body = match s.rsplit_once('#') {
        Some((b, sum)) if sum.len() == 8 && sum.chars().all(|c| c.is_ascii_alphanumeric()) => b,
        Some(_) => return false,
        None => s,
    };
    if !body.ends_with(')') {
        return false;
    }
    let mut stack: Vec<&str> = Vec::new();
    let mut from = 0;
    for (i, c) in body.char_indices() {
        if !matches!(c, '(' | ')' | '{' | '}' | ',') {
            continue;
        }
        let word = body[from..i].trim();
        from = i + 1;
        if c == '(' {
            let name = match word.split_once(':') {
                Some((wrap, n)) if !wrap.is_empty() && wrap.chars().all(|c| "asctdvjnlu".contains(c)) => n,
                Some(_) => return false,
                None => word,
            };
            if !DESCRIPTOR_NAMES.contains(&name) {
                return false;
            }
            stack.push(name);
            continue;
        }
        let Some(parent) = stack.last().copied() else {
            return false;
        };
        let in_taproot = stack.iter().any(|n| matches!(*n, "tr" | "rawtr"));
        if !word.is_empty() && !is_descriptor_argument(parent, word, in_taproot) {
            return false;
        }
        match c {
            '{' if word.is_empty() => stack.push("{"),
            '{' => return false,
            '}' if parent == "{" => {
                stack.pop();
            }
            ')' if parent != "{" => {
                stack.pop();
            }
            ',' => {}
            _ => return false,
        }
    }
    stack.is_empty() && body[from..].is_empty()
}

fn is_hex_of(s: &str, lens: &[usize]) -> bool {
    lens.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_descriptor_argument(parent: &str, word: &str, in_taproot: bool) -> bool {
    match parent {
        "sha256" | "hash256" => is_hex_of(word, &[64]),
        "ripemd160" | "hash160" => is_hex_of(word, &[40]),
        "addr" => word
            .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
            .is_ok(),
        _ => {
            (word.len() <= 10 && word.bytes().all(|b| b.is_ascii_digit())) || is_public_key_text(word, in_taproot)
        }
    }
}

/// `[fingerprint/path]` before a key (or after `@N`), then the rest.
fn split_origin(s: &str) -> Option<&str> {
    let Some(inner) = s.strip_prefix('[') else {
        return Some(s);
    };
    let (origin, rest) = inner.split_once(']')?;
    let (fp, path) = origin.split_once('/').unwrap_or((origin, ""));
    (is_hex_of(fp, &[8]) && path.chars().all(|c| c.is_ascii_digit() || "/hH'".contains(c))).then_some(rest)
}

/// A key as a descriptor writes it: an optional origin, then an extended
/// public key, `@N` or a hex public key, then an optional derivation. 64 hex
/// digits are a key only inside `tr()`/`rawtr()` (`in_taproot`), and only when
/// they are a point: anywhere else they may be a private key.
fn is_public_key_text(s: &str, in_taproot: bool) -> bool {
    let Some(rest) = split_origin(s.trim()) else {
        return false;
    };
    let placeholder = rest.strip_prefix('@').map(|r| {
        let digits = r.bytes().take_while(u8::is_ascii_digit).count();
        (digits, &r[digits..])
    });
    let (is_key, tail) = match placeholder {
        Some((digits, after)) => match split_origin(after) {
            Some(tail) => ((1..=3).contains(&digits), tail),
            None => return false,
        },
        None => {
            let at = rest.find('/').unwrap_or(rest.len());
            let key = &rest[..at];
            let hex = (is_hex_of(key, &[66, 130]) && key.parse::<bitcoin::PublicKey>().is_ok())
                || (in_taproot
                    && is_hex_of(key, &[64])
                    && key.parse::<bitcoin::XOnlyPublicKey>().is_ok());
            (hex || parses_as_extended_public_key(key), &rest[at..])
        }
    };
    is_key
        && (tail.is_empty() || tail.starts_with('/'))
        && tail.chars().all(|c| c.is_ascii_digit() || "/*<>;hH'".contains(c))
}

/// A BIP-388 policy JSON: a public template, public keys, and nothing beside
/// them that has the shape of a secret.
fn is_public_policy(s: &str) -> bool {
    let Ok(serde_json::Value::Object(o)) = serde_json::from_str::<serde_json::Value>(s) else {
        return false;
    };
    let template = o
        .get("description_template")
        .and_then(|v| v.as_str())
        .is_some_and(is_public_descriptor);
    let keys = o.get("keys_info").and_then(|v| v.as_array()).is_some_and(|ks| {
        ks.iter().all(|k| k.as_str().is_some_and(|k| is_public_key_text(k, false)))
    });
    template
        && keys
        && o.iter().all(|(k, v)| {
            matches!(k.as_str(), "description_template" | "keys_info")
                || (secret_shape(k, Shape::ANY).is_none()
                    && match v {
                        serde_json::Value::String(t) => {
                            labelled_secret(t).or_else(|| secret_shape(t, Shape::ANY)).is_none()
                        }
                        serde_json::Value::Array(_) | serde_json::Value::Object(_) => false,
                        _ => true,
                    })
        })
}

/// `phrase=…`, `ms1=…` in a field that takes no kind.
fn labelled_secret(value: &str) -> Option<PublicTextRefusal> {
    let (node, _) = crate::form::channels::text_value_names_secret_node(value)?;
    Some(match node {
        "phrase" | "electrum-phrase" | "seedqr" => PublicTextRefusal::SeedWords,
        _ => PublicTextRefusal::PrivateKey,
    })
}

/// Which shapes [`secret_shape`] looks for beside seed words and cards.
#[derive(Clone, Copy)]
struct Shape {
    /// A WIF or a BIP-38 string anywhere in the value (else only as the whole value).
    base58: bool,
    /// A bare hex number of 32 digits or more.
    hex: bool,
}

impl Shape {
    const ANY: Shape = Shape { base58: true, hex: true };
}

/// Does `value`, or what follows its first `=`, have the shape of a secret?
fn secret_shape(value: &str, shape: Shape) -> Option<PublicTextRefusal> {
    let (label, rest) = value.split_once('=').map_or(("", None), |(l, r)| (l, Some(r)));
    let words = |s: &str| bare_seed_words(s) || is_slip39_share(s);
    if words(value) || rest.is_some_and(words) {
        return Some(PublicTextRefusal::SeedWords);
    }
    if holds_transaction(value) {
        return Some(PublicTextRefusal::Transaction);
    }
    if holds_whole_private_key(value, shape.base58) || is_checked_private_key(value.trim()) {
        return Some(PublicTextRefusal::PrivateKey);
    }
    // `sha256=<hex>` (md compose) names a digest.
    let digest = ["sha256", "hash256", "hash160", "ripemd160"].iter().any(|h| label.ends_with(h));
    (shape.hex && (is_bare_hex(value) || (!digest && rest.is_some_and(is_bare_hex))))
        .then_some(PublicTextRefusal::RawHex)
}

/// [`secret_shape`] as a yes or no, for a value that was dropped from a draft.
pub fn text_has_secret_shape(value: &str) -> bool {
    secret_shape(value, Shape::ANY).is_some()
}

/// Does `value` begin with one of the five public node names and a `=`?
pub fn names_public_node(value: &str) -> bool {
    value.split_once('=').is_some_and(|(l, _)| {
        ["xpub", "fingerprint", "path", "mk1", "address"].iter().any(|n| l.trim().eq_ignore_ascii_case(n))
    })
}

/// 32 to 128 hex digits, spaced or not, with or without `0x`: entropy, a raw
/// key or the digits of a SeedQR.
fn is_bare_hex(s: &str) -> bool {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let digits = s.chars().filter(|c| !c.is_whitespace()).count();
    (32..=128).contains(&digits) && s.chars().all(|c| c.is_whitespace() || c.is_ascii_hexdigit())
}

/// A SLIP-39 share: 20 words or more, all of that list (which shares most of
/// its words with no BIP-39 list).
fn is_slip39_share(value: &str) -> bool {
    let words: Vec<&str> = value.split_whitespace().take(60).collect();
    (20..60).contains(&words.len())
        && words.iter().all(|w| {
            let w = zeroize::Zeroizing::new(w.to_lowercase());
            mnemonic_toolkit::slip39::wordlist::word_to_index(&w).is_some()
        })
}

/// An mt1 string (grouped or not), a base64 PSBT, or more hex digits than any
/// key or seed has.
fn holds_transaction(value: &str) -> bool {
    let last = value.rsplit('=').find(|p| !p.trim().is_empty()).unwrap_or(value);
    let digits = last.chars().filter(|c| !c.is_whitespace()).count();
    is_card_shaped(&ungrouped(last), "mt1")
        || value.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| is_card_shaped(w, "mt1"))
        || value
            .split(|c: char| c.is_whitespace() || c == ':')
            .any(|w| w.len() >= WHOLE_KEY_MIN && w.starts_with("cHNidP"))
        || (digits > 128
            && last.rsplit(':').next().is_some_and(|h| {
                h.chars().all(|c| c.is_whitespace() || c.is_ascii_hexdigit())
            }))
}

/// A card typed in groups, put together again.
fn ungrouped(s: &str) -> zeroize::Zeroizing<String> {
    zeroize::Zeroizing::new(
        s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '-' | ',')).collect::<String>(),
    )
}

/// The whole value is a WIF or a BIP-38 string, checksum and all.
fn is_checked_private_key(s: &str) -> bool {
    s.parse::<bitcoin::PrivateKey>().is_ok()
        || (s.starts_with("6P")
            && bitcoin::base58::decode_check(s)
                .map(zeroize::Zeroizing::new)
                .is_ok_and(|raw| raw.len() == 39))
}

/// [`secret_shape`] for a path. A name that only starts like a card
/// (`cards/ms1-backup.txt`) is a name, and a file may be named by a digest; a
/// folder or file named by a whole card, key or phrase is refused.
fn path_refusal(value: &str) -> Option<PublicTextRefusal> {
    let t = value.trim();
    if let Some(r) = labelled_secret(t) {
        return Some(r);
    }
    if !t.contains(['/', '\\', '.']) {
        return secret_shape(t, Shape::ANY);
    }
    t.split(['/', '\\', '.'])
        .find_map(|part| secret_shape(part, Shape { base58: true, hex: false }))
}

/// Shortest xprv or ms1 word that counts as one in a field no kind guards
/// (`--wallet-name "ms1 backup"` is a label).
const WHOLE_KEY_MIN: usize = 20;

/// `prefix` and then only bech32 data characters (a mistyped card is a card).
fn is_card_shaped(word: &str, prefix: &str) -> bool {
    word.len() >= WHOLE_KEY_MIN
        && word.get(..prefix.len()).is_some_and(|p| p.eq_ignore_ascii_case(prefix))
        && word[prefix.len()..]
            .chars()
            .all(|c| BECH32_CHARSET.contains(c.to_ascii_lowercase()))
}

/// A word that is an xprv, an ms1 card, an nsec or (when `base58`) a WIF or a
/// BIP-38 string, not just a start of one; or an ms1 card in groups, as
/// `ms encode` prints it.
fn holds_whole_private_key(value: &str, base58: bool) -> bool {
    let last = value.rsplit('=').next().unwrap_or(value);
    if is_card_shaped(&ungrouped(last), "ms1") {
        return true;
    }
    value.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        (w.len() >= WHOLE_KEY_MIN
            && (crate::form::tree_model::is_xprv_like(w)
                || w.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ms1"))))
            || is_card_shaped(w, "nsec1")
            || word_is_minikey(w)
            || (base58 && (word_holds_wif_shape(w) || word_is_bip38_shaped(w)))
    })
}

/// A Casascius mini private key, by the toolkit's own rule: 22, 26 or 30
/// base58 characters from an `S`, whose SHA-256 with a `?` appended begins
/// with a zero byte.
fn word_is_minikey(word: &str) -> bool {
    use bitcoin::hashes::{sha256, Hash};
    if !matches!(word.len(), 22 | 26 | 30) || !word.starts_with('S') || !word.chars().all(is_base58_char) {
        return false;
    }
    let text = zeroize::Zeroizing::new(format!("{word}?"));
    sha256::Hash::hash(text.as_bytes()).as_byte_array()[0] == 0
}

/// `6P…`: a BIP-38 string (58 characters), or most of one.
fn word_is_bip38_shaped(word: &str) -> bool {
    word.len() >= WIF_SHAPE_MIN && word.starts_with("6P") && word.chars().all(is_base58_char)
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
/// - a WIF by shape ([`word_holds_wif_shape`]);
/// - a BIP-38 string, an nsec or a minikey (the last by its own check).
pub fn text_holds_private_key(value: &str) -> bool {
    value.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        crate::form::tree_model::is_xprv_like(w)
            || w.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ms1"))
            || word_holds_wif_shape(w)
            || word_is_bip38_shaped(w)
            || is_card_shaped(w, "nsec1")
            || word_is_minikey(w)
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

const BECH32_CHARSET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// BIP-173 shape only (no checksum): one case throughout, a non-empty HRP
/// before the last `1`, and a data part in the bech32 charset.
fn is_bech32_shaped(word: &str) -> bool {
    let lower = word.bytes().all(|b| !b.is_ascii_uppercase());
    let upper = word.bytes().all(|b| !b.is_ascii_lowercase());
    if !(lower || upper) {
        return false;
    }
    match word.rfind('1') {
        Some(i) if i > 0 => word[i + 1..]
            .chars()
            .all(|c| BECH32_CHARSET.contains(c.to_ascii_lowercase())),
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
    // The mr/mt/me tabs' seat rows use the seat number as the "node" and hold
    // a path, a language or nothing, never a node-labelled secret.
    // `public_node_vocabulary_covers_every_schema_node` pins that every named
    // node in a schema is a secret node or one of the five below.
    if is_seat_number(node) {
        return path_refusal(value).is_none();
    }
    if value.is_empty() {
        return ["xpub", "fingerprint", "path", "address", "mk1"].contains(&node);
    }
    match node {
        "xpub" => parses_as_extended_public_key(value),
        "fingerprint" => value.parse::<bitcoin::bip32::Fingerprint>().is_ok(),
        "path" => is_derivation_path(value),
        "address" => value
            .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
            .is_ok(),
        "mk1" => {
            // Same cleaning as the toolkit's convert: strip the `-` and `,`
            // grouping marks; whitespace separates chunks.
            let cleaned = zeroize::Zeroizing::new(value.replace(['-', ','], ""));
            mk_codec::decode(&cleaned.split_whitespace().collect::<Vec<_>>()).is_ok()
        }
        // Neither a node nor a seat number: nothing says the value is public.
        _ => false,
    }
}

/// A BIP-32 path whose steps are no longer than a step can be: `00…01` (seed
/// entropy in hex) would otherwise parse as the one step 1.
pub(crate) fn is_derivation_path(value: &str) -> bool {
    value.parse::<bitcoin::bip32::DerivationPath>().is_ok()
        && value.split('/').all(|step| step.len() <= "2147483647'".len())
}

/// The position of a seat row, as typed (empty while it is not filled in).
fn is_seat_number(node: &str) -> bool {
    let n = node.trim();
    n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit())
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
    // 11: all words but the last, as `mnemonic final-word` takes them.
    let words: Vec<&str> = value.split_whitespace().take(25).collect();
    (11..=24).contains(&words.len()) && all_seed_words(&words)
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

/// `@env:NAME`: a pointer, never the value, so it carries no secret text.
fn is_env_reference(v: &str) -> bool {
    v.strip_prefix("@env:").is_some_and(is_env_name)
}

/// The name of an environment variable by the channel policy's own rule
/// (`[A-Z_][A-Z0-9_]*`), and not a secret typed where the name belongs.
pub(crate) fn is_env_name(name: &str) -> bool {
    let mut c = name.chars();
    c.next().is_some_and(|f| f.is_ascii_uppercase() || f == '_')
        && c.all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
        && secret_shape(name, Shape::ANY).is_none()
        && secret_shape(&zeroize::Zeroizing::new(name.replace('_', " ")), Shape::ANY).is_none()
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
