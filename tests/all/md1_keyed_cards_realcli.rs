//! `md1` cards that hold their keys, through the forms of the window, against
//! the PINNED `md` and `mnemonic` (SPEC_md1_keyed_self_sufficient_v0_1, S7).
//!
//! Random wallets on testnet. For each one the window's `md encode` form is
//! filled with the keys and fingerprints, and its command is run as Run runs
//! it. The strings must be those that `md` prints for the same wallet. The
//! strings then go into the window's `md descriptor` and `mnemonic restore`
//! forms, and what a holder is shown must have each key as it went in: the
//! fingerprint, the path and the xpub, character for character.
//!
//! Env-gated like `card_intake_realcli.rs`: when `MD_BIN` or `MNEMONIC_BIN` is
//! unset the test prints a skip note and returns.

use std::process::Command;
use std::str::FromStr;

use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use bitcoin::NetworkKind;

use mnemonic_gui::form::channels;
use mnemonic_gui::form::conditional::run_blocker;
use mnemonic_gui::form::invocation::assemble_argv_with_secret_mask;
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema, SubcommandSchema};

/// How many random wallets.
const WALLETS: u64 = 24;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

struct Wallet {
    template: String,
    path: String,
    /// `(fingerprint, xpub)` of `@0`, `@1`, ...
    keys: Vec<(String, String)>,
}

impl Wallet {
    fn random(rng: &mut Rng) -> Wallet {
        let secp = Secp256k1::new();
        let n = 1 + rng.below(4) as usize;
        let account = rng.below(100_000);
        let path = match n {
            1 => format!("m/84'/1'/{account}'"),
            _ => format!("m/48'/1'/{account}'/2'"),
        };
        let at: Vec<String> = (0..n).map(|i| format!("@{i}/<0;1>/*")).collect();
        let template = match n {
            1 => format!("wpkh({})", at[0]),
            _ => {
                let k = 1 + rng.below(n as u64);
                let form = ["wsh(sortedmulti", "wsh(multi"][rng.below(2) as usize];
                format!("{form}({k},{}))", at.join(","))
            }
        };
        let keys = (0..n)
            .map(|_| {
                let seed: Vec<u8> = (0..4).flat_map(|_| rng.next().to_be_bytes()).collect();
                let master = Xpriv::new_master(NetworkKind::Test, &seed).unwrap();
                let derived = master
                    .derive_priv(&secp, &DerivationPath::from_str(&path).unwrap())
                    .unwrap();
                let xpub = Xpub::from_priv(&secp, &derived);
                (master.fingerprint(&secp).to_string(), xpub.to_string())
            })
            .collect();
        Wallet {
            template,
            path,
            keys,
        }
    }

    /// `[fingerprint/48'/1'/0'/2']tpub...`, as a descriptor writes it.
    fn origins(&self) -> Vec<String> {
        let path = self.path.trim_start_matches("m/");
        self.keys
            .iter()
            .map(|(fp, xpub)| format!("[{fp}/{path}]{xpub}/<0;1>/*"))
            .collect()
    }
}

fn bin(var: &str) -> Option<String> {
    std::env::var(var).ok().filter(|p| !p.trim().is_empty())
}

fn sub(schema: &'static Schema, name: &str) -> &'static SubcommandSchema {
    schema.subcommands.iter().find(|s| s.name == name).unwrap()
}

/// The window's Run: nothing blocks it, every argument is public, and the plan
/// is spawned through the window's own runner. The standard output.
fn window_run(bin: &str, schema: &'static Schema, name: &str, st: &FormState) -> String {
    let cli = schema.cli_name;
    assert_eq!(run_blocker(cli, name, st), None, "{cli} {name}");
    let (argv, secret) = assemble_argv_with_secret_mask(schema, sub(schema, name), st);
    assert!(
        secret.iter().all(|s| !s),
        "{cli} {name}: a public card or key is held as a secret: {argv:?}"
    );
    let mut plan = channels::plan(schema, sub(schema, name), st, &|_: &str| None, "linux")
        .unwrap_or_else(|r| panic!("{cli} {name}: plan refused: {}", r.code));
    plan.argv[0] = bin.to_string();
    let r = mnemonic_gui::runner::run_plan(&plan).expect("runner");
    assert_eq!(
        r.exit_code,
        Some(0),
        "{cli} {name}: {}",
        String::from_utf8_lossy(&r.stderr)
    );
    String::from_utf8(r.stdout.clone()).unwrap()
}

/// The program run by the test itself, on its own list of arguments.
fn direct(bin: &str, args: &[String]) -> String {
    let o = Command::new(bin)
        .env("MNEMONIC_FORCE_TTY", "1")
        .args(args)
        .output()
        .expect("spawn");
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}

fn cards(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with("md1"))
        .map(str::to_string)
        .collect()
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn random_keyed_cards_through_the_window_give_what_md_gives() {
    let (Some(md), Some(mnemonic)) = (bin("MD_BIN"), bin("MNEMONIC_BIN")) else {
        eprintln!("SKIP md1_keyed_cards_realcli: MD_BIN or MNEMONIC_BIN is unset");
        return;
    };
    let mut rng = Rng(0x6D64_3163_6172_6473);
    for case in 0..WALLETS {
        let w = Wallet::random(&mut rng);
        let what = format!("wallet {case}: {} at {}", w.template, w.path);
        let key_rows: Vec<String> = w
            .keys
            .iter()
            .enumerate()
            .map(|(i, k)| format!("@{i}={}", k.1))
            .collect();
        let fp_rows: Vec<String> = w
            .keys
            .iter()
            .enumerate()
            .map(|(i, k)| format!("@{i}={}", k.0))
            .collect();

        // The cards: the form's command against the same wallet given to `md`.
        let mut fields = vec![
            ("--path", FlagValue::Text(w.path.clone())),
            ("--network", FlagValue::Dropdown("testnet".into())),
        ];
        fields.extend(
            key_rows
                .iter()
                .map(|r| ("--key", FlagValue::Text(r.clone()))),
        );
        fields.extend(
            fp_rows
                .iter()
                .map(|r| ("--fingerprint", FlagValue::Text(r.clone()))),
        );
        let mut st = FormState::from_pairs(fields);
        st.positionals = vec![w.template.clone()];
        let shown = cards(&window_run(&md, &schema::md::SCHEMA, "encode", &st));

        let mut args = words(&["encode", "--path", &w.path, "--network", "testnet"]);
        for (row, fp) in key_rows.iter().zip(&fp_rows) {
            args.extend(words(&["--key", row, "--fingerprint", fp]));
        }
        args.extend(words(&["--", &w.template]));
        assert_eq!(shown, cards(&direct(&md, &args)), "{what}: the cards");
        assert!(!shown.is_empty(), "{what}: no card");

        // `md descriptor` of those cards.
        let mut st =
            FormState::from_pairs(vec![("--network", FlagValue::Dropdown("testnet".into()))]);
        st.positionals = shown.clone();
        let descriptor = window_run(&md, &schema::md::SCHEMA, "descriptor", &st);
        let mut args = words(&["descriptor", "--network", "testnet", "--"]);
        args.extend(shown.iter().cloned());
        assert_eq!(descriptor, direct(&md, &args), "{what}: md descriptor");
        for origin in w.origins() {
            assert!(
                descriptor.contains(&origin),
                "{what}: {origin} is not in {descriptor}"
            );
        }

        // `mnemonic restore` of the same cards, with no seed.
        let mut fields = vec![("--network", FlagValue::Dropdown("testnet".into()))];
        fields.extend(shown.iter().map(|c| ("--md1", FlagValue::Text(c.clone()))));
        let st = FormState::from_pairs(fields);
        let restored = window_run(&mnemonic, &schema::mnemonic::SCHEMA, "restore", &st);
        for origin in w.origins() {
            assert!(
                restored.contains(&origin),
                "{what}: {origin} is not in {restored}"
            );
        }
        // The first address that the holder is shown is the one `md` derives.
        let mut args = words(&["address", "--network", "testnet", "--"]);
        args.extend(shown.iter().cloned());
        let first = direct(&md, &args).lines().next().unwrap().to_string();
        assert!(
            restored.contains(&format!("first recv: {first}")),
            "{what}: {first} is not the first address in {restored}"
        );
    }
}

/// The `--md1-form` box of `bundle` offers every value that the pinned
/// `mnemonic` takes, and no other. `schema_mirror` compares flag names only for
/// `mnemonic`.
#[test]
fn md1_form_box_offers_the_values_of_the_pinned_mnemonic() {
    if bin("MNEMONIC_BIN").is_none() {
        eprintln!("SKIP md1_keyed_cards_realcli: MNEMONIC_BIN is unset");
        return;
    }
    let live = mnemonic_gui::schema_check::json_flag_choices("mnemonic", "bundle")
        .expect("gui-schema")
        .remove("--md1-form")
        .expect("--md1-form")
        .expect("choices");
    let flag = sub(&schema::mnemonic::SCHEMA, "bundle")
        .flags
        .iter()
        .find(|f| f.name == "--md1-form")
        .unwrap();
    let schema::FlagKind::Dropdown(mine) = flag.kind else {
        panic!("--md1-form is a dropdown");
    };
    assert_eq!(mine, live.as_slice());
}
