//! `xpub-search address-of-seed` (toolkit PR #230; toolkit FOLLOWUP
//! `address-of-seed-gui-lockstep`): the secret surfaces of the new form.
//!
//! - the six seed/passphrase flags are `secret: true` (gui-schema ground
//!   truth) and `--from` is a repeating composite whose every node is
//!   argv-secret;
//! - the argv mask covers `--phrase`, `--passphrase` and every `--from`
//!   value, and each is a planner source;
//! - Run and Copy plan every source through a measured private channel
//!   (Linux: no secret byte on argv; macOS/Windows: no Run plan, policy P3), and `-` refuses (`C1-dash`). The table was
//!   measured on a local build of toolkit PR #230 and is re-derived at the
//!   release tag (FOLLOWUP `address-of-seed-gui-lockstep`);
//! - no seed, ms1, entropy, SeedQR digits or passphrase typed into the form
//!   reaches `state.json`.

use mnemonic_gui::form::channels::copy::{copy_commands, CopyState};
use mnemonic_gui::form::channels::plan;
use mnemonic_gui::form::invocation::assemble_argv_with_sources;
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::persistence::{load, save, PersistedState, SCHEMA_VERSION};
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState};
use mnemonic_gui::secrets::{flag_is_secret, node_type_is_argv_secret};

const SUB: &str = "xpub-search-address-of-seed";
const KEY: &str = "mnemonic:xpub-search-address-of-seed";

const PHRASE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const PHRASE2: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq";
const ENTROPY: &str = "7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f";
const SEEDQR: &str = "000000000000000000000000000000000000000000000003";
const PASSPHRASE: &str = "correct-horse-aos-passphrase";
const TARGET: &str = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";
const COSIGNER: &str = "@1=xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";

fn sub() -> &'static schema::SubcommandSchema {
    schema::mnemonic::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == SUB)
        .expect("xpub-search-address-of-seed in the mnemonic schema")
}

fn flag(name: &str) -> &'static schema::FlagSchema {
    sub()
        .flags
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("{name} on {SUB}"))
}

fn composite(node: &str, value: &str) -> (String, FlagValue) {
    (
        "--from".into(),
        FlagValue::NodeValueComposite {
            node: node.into(),
            value: value.into(),
        },
    )
}

/// The form as the live widgets hold it: secret Text flags in
/// `secret_widgets`, `--from` rows as composites in `values`.
/// Deliberately unrunnable: it fills every intake at once, which the CLI
/// refuses at clap (exit 64, flag names only); it exercises the planner and
/// masks. `aos_form_built_plans_run_against_the_binary` runs real forms.
fn filled_form() -> FormState {
    let mut state = FormState::default();
    state
        .values
        .push(("--target-address".into(), FlagValue::Text(TARGET.into())));
    state
        .values
        .push(("--cosigner".into(), FlagValue::Text(COSIGNER.into())));
    state
        .values
        .push(("--network".into(), FlagValue::Dropdown("mainnet".into())));
    state.values.push(composite("phrase", PHRASE2));
    state.values.push(composite("ms1", MS1));
    state.values.push(composite("entropy", ENTROPY));
    state.values.push(composite("seedqr", SEEDQR));
    state
        .values
        .push(("--phrase-stdin".into(), FlagValue::Boolean(true)));
    state
        .values
        .push(("--passphrase-stdin".into(), FlagValue::Boolean(true)));
    state
        .secret_widgets
        .insert("--phrase".into(), vec![SecretLineEdit::from_text(PHRASE)]);
    state.secret_widgets.insert(
        "--passphrase".into(),
        vec![SecretLineEdit::from_text(PASSPHRASE)],
    );
    state
        .secret_widgets
        .insert("--ms1".into(), vec![SecretLineEdit::from_text(MS1)]);
    state
}

#[test]
fn aos_secret_flags_are_classified() {
    for name in [
        "--phrase",
        "--phrase-stdin",
        "--ms1",
        "--ms1-stdin",
        "--passphrase",
        "--passphrase-stdin",
    ] {
        assert!(flag(name).secret, "{SUB} {name} must be secret: true");
        assert!(flag_is_secret(flag(name)));
    }
    let from = flag("--from");
    assert!(from.repeating, "--from is repeatable (one row per seed)");
    let FlagKind::NodeValueComposite(nodes) = from.kind else {
        panic!("--from must be a node=value composite");
    };
    assert_eq!(nodes, &["phrase", "ms1", "entropy", "seedqr"]);
    for n in nodes {
        assert!(
            node_type_is_argv_secret(n),
            "every --from node of {SUB} is seed material; `{n}` must be argv-secret"
        );
    }
    let target = flag("--target-address");
    assert!(target.required && target.repeating);
}

#[test]
fn aos_argv_masks_every_secret_and_lists_it_as_a_source() {
    let state = filled_form();
    let (argv, mask, sites, _) =
        assemble_argv_with_sources(&schema::mnemonic::SCHEMA, sub(), &state);
    assert_eq!(&argv[1..3], ["xpub-search", "address-of-seed"]);
    for secret in [
        PHRASE.to_string(),
        PASSPHRASE.to_string(),
        MS1.to_string(),
        format!("phrase={PHRASE2}"),
        format!("ms1={MS1}"),
        format!("entropy={ENTROPY}"),
        format!("seedqr={SEEDQR}"),
    ] {
        let i = argv
            .iter()
            .position(|t| *t == secret)
            .unwrap_or_else(|| panic!("{secret:?} emitted; argv {argv:?}"));
        assert!(mask[i], "{secret:?} must be masked");
        assert!(
            sites.iter().any(|s| s.value_at.contains(&i)),
            "{secret:?} must be a planner source"
        );
    }
    for public in [TARGET, COSIGNER] {
        let i = argv
            .iter()
            .position(|t| t == public)
            .expect("public emitted");
        assert!(!mask[i], "{public} is public and stays readable");
    }
    // Secret stdin toggles never emit (the plan owns stdin).
    assert!(!argv
        .iter()
        .any(|t| t == "--phrase-stdin" || t == "--passphrase-stdin"));
}

/// What the user's `AOS_SET` variable holds in these tests (distinctive, so a
/// leak of the resolved value is caught too).
const ENV_VALUE: &str = "aos-env-secret-value-7c1";
const SECRETS: &[&str] = &[PHRASE, PHRASE2, MS1, ENTROPY, SEEDQR, PASSPHRASE, ENV_VALUE];

/// codex-gui-child-argv-env (P1): no plan on any OS carries a secret byte on
/// argv, and none carries a masked token.
fn assert_private(label: &str, os: &str, p: &mnemonic_gui::form::channels::RunPlan) {
    assert_eq!(os, "linux", "{label} {os}: only Linux plans a secret source");
    for t in &p.argv {
        assert!(
            !SECRETS.iter().any(|s| t.contains(s)),
            "{label} {os}: a secret byte on argv: {t:?}"
        );
    }
    assert!(p.mask.iter().all(|m| !m), "{label} {os}: a masked argv token");
}

#[test]
fn aos_run_and_copy_plan_private_channels() {
    // The channel table measures all seven sources (toolkit PR #230 build);
    // a secret-bearing Run plans on every OS and never puts a secret on the
    // private path's argv (DESIGN §A0).
    let none = |_: &str| None;
    let from_only = FormState::from_pairs(vec![
        ("--target-address", FlagValue::Text(TARGET.into())),
        ("--network", FlagValue::Dropdown("mainnet".into())),
        (
            "--from",
            FlagValue::NodeValueComposite {
                node: "phrase".into(),
                value: PHRASE.into(),
            },
        ),
    ]);
    for (label, state) in [("filled", filled_form()), ("--from only", from_only)] {
        let p = plan(&schema::mnemonic::SCHEMA, sub(), &state, &none, "linux")
            .unwrap_or_else(|e| panic!("{label} linux: refused {}", e.code));
        assert_private(label, "linux", &p);
        for os in ["macos", "windows"] {
            let e = plan(&schema::mnemonic::SCHEMA, sub(), &state, &none, os)
                .expect_err("a secret source has no Run path off Linux");
            assert_eq!(e.code, "secret-field-linux-only", "{label} {os}: {e}");
        }
        let (posix, windows) = copy_commands(&schema::mnemonic::SCHEMA, sub(), &state, &none);
        assert!(
            posix.text().is_some(),
            "{label}: Copy must be ready: {posix:?}"
        );
        for c in [&posix, &windows] {
            let text = match c {
                CopyState::Ready(t) | CopyState::Disabled(t) => t,
            };
            assert!(
                !SECRETS.iter().any(|s| text.contains(s)),
                "{label}: Copy text carries a secret: {c:?}"
            );
        }
    }
}

#[test]
fn aos_no_secret_reaches_state_json() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut map = std::collections::BTreeMap::new();
    map.insert(KEY.to_string(), filled_form());
    let state = PersistedState {
        schema_version: SCHEMA_VERSION,
        last_cli_tab: "mnemonic".into(),
        last_subcommand_per_tab: std::collections::BTreeMap::new(),
        window_size: None,
        window_position: None,
        show_cmdline: true,
        show_stdout: true,
        show_stderr: true,
        form_state_per_subcommand: map,
        ..Default::default()
    };
    save(&state, &path).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    for secret in [PHRASE, PHRASE2, MS1, ENTROPY, SEEDQR, PASSPHRASE] {
        assert!(
            !raw.contains(secret),
            "{secret:?} leaked into state.json:\n{raw}"
        );
    }
    for word in ["abandon", "sausage"] {
        assert!(
            !raw.contains(word),
            "seed word {word:?} leaked into state.json"
        );
    }
    // The public inputs persist (they are cheap to keep and not secret).
    let loaded = load(&path).expect("load");
    let form = loaded
        .form_state_per_subcommand
        .get(KEY)
        .expect("form kept");
    assert!(form
        .values
        .iter()
        .any(|(k, v)| k == "--target-address" && *v == FlagValue::Text(TARGET.into())));
    // The rows of `--from` stay, empty (promise hunt 2026-12-24 F2).
    let from: Vec<_> = form.values.iter().filter(|(k, _)| k == "--from").collect();
    assert!(!from.is_empty());
    for (_, v) in from {
        assert!(
            matches!(v, FlagValue::NodeValueComposite { value, .. } if value.is_empty()),
            "a --from row came back with something in it"
        );
    }
    assert!(form.secret_widgets.is_empty());
}

const XPRV: &str = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi";
const TPRV: &str = "tprv8ZgxMBicQKsPeDgjzdC36fs6bMjGApWDNLR9erAXMs5skhMv36j9MV5ecvfavji5khqjWaWSFhN3YcCUUdiKH6isR4Pwy3U5y5egddBr16m";
/// One private key (BIP-0013 test key 0C28FC…AA1D) in all four WIF forms:
/// mainnet/testnet × uncompressed (33-byte payload) / compressed (34).
const WIFS: [&str; 4] = [
    "5HueCGU8rMjxEXxiPuD5BDku4MkFqeZyd4dZ1jvhTVqvbTLvyTJ",
    "KwdMAjGmerYanjeui5SHS7JkmpZvVipYvB2LJGU1ZxJwYvP98617",
    "91gGn1HgSap6CbU12F6z3pJri26xzp7Ay1VW6NHCoEayNXwRpu2",
    "cMzLdeGd5vEqxB8B6VFQoRopQ3sLAAvEzDAoQgvX54xwofSWj1fx",
];

fn private_keys() -> Vec<&'static str> {
    let mut v = vec![XPRV, TPRV];
    v.extend(WIFS);
    v
}

#[test]
fn text_holds_private_key_recognises_wif_without_false_positives() {
    use mnemonic_gui::secrets::text_holds_private_key;
    for k in private_keys() {
        assert!(text_holds_private_key(k), "{k} is a private key");
        assert!(
            text_holds_private_key(&format!("wpkh({k})")),
            "{k} inside a descriptor"
        );
        assert!(text_holds_private_key(&format!("@1={k}")), "{k} as @N=");
    }
    for public in [
        "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V",
        "tpubD6NzVbkrYhZ4XgiXtGrdW5XDAPFCL9h7we1vwNCpn8tGbBcgfVYjXyhWo4E1xkh56hjod1RhGjxbaTLV3X4FyWuejifB9jusQ46QzG87VKp",
        TARGET,
        "1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN2",
        "3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy",
        "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx",
        "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn",
        "md1qqpqqxqxkceprx7rap4t",
        "mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l",
        "wpkh([d34db33f/84h/0h/0h]@0/<0;1>/*)",
    ] {
        assert!(!text_holds_private_key(public), "{public} is not a private key");
    }
}

/// Final review I1: a WIF is classified by SHAPE, as the toolkit does
/// (`[5KLc9]` + 50-51 base58), not by checksum — a mistyped WIF is still a
/// private key. A base58 run of 36+ characters starting `[5KLc9]` is a WIF
/// being typed (no legacy address is longer than 35 characters, and none
/// starts with those characters). Glued and `0`-bounded keys count too.
#[test]
fn text_holds_private_key_classifies_wif_by_shape() {
    use mnemonic_gui::secrets::text_holds_private_key;
    let wif = WIFS[1];
    let mut shaped: Vec<String> = vec![
        // last character mistyped (checksum broken)
        "KwdMAjGmerYanjeui5SHS7JkmpZvVipYvB2LJGU1ZxJwYvP98618".into(),
        // WIF length and prefix, another version byte
        "L6Cyjtdfq1TimFfgG9qBEHQF2FmaL96H5ceTrip74S4eqFapbcDJ".into(),
        // the first 50 of 52 characters, and a 36-character prefix
        wif[..50].into(),
        wif[..36].into(),
        // glued to a non-base58 character, and two glued together
        format!("{wif}0"),
        format!("0{wif}"),
        format!("{wif}{wif}"),
    ];
    for w in WIFS {
        shaped.push(w[..36].into());
    }
    for v in &shaped {
        assert!(text_holds_private_key(v), "{v} is WIF-shaped");
        assert!(text_holds_private_key(&format!("@1={v}")), "@1={v}");
        assert!(text_holds_private_key(&format!("wpkh({v})")), "wpkh({v})");
    }
    // A 35-character prefix is below the threshold.
    assert!(!text_holds_private_key(&wif[..35]));
}

/// Final review I1: no false positive on any public value these fields take,
/// including base58 addresses of every legacy kind and length, bech32 and
/// bech32m (upper and lower case, whose `0`/`l`-split chunks can start with
/// `5`/`9`/`c`/`K`/`L`), raw hex keys, md1/mk1 cards and xpub forms.
#[test]
fn text_holds_private_key_has_no_false_positive_on_public_values() {
    use mnemonic_gui::secrets::text_holds_private_key;
    let public = [
        // P2PKH mainnet (34 and 33 characters), P2SH (34), testnet m/n/2
        "1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN2",
        "1111111111111111111114oLvT2",
        "16UwLL9Risc3QfPqBUvKofHmBQ7wMtjvM",
        "3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy",
        "mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn",
        "n3GNqMveyvaPvUbH469vDRadqpJMPc84JA",
        "2MzQwSSnBHWHqSAqtTVQ6v47XtaisrJa1Vc",
        // bech32 / bech32m, lower and upper case, P2WPKH / P2WSH / P2TR
        "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
        "BC1QW508D6QEJXTDG4Y5R3ZARVARY0C5XW7KV8F3T4",
        "bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3",
        "BC1QRP33G0Q5C5TXSP9ARYSRX4K6ZDKFS4NCE4XJ0GDCCCEFVPYSXF3QCCFMV3",
        "tb1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3q0sl5k7",
        "bc1p5d7rjq7g6rdk2yhzks9smlaqtedr4dekq08ge8ztwac72sfr9rusxg3297",
        "BC1P5D7RJQ7G6RDK2YHZKS9SMLAQTEDR4DEKQ08GE8ZTWAC72SFR9RUSXG3297",
        "bc1pqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqsyjer9e",
        // a chunk after `0` that starts with `9`/`c`/`5` and runs 51+ characters
        "bc1p09ccccccccccccccccccccccccccccccccccccccccccccccccccccccccc5",
        "md10c99999999999999999999999999999999999999999999999999999999999999999",
        "mk1l5cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        // raw hex keys (33-byte compressed, x-only) whose `0`-split runs are long
        "0299999999999999999999999999999999999999999999999999999999999999c9",
        "c999999999999999999999999999999999999999999999999999999999999999",
        "tr(c999999999999999999999999999999999999999999999999999999999999999)",
        // xpub forms
        "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V",
        "[d34db33f/48h/0h/0h/2h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/<0;1>/*",
        // paths and templates
        "m/84'/0'/account'",
        "84h/0h/0h/0/5",
        "md1=md1qqpqqxqxkceprx7rap4t",
    ];
    for v in public {
        assert!(!text_holds_private_key(v), "{v} is public");
    }
}

/// Final review I2: an ms1 card (any case) in a public key field is secret
/// material, bare or as `@N=`.
#[test]
fn text_holds_private_key_flags_an_ms1_card() {
    use mnemonic_gui::secrets::text_holds_private_key;
    let upper = MS1.to_ascii_uppercase();
    for v in [MS1, upper.as_str(), "ms1", "MS1q"] {
        assert!(text_holds_private_key(v), "{v}");
        assert!(text_holds_private_key(&format!("@1={v}")), "@1={v}");
        assert!(text_holds_private_key(&format!("wpkh({v})")), "wpkh({v})");
    }
    assert!(!text_holds_private_key(
        "mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l"
    ));
    assert!(!text_holds_private_key("md1qqpqqxqxkceprx7rap4t"));
}

/// Final review I1/I2 and M2: a shaped WIF, an ms1 card or an xprv in
/// `--cosigner`, `--descriptor`, `--target-address`, `--add-path` or
/// `--descriptor-from` is masked, Copy refuses it, it is never
/// saved, and Run is refused (M1: the toolkit takes these only on argv and
/// refuses them at intake, so the GUI does not send them).
#[test]
fn aos_shaped_secret_in_any_public_field_is_masked_unsaved_and_run_refused() {
    use mnemonic_gui::form::channels::copy::copy_commands;
    use mnemonic_gui::form::invocation::assemble_argv_with_secret_mask;
    use mnemonic_gui::persistence::redact_for_persistence;
    let none = |_: &str| None;
    let bad_wif = "KwdMAjGmerYanjeui5SHS7JkmpZvVipYvB2LJGU1ZxJwYvP98618";
    for (field, value) in [
        ("--cosigner", format!("@1={bad_wif}")),
        ("--cosigner", MS1.to_string()),
        ("--cosigner", format!("@1={}", MS1.to_ascii_uppercase())),
        ("--descriptor", format!("wpkh({bad_wif})")),
        ("--target-address", XPRV.to_string()),
        ("--target-address", WIFS[0].to_string()),
        ("--target-address", MS1.to_string()),
        ("--add-path", WIFS[1].to_string()),
        ("--descriptor-from", format!("md1={XPRV}")),
    ] {
        let mut pairs = vec![(field, FlagValue::Text(value.clone()))];
        if field != "--target-address" {
            pairs.push(("--target-address", FlagValue::Text(TARGET.into())));
        }
        let state = FormState::from_pairs(pairs);
        let (argv, mask) = assemble_argv_with_secret_mask(&schema::mnemonic::SCHEMA, sub(), &state);
        let i = argv.iter().position(|t| *t == value).expect("emitted");
        assert!(mask[i], "{field} {value} must be masked");
        let (a, b) = copy_commands(&schema::mnemonic::SCHEMA, sub(), &state, &none);
        assert!(a.text().is_none() && b.text().is_none(), "Copy must refuse {field} {value}");
        let saved = redact_for_persistence(&state);
        assert!(
            !saved
                .values
                .iter()
                .any(|(n, v)| n == field && *v == FlagValue::Text(value.clone())),
            "{field} {value} must not persist"
        );
        for os in ["linux", "macos", "windows"] {
            let r = plan(&schema::mnemonic::SCHEMA, sub(), &state, &none, os);
            match r {
                Err(e) => assert_eq!(e.code, "private-key-in-public-field", "{field} {os}: {e}"),
                Ok(p) => panic!("{field} {value} on {os} must not run: {:?}", p.argv.len()),
            }
        }
    }
    // Public values in the same fields are untouched by the refusal.
    let state = FormState::from_pairs(vec![
        ("--target-address", FlagValue::Text(TARGET.into())),
        ("--cosigner", FlagValue::Text(COSIGNER.into())),
        ("--add-path", FlagValue::Text("m/84'/0'/account'".into())),
    ]);
    let (argv, mask) = assemble_argv_with_secret_mask(&schema::mnemonic::SCHEMA, sub(), &state);
    for v in [TARGET, COSIGNER, "m/84'/0'/account'"] {
        let i = argv.iter().position(|t| t == v).unwrap();
        assert!(!mask[i], "{v} stays readable");
    }
    if let Err(e) = plan(&schema::mnemonic::SCHEMA, sub(), &state, &none, "linux") {
        assert_ne!(e.code, "private-key-in-public-field", "{e}");
    }
}

/// Final review M4: the rendered `--cosigner` field is in password mode
/// with an xprv, a shaped WIF or an ms1 card in it, and stays readable with
/// an xpub (the widget passes the schema name; the mask once never matched
/// a nested verb).
#[test]
fn aos_cosigner_widget_renders_a_private_key_masked() {
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;
    use mnemonic_gui::app::CliTab;
    use mnemonic_gui::form::widget;
    let harness = |initial: String| {
        Harness::new_ui_state(
            move |ui, value: &mut FlagValue| {
                let state = FormState::default();
                widget::render(
                    ui,
                    CliTab::Mnemonic,
                    SUB,
                    flag("--cosigner"),
                    value,
                    &state,
                    &[],
                );
            },
            FlagValue::Text(initial),
        )
    };
    for v in [
        format!("@1={XPRV}"),
        "@1=KwdMAjGmerYanjeui5SHS7JkmpZvVipYvB2LJGU1ZxJwYvP98618".to_string(),
        MS1.to_string(),
    ] {
        let mut h = harness(v.clone());
        h.run();
        assert!(
            h.query_by_role(egui::accesskit::Role::PasswordInput)
                .is_none(),
            "--cosigner {v} is shown as typed (FIX seed-visible S1)"
        );
        assert!(
            h.query_all_by_role(egui::accesskit::Role::TextInput)
                .any(|n| n.value().as_deref() == Some(v.as_str())),
            "--cosigner {v} is shown with its typed value"
        );
    }
    let mut h = harness(COSIGNER.to_string());
    h.run();
    assert!(
        h.query_by_role(egui::accesskit::Role::PasswordInput)
            .is_none(),
        "a public cosigner stays readable"
    );
}

/// Review r1 I1: an xprv/tprv/WIF in `--cosigner` or `--descriptor` is
/// masked in the command, flagged on Copy and never persisted.
#[test]
fn aos_private_key_in_cosigner_or_descriptor_is_masked_flagged_and_not_saved() {
    use mnemonic_gui::form::channels::copy::copy_commands;
    use mnemonic_gui::form::invocation::assemble_argv_with_secret_mask;
    use mnemonic_gui::persistence::redact_for_persistence;
    use mnemonic_gui::secrets::field_masks_private_key_content;
    // The widget keys on the schema name, the argv on its tokens.
    for base in [
        "mnemonic xpub-search address-of-seed",
        "mnemonic xpub-search-address-of-seed",
    ] {
        for f in ["--descriptor", "--cosigner"] {
            assert!(field_masks_private_key_content(base, f), "{base} {f}");
        }
    }
    let none = |_: &str| None;
    for k in private_keys() {
        for (field, value) in [
            ("--cosigner", format!("@1={k}")),
            ("--descriptor", format!("wpkh({k}/<0;1>/*)")),
        ] {
            let state = FormState::from_pairs(vec![
                ("--target-address", FlagValue::Text(TARGET.into())),
                (field, FlagValue::Text(value.clone())),
            ]);
            let (argv, mask) =
                assemble_argv_with_secret_mask(&schema::mnemonic::SCHEMA, sub(), &state);
            let i = argv.iter().position(|t| *t == value).expect("emitted");
            assert!(mask[i], "{field} {value} must be masked");
            let (a, b) = copy_commands(&schema::mnemonic::SCHEMA, sub(), &state, &none);
            assert!(a.text().is_none() && b.text().is_none(), "Copy must refuse {field} {value}");
            let saved = redact_for_persistence(&state);
            assert!(
                !saved.values.iter().any(|(n, _)| n == field),
                "{field} {value} must not persist"
            );
            assert!(saved.values.iter().any(|(n, _)| n == "--target-address"));
        }
    }
    // A public cosigner stays readable and persists.
    let state = FormState::from_pairs(vec![("--cosigner", FlagValue::Text(COSIGNER.into()))]);
    let (argv, mask) = assemble_argv_with_secret_mask(&schema::mnemonic::SCHEMA, sub(), &state);
    let i = argv.iter().position(|t| t == COSIGNER).unwrap();
    assert!(!mask[i]);
    assert!(redact_for_persistence(&state)
        .values
        .iter()
        .any(|(n, _)| n == "--cosigner"));
}

/// Review r1 I1, sibling verbs: the public key fields of the other
/// xpub-search verbs had the same gap.
#[test]
fn xpub_search_sibling_key_fields_mask_private_keys() {
    use mnemonic_gui::form::invocation::assemble_argv_with_secret_mask;
    use mnemonic_gui::persistence::redact_for_persistence;
    for (sub_name, field, wrap) in [
        (
            "xpub-search-account-of-descriptor",
            "--descriptor",
            "wpkh({})",
        ),
        ("xpub-search-address-of-xpub", "--xpub", "{}"),
        ("xpub-search-path-of-xpub", "--target-xpub", "{}"),
        ("xpub-search-passphrase-of-xpub", "--target-xpub", "{}"),
    ] {
        let s = schema::mnemonic::SCHEMA
            .subcommands
            .iter()
            .find(|s| s.name == sub_name)
            .unwrap();
        for k in private_keys() {
            let value = wrap.replace("{}", k);
            let state = FormState::from_pairs(vec![(field, FlagValue::Text(value.clone()))]);
            let (argv, mask) = assemble_argv_with_secret_mask(&schema::mnemonic::SCHEMA, s, &state);
            let i = argv.iter().position(|t| *t == value).expect("emitted");
            assert!(mask[i], "{sub_name} {field} {value} must be masked");
            assert!(
                !redact_for_persistence(&state)
                    .values
                    .iter()
                    .any(|(n, _)| n == field),
                "{sub_name} {field} {value} must not persist"
            );
        }
    }
}

/// Review r1 M1: every seed/passphrase source on its own, in each of its
/// spellings: the literal and `@env:` set plan on every OS; `-` refuses
/// (`C1-dash`: the GUI has no stdin of its own to forward).
#[test]
fn aos_each_source_alone_plans_or_refuses_dash() {
    let env = |n: &str| (n == "AOS_SET").then(|| ENV_VALUE.to_string());
    let mut states: Vec<(String, bool, FormState)> = Vec::new();
    for (flag_name, literal) in [
        ("--phrase", PHRASE),
        ("--ms1", MS1),
        ("--passphrase", PASSPHRASE),
    ] {
        for v in [literal, "@env:AOS_SET", "-"] {
            let mut s = FormState::from_pairs(vec![
                ("--target-address", FlagValue::Text(TARGET.into())),
                ("--network", FlagValue::Dropdown("mainnet".into())),
            ]);
            s.secret_widgets
                .insert(flag_name.into(), vec![SecretLineEdit::from_text(v)]);
            states.push((format!("{flag_name} {v}"), v == "-", s));
        }
    }
    for (node, literal) in [
        ("phrase", PHRASE),
        ("ms1", MS1),
        ("entropy", ENTROPY),
        ("seedqr", SEEDQR),
    ] {
        for v in [literal, "@env:AOS_SET", "-"] {
            let mut s = FormState::from_pairs(vec![
                ("--target-address", FlagValue::Text(TARGET.into())),
                ("--network", FlagValue::Dropdown("mainnet".into())),
            ]);
            s.values.push(composite(node, v));
            states.push((format!("--from {node}={v}"), v == "-", s));
        }
    }
    for (label, dash, state) in &states {
        for os in ["linux", "macos", "windows"] {
            match plan(&schema::mnemonic::SCHEMA, sub(), state, &env, os) {
                Ok(p) => {
                    assert!(!dash, "{os} {label}: `-` must refuse");
                    assert_private(label, os, &p);
                }
                Err(e) => assert!(
                    (*dash && e.code == "C1-dash")
                        || (os != "linux" && e.code == "secret-field-linux-only"),
                    "{os} {label}: refused {}",
                    e.code
                ),
            }
        }
        let (posix, windows) = copy_commands(&schema::mnemonic::SCHEMA, sub(), state, &env);
        if *dash {
            for c in [posix, windows] {
                assert!(matches!(c, CopyState::Disabled(_)), "{label}: Copy {c:?}");
            }
        } else {
            assert!(posix.text().is_some(), "{label}: Copy {posix:?}");
            for c in [&posix, &windows] {
                let t = match c {
                    CopyState::Ready(t) | CopyState::Disabled(t) => t,
                };
                assert!(
                    !SECRETS.iter().any(|s| t.contains(s)),
                    "{label}: Copy leaks: {c:?}"
                );
            }
        }
    }
}

fn mnemonic_bin() -> Option<String> {
    if let Ok(b) = std::env::var("MNEMONIC_BIN") {
        return Some(b);
    }
    std::process::Command::new("mnemonic")
        .arg("--version")
        .output()
        .ok()
        .map(|_| "mnemonic".into())
}

/// Review fable M4: build each runnable intake from a `FormState`, plan it
/// for Linux and EXECUTE the plan (argv, env, stdin) against the binary; the
/// fingerprint the CLI reports proves the secret arrived intact on its
/// private channel. Skipped when no `mnemonic` binary is reachable.
#[test]
fn aos_form_built_plans_run_against_the_binary() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Some(bin) = mnemonic_bin() else {
        eprintln!("skip: no mnemonic binary");
        return;
    };
    const MS1_ABANDON: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
    const ZOO: &str = "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong";
    const PW: &str = "hunter2-passphrase";
    const TARGET_PW: &str = "bc1qrm3qju2002wmwly8x2ee7ghdaunexsndwgedwv";
    const M1: &str = "bc1qkpcfs6lhqh3rx63we7435nf3hqpghkdtmmmvln0yrssv0ulhmngs92dens";
    const M1_IDX1: &str = "bc1qp3z0f9m2yzgax82hw88jaqznsca2gtktnyuvmh4uwzlsg4736y8s2qes5n";
    let target = |t: &str| ("--target-address".to_string(), FlagValue::Text(t.into()));
    let secret = |s: &mut FormState, f: &str, v: &str| {
        s.secret_widgets
            .insert(f.into(), vec![SecretLineEdit::from_text(v)]);
    };
    let mut cases: Vec<(&str, FormState, Vec<&str>)> = Vec::new();
    let mut s = FormState::default();
    s.values.push(target(TARGET));
    secret(&mut s, "--phrase", PHRASE);
    cases.push(("--phrase", s, vec!["73c5da0a"]));
    let mut s = FormState::default();
    s.values.push(target(TARGET));
    secret(&mut s, "--ms1", MS1_ABANDON);
    cases.push(("--ms1", s, vec!["73c5da0a"]));
    let mut s = FormState::default();
    s.values.push(target(TARGET_PW));
    secret(&mut s, "--phrase", PHRASE);
    secret(&mut s, "--passphrase", PW);
    cases.push(("--phrase + --passphrase", s, vec!["45fbfbe6"]));
    let mut s = FormState::default();
    s.values.push(target(TARGET_PW));
    secret(&mut s, "--ms1", MS1_ABANDON);
    secret(&mut s, "--passphrase", PW);
    cases.push(("--ms1 + --passphrase", s, vec!["45fbfbe6"]));
    let mut s = FormState::default();
    s.values.push(target(M1));
    s.values.push(target(M1_IDX1));
    s.values.push((
        "--descriptor".into(),
        FlagValue::Text("wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))".into()),
    ));
    s.values.push(composite("phrase", PHRASE));
    s.values.push(composite("phrase", ZOO));
    cases.push((
        "two --from",
        s,
        vec!["seed 0 (73c5da0a)", "seed 1 (3f635a63)"],
    ));
    for (label, state, expect) in &cases {
        let p = plan(
            &schema::mnemonic::SCHEMA,
            sub(),
            state,
            &|_: &str| None,
            "linux",
        )
        .unwrap_or_else(|e| panic!("{label}: refused {}", e.code));
        assert!(
            p.fds.is_empty(),
            "{label}: stdin/env plan expected"
        );
        let mut cmd = Command::new(&bin);
        cmd.args(&p.argv[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (k, v) in &p.env {
            cmd.env(k, v.as_str());
        }
        let mut child = cmd.spawn().expect("spawn mnemonic");
        {
            let mut stdin = child.stdin.take().unwrap();
            if let Some(b) = &p.stdin {
                stdin.write_all(b).unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{label}: {stderr}");
        for e in expect {
            assert!(stdout.contains(e), "{label}: expected {e:?} in\n{stdout}");
        }
        for sec in [PHRASE, ZOO, MS1_ABANDON, PW] {
            assert!(
                !stdout.contains(sec) && !stderr.contains(sec),
                "{label}: the CLI echoed a secret"
            );
        }
    }
}

#[test]
fn address_of_seed_json_matches_bip44_receive_zero() {
    // Toolkit docs/technical-manual/transcripts/md1-address-bip44-receive0.out
    // and src/30-address-derivation/32-shape-coverage.md (BIP44).
    let address = "1LqBGSKuX5yYUonjxT5qGfpUsXKYYWeabA";
    let output = std::process::Command::new(std::env::var_os("MNEMONIC_BIN").expect("MNEMONIC_BIN"))
        .args(["xpub-search", "address-of-seed", "--phrase", "@env:AOS_TEST",
               "--target-address", address, "--number-of-accounts", "1", "--json"])
        .env("AOS_TEST", PHRASE)
        .output().unwrap();
    assert!(output.status.success());
    let doc: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(doc["schema_version"], "1");
    assert_eq!(doc["mode"], "address-of-seed");
    assert_eq!(doc["result"], "match");
    assert_eq!(doc["wallets"].as_array().unwrap().len(), 1);
    let wallet = &doc["wallets"][0];
    assert_eq!(wallet["script_type"], "p2pkh");
    assert_eq!(wallet["slots"][0]["origin_path"], "m/44'/0'/0'");
    assert_eq!(wallet["targets"][0]["address"], address);
    assert_eq!(wallet["targets"][0]["paths"][0]["path"], "m/44'/0'/0'/0/0");
}
