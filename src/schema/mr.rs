//! Pinned schema for the `mr` CLI (mr-cli-v0.1.0-alpha.11).
//!
//! First written from the pinned binary's `gui-schema` JSON and `--help` text; hand edits
//! are fine. `tests/schema_mirror.rs` is the drift gate (flag names), and
//! `tests/tabs_schema.rs` pins the choices made here.

use super::{FlagKind, FlagSchema, NumberMax, PathDialog, PositionalArgSchema, Schema, SeatValue, SubcommandSchema};

/// The ten word-list names `mr` accepts after `--seed-language N=`.
pub(crate) const LANG_MS: &[&str] = &["english", "japanese", "korean", "spanish", "chinese-simplified", "chinese-traditional", "french", "italian", "czech", "portuguese"];

const PASSPHRASE_EXACT: FlagSchema = FlagSchema {
    name: "--passphrase-exact",
    kind: FlagKind::Boolean,
    required: false,
    repeating: false,
    help: "Keep spaces and tabs at either end of every passphrase in this command. \
           Leave this unchecked to remove them with a notice.",
    secret: false,
    default_value: None,
    global: false,
};

// `mr decode`
const DECODE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--card",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Another card of this set's chain, one card per value (a \
               chunked card's strings in one value, separated by spaces); \
               repeat for each card",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const DECODE_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1",
        required: true,
        repeating: true,
        help: "The card's mr1 strings (one, or each chunk of a chunked card).",
        secret: false,
    },
];

// `mr units`
const UNITS_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--scheme",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "A named wallet scheme instead of a template (as in `create`): \
               owner-heir, 2of3-heir, 3of5-2heirs, or any of them with `-tr`",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--shape",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The shape k of a card with two or more shapes (0 … K − 1; \
               default 0)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const UNITS_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "template|mr1",
        required: false,
        repeating: true,
        help: "A template name, or the mr1 strings of a card.",
        secret: false,
    },
];

// `mr current`
const CURRENT_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--shape",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The shape k of a card with two or more shapes (0 … K − 1; \
               default 0)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--height",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's block height (`blocks` in your node's `bitcoin-cli \
               getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--time",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's median time past, unix seconds (any u32) \
               (`mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-tip",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a tip whose height and time disagree with this \
               release's anchor by more than 180 days",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--lead",
        kind: FlagKind::Text,
        required: true,
        repeating: false,
        help: "The lead: how far every absolute lock must be from the tip \
               (2y, 26w, 30d, 36h; a bare number is days; a block counts 9 \
               minutes)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--slot",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The slot S (default 0; without it, each own-wallet row is \
               answered too)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--min-lead",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "The minimum lead: never offers a lead below it (default 30 \
               days)",
        secret: false,
        default_value: Some("30"),
        global: false,
    },
    FlagSchema {
        name: "--beyond-horizon",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Answer an epoch beyond the heir's default scan",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--card",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Another card of this set's chain, one card per value (a \
               chunked card's strings in one value, separated by spaces); \
               repeat for each card",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const CURRENT_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1",
        required: true,
        repeating: true,
        help: "The card's mr1 strings (one, or each chunk of a chunked card).",
        secret: false,
    },
];

// `mr procedure`
const PROCEDURE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const PROCEDURE_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "name",
        required: false,
        repeating: false,
        help: "The name of the procedure.",
        secret: false,
    },
];

// `mr verify`
const VERIFY_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--seat-lines",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Check `--seeds` against the seat-key lines of a sealed or \
               executor-mode heir's kit, reading no card: a file, or the text \
               itself; only lines that begin \"seat key:\" are read",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--set-id",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Fails unless the card's set id is ID (16 hex digits)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--digest",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Fails unless the card digest is D (16 hex digits, not \
               `export`'s 8-digit `[card …]` prefix): proves this engraving",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--against",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Checks that member (0, 0) matches this md1 card (its strings \
               in one value, separated by spaces)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Keys: mk1 plates (in groups or not, as `mk encode` prints \
               them; a chunked plate's strings in one value, separated by \
               spaces, or as values one after another) or \
               `[fingerprint/path]xpub` records, each optionally `@i=`-bound",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "A file of keys: one key per line (a plate or a record, with \
               its `@i=` binding where it has one), a chunked plate's strings \
               as consecutive lines",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seeds-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: true,
        help: "A file of seeds only you can read (mode 600): one seed per \
               line (its words, or its ms1 plate), as typed at the `--seeds \
               -` prompt; repeat for each file, in seed order",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seed-language",
        kind: FlagKind::SeatRow(SeatValue::Lang(LANG_MS)),
        required: false,
        repeating: true,
        help: "The wordlist of seed n: `<n>=<lang>` (english, japanese, \
               korean, spanish, chinese-simplified, chinese-traditional, \
               french, italian, czech, portuguese)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-seed-language",
        kind: FlagKind::SeatRow(SeatValue::None),
        required: false,
        repeating: true,
        help: "Consent to use seed n in a language other than English",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--passphrase-file",
        kind: FlagKind::SeatRow(SeatValue::Path),
        required: false,
        repeating: true,
        help: "A seed's BIP-39 passphrase, read from a file: give \
               `<n>=<path>` (`<n>` its input position) or `<letter>=<path>` \
               (a letter one given seed has); one line end at the file's end \
               is dropped",
        secret: false,
        default_value: None,
        global: false,
    },
    PASSPHRASE_EXACT,
    FlagSchema {
        name: "--seat-check",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "A seat's seat check as its holder compared it, as the kit \
               notes give it: the card's set id (or its 8-hex-digit prefix) \
               and a colon (optional on a run of one card), then `@i=sc:` and \
               the 32 hex digits; ties a seat nothing on the card ties, and \
               refuses a different key. Repeatable",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--card",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Another card of this set's chain, one card per value (a \
               chunked card's strings in one value, separated by spaces); \
               repeat for each card",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const VERIFY_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1",
        required: false,
        repeating: true,
        help: "The card's mr1 strings (one, or each chunk of a chunked card).",
        secret: false,
    },
];

// `mr member`
const MEMBER_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--epoch",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "Epoch E from the wallet record. Use the same epoch and slot when reconstructing a member.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--shape",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The shape k of a card with two or more shapes (0 … K − 1; \
               default 0)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--slot",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "Slot S from the wallet record, paired with the selected epoch.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Keys: mk1 plates (in groups or not, as `mk encode` prints \
               them; a chunked plate's strings in one value, separated by \
               spaces, or as values one after another) or \
               `[fingerprint/path]xpub` records, each optionally `@i=`-bound",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "A file of keys: one key per line (a plate or a record, with \
               its `@i=` binding where it has one), a chunked plate's strings \
               as consecutive lines",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seeds-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: true,
        help: "A file of seeds only you can read (mode 600): one seed per \
               line (its words, or its ms1 plate), as typed at the `--seeds \
               -` prompt; repeat for each file, in seed order",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seed-language",
        kind: FlagKind::SeatRow(SeatValue::Lang(LANG_MS)),
        required: false,
        repeating: true,
        help: "The wordlist of seed n: `<n>=<lang>` (english, japanese, \
               korean, spanish, chinese-simplified, chinese-traditional, \
               french, italian, czech, portuguese)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-seed-language",
        kind: FlagKind::SeatRow(SeatValue::None),
        required: false,
        repeating: true,
        help: "Consent to use seed n in a language other than English",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--passphrase-file",
        kind: FlagKind::SeatRow(SeatValue::Path),
        required: false,
        repeating: true,
        help: "A seed's BIP-39 passphrase, read from a file: give \
               `<n>=<path>` (`<n>` its input position) or `<letter>=<path>` \
               (a letter one given seed has); one line end at the file's end \
               is dropped",
        secret: false,
        default_value: None,
        global: false,
    },
    PASSPHRASE_EXACT,
    FlagSchema {
        name: "--height",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's block height (`blocks` in your node's `bitcoin-cli \
               getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--time",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's median time past, unix seconds (any u32) \
               (`mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-tip",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a tip whose height and time disagree with this \
               release's anchor by more than 180 days",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--as",
        kind: FlagKind::Dropdown(&["descriptor", "md1", "policy"]),
        required: false,
        repeating: false,
        help: "The output form",
        secret: false,
        default_value: Some("descriptor"),
        global: false,
    },
    FlagSchema {
        name: "--open-slot",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Hand out an open member (some key spends sooner than the \
               template allows)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-clamped",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a lock clamped at its minimum by a shift, to-deadline \
               or add-deadline (prints \"spendable immediately by\")",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--reorder-slot",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a member whose paths open in another order than at slot \
               0",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--lockup-slot",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Hand out a lock-up slot (no path spends without a lock)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--lockup-no-window",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a lock-up window shorter than --min-lead",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-deadline",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a deadline already past or closer than --min-lead",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--beyond-horizon",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Hand out a member beyond the heir's default scan",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--min-lead",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The minimum lead, in days (default 30)",
        secret: false,
        default_value: Some("30"),
        global: false,
    },
    FlagSchema {
        name: "--for-spend",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Print the member as the source of a spend: importdescriptors \
               JSON (inactive, timestamp 0) on stdout, the spend recipe on \
               stderr; skips the tip check, the deadline and horizon \
               guardrails and the hand-out consents, but an open slot still \
               needs --open-slot",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--next",
        kind: FlagKind::Number {
            min: 1,
            max: crate::schema::NumberMax::Static(2_147_482),
        },
        required: false,
        repeating: false,
        help: "With --for-spend, import the indexes up to the end of window k, \
               as `mr export --next k` searched it: 0 to k*1000 + 999 (empty: 0 to \
               999; one import takes 1,000,000 indexes, the last ones)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-tie-mismatch",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Go on with key plates that name another wallet than the one the keys make",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-unconfirmed-seeds",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Use seeds nothing on the card confirms",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seat-check",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "A seat's seat check as its holder compared it, as the kit \
               notes give it: the card's set id (or its 8-hex-digit prefix) \
               and a colon (optional on a run of one card), then `@i=sc:` and \
               the 32 hex digits; ties a seat nothing on the card ties, and \
               refuses a different key. Repeatable",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--min-deposit",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(2_100_000_000_000_000),
        },
        required: false,
        repeating: false,
        help: "The minimum sensible deposit to print, in sat (replaces the \
               reference figure)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--compromised",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Declare this card's hot device lost or stolen (§7a): refuses \
               unless --for-spend, which prints the destination rule",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--card",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Another card of this set's chain, one card per value (a \
               chunked card's strings in one value, separated by spaces); \
               repeat for each card",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--kits-updated",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "The card's digest (16 hex digits), given only once every \
               holder has told you that `mr verify --digest` passed at their \
               kit: a member of an addendum or a successor needs it (not with \
               --for-spend)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const MEMBER_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1",
        required: true,
        repeating: true,
        help: "The card's mr1 strings (one, or each chunk of a chunked card).",
        secret: false,
    },
];

// `mr address`
const ADDRESS_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--epoch",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "Epoch E from the wallet record. Use the same epoch and slot when reconstructing a member.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--slot",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "Slot S from the wallet record, paired with the selected epoch.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--shape",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The shape k of a card with two or more shapes (0 … K − 1; \
               default 0)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--index",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(2_147_483_647),
        },
        required: true,
        repeating: false,
        help: "The address index I (unhardened: 0 … 2,147,483,647)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Keys: mk1 plates (in groups or not, as `mk encode` prints \
               them; a chunked plate's strings in one value, separated by \
               spaces, or as values one after another) or \
               `[fingerprint/path]xpub` records, each optionally `@i=`-bound",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "A file of keys: one key per line (a plate or a record, with \
               its `@i=` binding where it has one), a chunked plate's strings \
               as consecutive lines",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seeds-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: true,
        help: "A file of seeds only you can read (mode 600): one seed per \
               line (its words, or its ms1 plate), as typed at the `--seeds \
               -` prompt; repeat for each file, in seed order",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seed-language",
        kind: FlagKind::SeatRow(SeatValue::Lang(LANG_MS)),
        required: false,
        repeating: true,
        help: "The wordlist of seed n: `<n>=<lang>` (english, japanese, \
               korean, spanish, chinese-simplified, chinese-traditional, \
               french, italian, czech, portuguese)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-seed-language",
        kind: FlagKind::SeatRow(SeatValue::None),
        required: false,
        repeating: true,
        help: "Consent to use seed n in a language other than English",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--passphrase-file",
        kind: FlagKind::SeatRow(SeatValue::Path),
        required: false,
        repeating: true,
        help: "A seed's BIP-39 passphrase, read from a file: give \
               `<n>=<path>` (`<n>` its input position) or `<letter>=<path>` \
               (a letter one given seed has); one line end at the file's end \
               is dropped",
        secret: false,
        default_value: None,
        global: false,
    },
    PASSPHRASE_EXACT,
    FlagSchema {
        name: "--height",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's block height (`blocks` in your node's `bitcoin-cli \
               getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--time",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's median time past, unix seconds (any u32) \
               (`mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-tip",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a tip whose height and time disagree with this \
               release's anchor by more than 180 days",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--change",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "The change chain (/c+1/*) instead of the receive chain",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--open-slot",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Hand out an open member (some key spends sooner than the \
               template allows)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-clamped",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a lock clamped at its minimum by a shift, to-deadline \
               or add-deadline (prints \"spendable immediately by\")",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--reorder-slot",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a member whose paths open in another order than at slot \
               0",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--lockup-slot",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Hand out a lock-up slot (no path spends without a lock)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--lockup-no-window",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a lock-up window shorter than --min-lead",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-deadline",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accept a deadline already past or closer than --min-lead",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--beyond-horizon",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Hand out a member beyond the heir's default scan",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--min-lead",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The minimum lead, in days (default 30)",
        secret: false,
        default_value: Some("30"),
        global: false,
    },
    FlagSchema {
        name: "--accept-tie-mismatch",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Go on with key plates that name another wallet than the one the keys make",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-unconfirmed-seeds",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Use seeds nothing on the card confirms",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seat-check",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "A seat's seat check as its holder compared it, as the kit \
               notes give it: the card's set id (or its 8-hex-digit prefix) \
               and a colon (optional on a run of one card), then `@i=sc:` and \
               the 32 hex digits; ties a seat nothing on the card ties, and \
               refuses a different key. Repeatable",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--min-deposit",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(2_100_000_000_000_000),
        },
        required: false,
        repeating: false,
        help: "The minimum sensible deposit to print, in sat (replaces the \
               reference figure)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--compromised",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Declare this card's hot device lost or stolen (§7a): refuses \
               at every row",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--card",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Another card of this set's chain, one card per value (a \
               chunked card's strings in one value, separated by spaces); \
               repeat for each card",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--kits-updated",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "The card's digest (16 hex digits), given only once every \
               holder has told you that `mr verify --digest` passed at their \
               kit: an address of an addendum or a successor needs it",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const ADDRESS_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1",
        required: true,
        repeating: true,
        help: "The card's mr1 strings (one, or each chunk of a chunked card).",
        secret: false,
    },
];

// `mr export`
const EXPORT_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--card",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Another card of the bundle or of this set's chain, scanned \
               with the same keys or seeds (a chunked card's strings in one \
               value, separated by spaces); repeat for each card",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Keys: mk1 plates (in groups or not, as `mk encode` prints \
               them; a chunked plate's strings in one value, separated by \
               spaces, or as values one after another) or \
               `[fingerprint/path]xpub` records, each optionally `@i=`-bound",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--keys-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "A file of keys: one key per line (a plate or a record, with \
               its `@i=` binding where it has one), a chunked plate's strings \
               as consecutive lines",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seeds-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: true,
        help: "A file of seeds only you can read (mode 600): one seed per \
               line (its words, or its ms1 plate), as typed at the `--seeds \
               -` prompt; repeat for each file, in seed order",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seed-language",
        kind: FlagKind::SeatRow(SeatValue::Lang(LANG_MS)),
        required: false,
        repeating: true,
        help: "The wordlist of seed n: `<n>=<lang>` (english, japanese, \
               korean, spanish, chinese-simplified, chinese-traditional, \
               french, italian, czech, portuguese)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-seed-language",
        kind: FlagKind::SeatRow(SeatValue::None),
        required: false,
        repeating: true,
        help: "Consent to use seed n in a language other than English",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--passphrase-file",
        kind: FlagKind::SeatRow(SeatValue::Path),
        required: false,
        repeating: true,
        help: "A seed's BIP-39 passphrase, read from a file: give \
               `<n>=<path>` (`<n>` its input position) or `<letter>=<path>` \
               (a letter one given seed has); one line end at the file's end \
               is dropped",
        secret: false,
        default_value: None,
        global: false,
    },
    PASSPHRASE_EXACT,
    FlagSchema {
        name: "--height",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The tip's block height (with --time; `blocks` in your node's \
               `bitcoin-cli getblockchaininfo`): the default scan, epochs 0 … \
               e_hi",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--time",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The tip's median time past, unix seconds (with --height; \
               `mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--horizon",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "The horizon in years (default: the card's horizon field, else \
               10)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--epochs",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Scan epochs a … b (inclusive) instead of the default range",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--exhaustive",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Scan every valid epoch",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--next",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Emit window k of the run (k ≥ 1, or 0 with a target; at most \
               2,147,482), optionally narrowed to targets, repeated with one \
               k: `[<digest prefix>:]<e>/<s>`, or a bundle entry \
               (`held:84:0`, `C:84:0`, `A/24/0:86:0`). SAME_ARGUMENTS, in a \
               command `export` prints, is this run's arguments less its \
               --next, --heir-file and --history values",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--history",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Check history, spent or not: the gap-20 address-index output \
               and the Core rescan, instead of the quick scan",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--child",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Declare given seed n to be the child `<letter>/<len>/<i>` a \
               bundle entry names (e.g. `2=A/24/0`), as a `hot` kit's child \
               plate reads.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--try-seatings",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "Export every seating of the undecided seats, up to K! of them \
               (default K = 4, i.e. 24).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--heir-file",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Save,
        },
        required: false,
        repeating: false,
        help: "Also write window 0's calls, headed by the set id, card \
               digest, tip, horizon and epoch range, to this file: a \
               pre-exported fallback whose scan calls need no `mr` and whose \
               spend lines run `mr member` (it holds every descriptor, so \
               every address)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--no-child-discovery",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Leave out the child discovery scan (account 0 of each given \
               seed's BIP-85 children 0 … 15, both lengths, four purposes)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--accept-unconfirmed-seeds",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Use seeds nothing on the card confirms",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seat-check",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "A seat's seat check as its holder compared it, as the kit \
               notes give it: the card's set id (or its 8-hex-digit prefix) \
               and a colon (optional on a run of one card), then `@i=sc:` and \
               the 32 hex digits; ties a seat nothing on the card ties, and \
               refuses a different key. Repeatable",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const EXPORT_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1",
        required: true,
        repeating: true,
        help: "The card's mr1 strings (one, or each chunk of a chunked card).",
        secret: false,
    },
];

// `mr lost-or-stolen`
const LOST_OR_STOLEN_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--card",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "Another card of this set's chain, one card per value (a \
               chunked card's strings in one value, separated by spaces); \
               repeat for each card",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--destroyed",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "An item you know was destroyed (one ITEM per flag; repeat the \
               flag for each). Name an item lost, stolen, compromised or of \
               unknown fate plain, without this flag",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--root-letters",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "The letters this set's roots made: the `--root-letters` values \
               of the line \"later cards …\" in the kit notes of this set's \
               newest card, as printed (one value `<n>:<letters>` per root, \
               or the bare list when the set has one root; letters B to P, \
               comma-separated); needed when `root` is named",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--grown",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "The seeds of this set grown from another seat's seed, as the \
               line \"later cards …\" in the kit notes of this set's newest \
               card prints them: `none`",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--sibling",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "A card of another set of yours on these origin paths (one card \
               per value, as `--card`; repeat for each): the successor \
               command's new letters are then fresh of it too, as `create \
               --sibling` requires. It is not a card of this chain and is not \
               analysed",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--held",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "The seats whose seeds you hold now, as a plate or on a signer \
               of yours (@<i>,@<j>, seats of the positional card), or none. \
               Reads every value up to the next flag, and may be repeated",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--height",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's block height (`blocks` in your node's `bitcoin-cli \
               getblockchaininfo`); no tip check runs",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--time",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: true,
        repeating: false,
        help: "The tip's median time past, unix seconds (`mediantime` in your \
               node's `bitcoin-cli getblockchaininfo`)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const LOST_OR_STOLEN_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1 strings and ITEMs",
        required: false,
        repeating: true,
        help: "The card's mr1 strings, then the ITEMs that are lost or \
               stolen.",
        secret: false,
    },
];

// `mr repair`
const REPAIR_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["main", "signet", "testnet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network: main (no preset; `mainnet` is accepted too), signet, \
               testnet or regtest",
        secret: false,
        default_value: Some("main"),
        global: true,
    },
];

const REPAIR_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "mr1 strings",
        required: true,
        repeating: true,
        help: "The mr1 strings to correct.",
        secret: false,
    },
];

const SUBCOMMANDS: &[SubcommandSchema] = &[
    SubcommandSchema {
        name: "decode",
        human_name: "Decode (mr1 card -> contents)",
        flags: DECODE_FLAGS,
        positional_args: DECODE_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "units",
        human_name: "Units (what a template or card holds)",
        flags: UNITS_FLAGS,
        positional_args: UNITS_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "current",
        human_name: "Current (the current window and lead)",
        flags: CURRENT_FLAGS,
        positional_args: CURRENT_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "procedure",
        human_name: "Procedure (a named procedure, step by step)",
        flags: PROCEDURE_FLAGS,
        positional_args: PROCEDURE_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "verify",
        human_name: "Verify (check a card against keys and seeds)",
        flags: VERIFY_FLAGS,
        positional_args: VERIFY_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "member",
        human_name: "Member (a seat's descriptor)",
        flags: MEMBER_FLAGS,
        positional_args: MEMBER_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "address",
        human_name: "Address (a receive or change address)",
        flags: ADDRESS_FLAGS,
        positional_args: ADDRESS_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "export",
        human_name: "Export (heir file and windows)",
        flags: EXPORT_FLAGS,
        positional_args: EXPORT_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "lost-or-stolen",
        human_name: "Lost or stolen (what to do)",
        flags: LOST_OR_STOLEN_FLAGS,
        positional_args: LOST_OR_STOLEN_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "repair",
        human_name: "Repair (correct a mistyped mr1 string)",
        flags: REPAIR_FLAGS,
        positional_args: REPAIR_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
];

pub const SCHEMA: Schema = Schema {
    cli_name: "mr",
    pinned_version: "mr 0.1.0-alpha.11",
    subcommands: SUBCOMMANDS,
};
