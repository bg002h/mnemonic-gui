//! Money check (2026-12-25), the real programs: wallets are drawn at random,
//! typed into the forms, and each form's command is run as Run runs it. The
//! address it leads to is compared with `md address` on a descriptor that this
//! test writes from the wallet, not from the form.
//!
//! A second test gives sets of key cards to the forms that read them: tied, tied to
//! another wallet, untied, with a foreign key, exchanged, too few and too many.
//!
//! `MNEMONIC_BIN`, `MD_BIN`, `MK_BIN`, `ME_BIN` and `MR_BIN` name the programs. The seed
//! is fixed; `FIRST_ADDRESS_ROUNDS` runs more, `FIRST_ADDRESS_LOG=<file>` writes
//! `network <tab> descriptor <tab> index <tab> address` for Bitcoin Core.
#![cfg(target_os = "linux")]

mod hunt_common;

use std::io::Write as _;
use std::process::Command;

use bitcoin::bip32::{ChildNumber, DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use hunt_common::{pick, text};
use mnemonic_gui::form::channels::plan_for_run;
use mnemonic_gui::form::conditional::{keys_not_sent, run_block_text};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::form::slot_editor::{SlotRow, SlotSubkey};
use mnemonic_gui::runner::run_plan;
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema};

/// Published test vectors, on the test networks only.
const WORDS: [&str; 5] = [
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    "legal winner thank year wave sausage worth useful legal winner thank yellow",
    "letter advice cage absurd amount doctor acoustic avoid letter advice cage above",
    "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
    "hamster diagram private dutch cause delay private meat slide toddler razor book happy fancy gospel tennis maple dilemma loan word shrug inflict delay length",
];
const NETWORKS: [&str; 3] = ["signet", "testnet", "regtest"];
const SINGLE: [(&str, u32, &str); 4] = [
    ("bip44", 44, "pkh(@0/<0;1>/*)"),
    ("bip49", 49, "sh(wpkh(@0/<0;1>/*))"),
    ("bip84", 84, "wpkh(@0/<0;1>/*)"),
    ("bip86", 86, "tr(@0/<0;1>/*)"),
];

/// An `mr` card of [`WORDS`] 0 and 1 (owner-heir, signet, member 0/0), made and
/// read with mr 0.1.0-alpha.7; the member's descriptor gave the same addresses
/// in Bitcoin Core.
const MR_CARD: &str = "mr1ppgpq30yd2rzsgg874anyqpqggqpsfs2ye5hdsqyeeuq9uyw0za5zkux3r03w2v8kjwajslmc";
/// The key plates of [`MR_CARD`], made with mk 0.25.0: both name the wallet that
/// their keys make, `a6c0d729`.
const MR_PLATES: [&str; 2] = [
    "@0=mk1ppycnxpqpcq6dsxh99eutks2lcpue0vssqygrqyqsqygpqyqsqyqgdv8eajk8446swutq7j9flqzf92wchsg34q5jhpu7n39e34mxny2vjvu mk1ppycnxpphv3pwzuwpyxlz26x2etne6srgugayskd2lkmpd6c3n8xj4ct6gdzy9lranv70kpeelvz2dm9u4fzvfngms3m0wtrnqek868fw",
    "@1=mk1pp8qwwpqpcq6dsxh9xux3r03lcpue0vssqygrqyqsqygrqyqsqyqgdv8e7wey5wz4t39s0zpt6xlsercwwvc09urz3y02mg6jh9rct60dadd mk1pp8qwwppv57zgcedfm04ek5a9azrvfcrgrw6a7xpthu9a75sngf0cq5ve5a8v2ehj2kremx3xygcqs592dfns88x9yrhduy6ht9rrkr04",
];
const MR_CHECKS: [&str; 2] = [
    "@0=sc:0033-79b1-95fd-3adc-cdf7-3d82-f247-e4cc",
    "@1=sc:f1b5-5f95-1b7e-a52b-2092-c0e1-9fdf-3fee",
];
const MR_TEMPLATE: &str = "wsh(or_d(pk(@0/<0;1>/*),and_v(v:pkh(@1/<0;1>/*),after(1260000))))";
const MR_KEYS: [&str; 2] = [
    "[73c5da0a/270028h/1h/0h]tpubDC2Q4xK4XH72HErniSjpWUoH4eiLfeRUEkm1EkNvTqmr4wgd83rRpHUeiuQSFxo2CGyFrt6puVgYpVa8eptGUF9Kd7b1PBoBSwERE8xjzGL",
    "[b8688df1/270028h/1h/1h]tpubDC2Q4xK4XH72LBJQSGjC6TWkLJFKBAb7f4k4UGfH8jPRHYGZfWAj7zZECPiuKpxMNkkpU2wiNCzL5Ts2nunWEVLZGgxeVN3cLMnyuSdEQzr",
];

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

/// One key of a wallet: its seed, and the public key at its path.
#[derive(Clone)]
struct Key {
    words: &'static str,
    passphrase: String,
    fingerprint: String,
    path: String,
    xpub: String,
}

fn key(words: &'static str, passphrase: &str, path: &str) -> Key {
    let secp = Secp256k1::new();
    let seed = words.parse::<bip39::Mnemonic>().unwrap().to_seed(passphrase);
    let master = Xpriv::new_master(bitcoin::Network::Signet, &seed).unwrap();
    let at: DerivationPath = path.parse().unwrap();
    assert!(at.into_iter().all(ChildNumber::is_hardened));
    let xpub = Xpub::from_priv(&secp, &master.derive_priv(&secp, &at).unwrap());
    Key {
        words,
        passphrase: passphrase.into(),
        fingerprint: master.fingerprint(&secp).to_string(),
        path: path.into(),
        xpub: xpub.to_string(),
    }
}

struct Wallet {
    network: &'static str,
    scheme: &'static str,
    family: Option<&'static str>,
    threshold: usize,
    account: usize,
    template: String,
    keys: Vec<Key>,
}

fn single(rng: &mut Rng) -> Wallet {
    let (scheme, purpose, template) = SINGLE[rng.below(4)];
    let account = rng.below(12);
    let passphrase = ["", "TREZOR", "two  spaces", "a'b\"c"][rng.below(4)];
    Wallet {
        network: NETWORKS[rng.below(3)],
        scheme,
        family: None,
        threshold: 0,
        account,
        template: template.into(),
        keys: vec![key(WORDS[rng.below(5)], passphrase, &format!("m/{purpose}h/1h/{account}h"))],
    }
}

fn multisig(rng: &mut Rng) -> Wallet {
    let (scheme, script) = [
        ("wsh-sortedmulti", 2),
        ("wsh-multi", 2),
        ("sh-wsh-sortedmulti", 1),
        ("sh-wsh-multi", 1),
    ][rng.below(4)];
    let family = ["bip48", "bip87"][rng.below(2)];
    let account = rng.below(5);
    let n = 2 + rng.below(4);
    let threshold = 1 + rng.below(n);
    let path = match family {
        "bip48" => format!("m/48h/1h/{account}h/{script}h"),
        _ => format!("m/87h/1h/{account}h"),
    };
    let first = rng.below(5);
    let places: Vec<String> = (0..n).map(|i| format!("@{i}/<0;1>/*")).collect();
    let fragment = if scheme.ends_with("sortedmulti") { "sortedmulti" } else { "multi" };
    let inner = format!("wsh({fragment}({threshold},{}))", places.join(","));
    Wallet {
        network: NETWORKS[rng.below(3)],
        scheme,
        family: Some(family),
        threshold,
        account,
        template: if scheme.starts_with("sh-") { format!("sh({inner})") } else { inner },
        keys: (0..n).map(|i| key(WORDS[(first + i) % 5], "", &path)).collect(),
    }
}

impl Wallet {
    fn key_args(&self) -> Vec<String> {
        let origin = |k: &Key| format!("[{}/{}]{}", k.fingerprint, &k.path[2..], k.xpub);
        self.keys.iter().enumerate().map(|(i, k)| format!("@{i}={}", origin(k))).collect()
    }

    /// The form's fields that say which wallet this is.
    fn fields(&self) -> Vec<(&'static str, FlagValue)> {
        let mut v = vec![
            ("--network", pick(self.network)),
            ("--scheme", pick(self.scheme)),
            ("--account", FlagValue::Number(self.account as i64)),
        ];
        if let Some(family) = self.family {
            v.push(("--multisig-path-family", pick(family)));
            v.push(("--threshold", FlagValue::Number(self.threshold as i64)));
        }
        v
    }

    /// The slot rows: by the public key, or (one of them, `seed`) by the words.
    fn slots(&self, seed: Option<usize>) -> Vec<SlotRow> {
        let mut rows = Vec::new();
        for (i, k) in self.keys.iter().enumerate() {
            let mut row = |subkey, value: &str| {
                rows.push(SlotRow { index: i as u8, subkey, value: value.into() })
            };
            if seed == Some(i) {
                row(SlotSubkey::Phrase, k.words);
            } else {
                row(SlotSubkey::Xpub, &k.xpub);
                row(SlotSubkey::Fingerprint, &k.fingerprint);
                row(SlotSubkey::Path, &k.path);
            }
        }
        rows
    }
}

fn program(cli: &str) -> String {
    let set = std::env::var(format!("{}_BIN", cli.to_ascii_uppercase())).ok();
    set.filter(|v| !v.is_empty()).unwrap_or_else(|| cli.into())
}

thread_local! {
    /// The command of the last [`run_form`] in this thread, as the window keeps it.
    static LAST_ARGV: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Fill the form and run its command as Run does.
fn run_form(
    sch: &'static Schema,
    form: &str,
    values: Vec<(&str, FlagValue)>,
    with: impl FnOnce(&mut FormState),
) -> (i32, String, String) {
    let sub = sch.subcommands.iter().find(|s| s.name == form).unwrap();
    let mut st = FormState::from_pairs(values);
    with(&mut st);
    let named = format!("{} {form}", sch.cli_name);
    assert_eq!(run_block_text(sch.cli_name, form, &st), None, "{named}");
    let mut plan = plan_for_run(sch, sub, &st).unwrap_or_else(|r| panic!("{named}: {}", r.line("Run")));
    assert_eq!(keys_not_sent(sub, &st, &plan.argv), None, "{named}");
    LAST_ARGV.set(plan.argv.clone());
    plan.argv[0] = program(sch.cli_name);
    let r = run_plan(&plan).unwrap();
    (
        r.exit_code.unwrap_or(-1),
        String::from_utf8_lossy(&r.stdout).into_owned(),
        String::from_utf8_lossy(&r.stderr).into_owned(),
    )
}

fn secret(flag: &str, value: &str) -> impl FnOnce(&mut FormState) {
    let (flag, value) = (flag.to_string(), value.to_string());
    move |st| {
        if !value.is_empty() {
            st.secret_widgets.insert(flag, vec![SecretLineEdit::from_text(&value)]);
        }
    }
}

fn md_address(network: &str, args: &[String]) -> String {
    let out = Command::new(program("md"))
        .args(["address", "--network", network, "--count", "1"])
        .args(args)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(out.status.success() && !text.contains('\n'), "md address {args:?}: {out:?}");
    text
}

/// `md address` of a template and keys at `index`; the case is logged for Core.
fn expected(network: &str, template: &str, keys: &[String], index: usize) -> String {
    let mut args = vec!["--index".into(), index.to_string(), "--template".into(), template.to_string()];
    for k in keys {
        args.extend(["--key".to_string(), k.clone()]);
    }
    let address = md_address(network, &args);
    if let Ok(log) = std::env::var("FIRST_ADDRESS_LOG") {
        let mut d = template.replace("<0;1>", "0");
        for k in keys.iter().rev() {
            let (at, k) = k.split_once('=').unwrap();
            d = d.replace(&format!("{at}/"), &format!("{k}/"));
        }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(log).unwrap();
        // One write, so that the lines of two threads stay whole.
        f.write_all(format!("{network}\t{d}\t{index}\t{address}\n").as_bytes()).unwrap();
    }
    address
}

fn cards(out: &str, kind: &str) -> Vec<String> {
    out.lines().map(str::trim).filter(|l| l.starts_with(kind)).map(String::from).collect()
}

fn after<'a>(out: &'a str, mark: &str) -> &'a str {
    let at = out.find(mark).unwrap_or_else(|| panic!("no {mark:?} in: {out}")) + mark.len();
    out[at..].split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap()
}

fn rows(flag: &'static str, values: &[String]) -> Vec<(&'static str, FlagValue)> {
    values.iter().map(|v| (flag, text(v))).collect()
}

/// One wallet through every form that makes or reads it.
fn one_round(rng: &mut Rng, ran: &mut usize, bad: &mut Vec<String>) {
    let mn = &schema::mnemonic::SCHEMA;
    let mut check = |what: &str, (code, out, err): (i32, String, String), got: &dyn Fn(&str) -> String, want: &str| {
        *ran += 1;
        if code != 0 && code != 4 {
            bad.push(format!("{what}: exit {code}: {}", err.lines().filter(|l| !l.starts_with("warning")).take(3).collect::<Vec<_>>().join(" / ")));
            return;
        }
        let got = got(&out);
        if got != want {
            bad.push(format!("{what}: {got}, md says {want}"));
        }
    };

    // One key.
    let w = single(rng);
    let k = w.keys[0].clone();
    let want = expected(w.network, &w.template, &w.key_args(), 0);
    let title = format!("{} {} account {} pass {:?}", w.network, w.scheme, w.account, k.passphrase);
    let by_md1 = |out: &str| md_address(w.network, &cards(out, "md1"));

    let made = run_form(mn, "bundle", w.fields(), |st| {
        st.slots.rows = w.slots(Some(0));
        secret("--passphrase", &k.passphrase)(st);
    });
    let from_words = made.1.clone();
    check(&format!("bundle from words, {title}"), made, &by_md1, &want);

    // The key stands at its path; the account field is for a derived one.
    let mut public = w.fields();
    public.retain(|(f, _)| *f != "--account");
    let made = run_form(mn, "bundle", public.clone(), |st| st.slots.rows = w.slots(None));
    let (md1, mk1) = (cards(&made.1, "md1"), cards(&made.1, "mk1"));
    check(&format!("bundle from a key, {title}"), made, &by_md1, &want);

    let run = run_form(mn, "restore", {
        let mut v = w.fields();
        v.push(("--from", text(&format!("phrase={}", k.words))));
        v
    }, secret("--passphrase", &k.passphrase));
    check(&format!("restore, {title}"), run, &|o| after(o, "first recv: ").into(), &want);

    public.push(("--format", pick("bitcoin-core-addresses")));
    let run = run_form(mn, "export-wallet", public, |st| st.slots.rows = w.slots(None));
    check(&format!("export-wallet, {title}"), run, &|o| after(o, "addr(").into(), &want);

    let run = run_form(mn, "convert", vec![
        ("--network", pick(w.network)),
        ("--scheme", pick(w.scheme)),
        ("--account", FlagValue::Number(w.account as i64)),
        ("--from", FlagValue::NodeValueComposite { node: "phrase".into(), value: k.words.into() }),
        ("--to", pick("xpub")),
    ], secret("--passphrase", &k.passphrase));
    check(&format!("convert, {title}"), run, &|o| {
        let origin = format!("@0=[{}/{}]{}", k.fingerprint, &k.path[2..], after(o, "xpub: "));
        expected(w.network, &w.template, &[origin], 0)
    }, &want);

    // The cards of the bundle, read by the forms of their programs.
    let index = rng.below(500);
    let far = expected(w.network, &w.template, &w.key_args(), index);
    let run = run_form(&schema::md::SCHEMA, "address", vec![
        ("--network", pick(w.network)),
        ("--index", FlagValue::Number(index as i64)),
    ], |st| st.positionals = md1.clone());
    check(&format!("md address {index}, {title}"), run, &|o| o.trim().into(), &far);

    let mut v = vec![
        ("--network", pick(w.network)),
        ("--index", FlagValue::Number(index as i64)),
        ("--template", text(&w.template)),
    ];
    v.extend(rows("--key", &w.key_args()));
    let run = run_form(&schema::md::SCHEMA, "address", v, |_| {});
    check(&format!("md address from a template {index}, {title}"), run, &|o| o.trim().into(), &far);

    let run = run_form(&schema::md::SCHEMA, "encode", {
        let mut v = vec![("--network", pick(w.network)), ("--path", text(&k.path))];
        v.extend(rows("--key", &[format!("@0={}", k.xpub)]));
        v.extend(rows("--fingerprint", &[format!("@0={}", k.fingerprint)]));
        v
    }, |st| st.positionals = vec![w.template.clone()]);
    check(&format!("md encode, {title}"), run, &by_md1, &want);

    let by_mk1 = |out: &str| out.split_whitespace().find(|t| *t == want).unwrap_or(out).to_string();
    let run = run_form(&schema::mk::SCHEMA, "address", vec![
        ("--network", pick(w.network)),
        ("--count", FlagValue::Number(1)),
    ], |st| st.positionals = mk1.clone());
    check(&format!("mk address, {title}"), run, &by_mk1, &want);

    // `mk address` wants a card that names the wallet of its key alone: take
    // the tie from the wallet's md1 cards.
    let run = run_form(&schema::mk::SCHEMA, "encode", {
        let mut v = vec![
            ("--xpub", text(&k.xpub)),
            ("--origin-fingerprint", text(&k.fingerprint)),
            ("--origin-path", text(&k.path)),
        ];
        v.extend(rows("--from-md1", &md1));
        v
    }, |_| {});
    check(&format!("mk encode, {title}"), run, &|out| {
        let again = Command::new(program("mk"))
            .args(["address", "--network", w.network, "--count", "1"])
            .args(cards(out, "mk1"))
            .output()
            .unwrap();
        by_mk1(&String::from_utf8_lossy(&again.stdout))
    }, &want);

    // The cards against the wallet that made them, and against another account.
    for shift in [0, 1] {
        let ms1 = cards(&from_words, "ms1");
        let mut v = w.fields();
        v.retain(|(f, _)| *f != "--account");
        v.push(("--account", FlagValue::Number((w.account + shift) as i64)));
        v.extend(rows("--md1", &cards(&from_words, "md1")));
        v.extend(rows("--mk1", &cards(&from_words, "mk1")));
        let (code, out, err) = run_form(mn, "verify-bundle", v, |st| {
            st.slots.rows = w.slots(Some(0));
            secret("--passphrase", &k.passphrase)(st);
            st.secret_widgets.insert("--ms1".into(), ms1.iter().map(|c| SecretLineEdit::from_text(c)).collect());
        });
        let says = if code == 0 { "the same" } else { "another" };
        let want = if shift == 0 { "the same" } else { "another" };
        let why = format!("verify-bundle, account + {shift}, {title}: exit {code} {out} {err}");
        check(&why, (0, says.into(), err), &|o| o.into(), want);
    }

    // Several keys, one of them from its words.
    let w = multisig(rng);
    let want = expected(w.network, &w.template, &w.key_args(), 0);
    let title = format!("{} {} {:?} {}-of-{} account {}", w.network, w.scheme, w.family, w.threshold, w.keys.len(), w.account);
    let seed = Some(rng.below(w.keys.len()));
    let made = run_form(mn, "bundle", w.fields(), |st| st.slots.rows = w.slots(seed));
    let md1 = cards(&made.1, "md1");
    check(&format!("bundle, {title}"), made, &|o| md_address(w.network, &cards(o, "md1")), &want);
    if !md1.is_empty() {
        let mut v = vec![("--network", pick(w.network))];
        v.extend(rows("--md1", &md1));
        let run = run_form(mn, "restore", v, |_| {});
        check(&format!("restore, {title}"), run, &|o| after(o, "first recv: ").into(), &want);
    }
    let mut v = w.fields();
    v.retain(|(f, _)| *f != "--account");
    v.push(("--format", pick("bitcoin-core-addresses")));
    let run = run_form(mn, "export-wallet", v, |st| st.slots.rows = w.slots(None));
    check(&format!("export-wallet, {title}"), run, &|o| after(o, "addr(").into(), &want);

    // An address of an `mr` card's member. `mr` has no release archive, so CI
    // builds it from source and sets MR_BIN.
    if std::env::var_os("MR_BIN").is_none() {
        eprintln!("first_address: SKIP the mr form: MR_BIN unset");
        return;
    }
    let index = rng.below(1000);
    let keys: Vec<String> = MR_KEYS.iter().enumerate().map(|(i, k)| format!("@{i}={k}")).collect();
    let want = expected("signet", MR_TEMPLATE, &keys, index);
    let run = run_form(&schema::mr::SCHEMA, "address", {
        let mut v = vec![
            ("--network", pick("signet")),
            ("--epoch", FlagValue::Number(0)),
            ("--slot", FlagValue::Number(0)),
            ("--index", FlagValue::Number(index as i64)),
            ("--height", FlagValue::Number(270_000)),
            ("--time", FlagValue::Number(1_790_000_000)),
            ("--accept-tip", FlagValue::Boolean(true)),
        ];
        v.extend(rows("--keys", &MR_PLATES.map(String::from)));
        v.extend(rows("--seat-check", &MR_CHECKS.map(String::from)));
        v
    }, |st| st.positionals = vec![MR_CARD.into()]);
    check(&format!("mr address {index}"), run, &|o| {
        o.split_whitespace().last().unwrap_or_default().into()
    }, &want);
}

// ─── key cards and the wallet they name ─────────────────────────────────────

/// A key card as the `mk encode` form made it.
#[derive(Clone, Debug)]
struct Card {
    /// The key's place in wallet 0; `None` for the key that only wallet 1 has.
    place: Option<usize>,
    /// The wallets it names, of the two.
    names: Vec<usize>,
    strings: Vec<String>,
    /// Its set id.
    id: String,
}

/// Two wallets of one shape that share every key but one.
struct Pair {
    wallets: [Wallet; 2],
    /// The first two addresses of each.
    addresses: [[String; 2]; 2],
    ties: [String; 2],
    keyed: [Vec<String>; 2],
    keyless: Vec<String>,
    /// The place of the key in which they differ.
    differ: usize,
}

fn run(cli: &str, args: &[String]) -> String {
    let out = Command::new(program(cli)).args(args).output().unwrap();
    assert!(out.status.success(), "{cli} {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn pair(rng: &mut Rng, ran: &mut usize) -> Pair {
    let one = rng.below(6) == 0;
    let w = if one { single(rng) } else { multisig(rng) };
    let differ = rng.below(w.keys.len());
    let mut keys = w.keys.clone();
    keys[differ] = key(w.keys[differ].words, "the other wallet", &w.keys[differ].path);
    let other = Wallet { keys, template: w.template.clone(), ..w };
    let wallets = [w, other];
    let mut md1 = |w: &Wallet, form: &str| {
        let mut v = w.fields();
        v.retain(|(f, _)| *f != "--account");
        v.push(("--md1-form", pick(form)));
        *ran += 1;
        let (code, out, err) =
            run_form(&schema::mnemonic::SCHEMA, "bundle", v, |st| st.slots.rows = w.slots(None));
        assert_eq!(code, 0, "bundle: {err}");
        cards(&out, "md1")
    };
    let keyed = [md1(&wallets[0], "policy"), md1(&wallets[1], "policy")];
    let keyless = md1(&wallets[0], "template");
    let tie = |md1: &[String]| {
        let said = run("md", &[&["inspect".to_string()], md1].concat());
        said.lines().find_map(|l| l.strip_prefix("wallet-tie: ")).expect("a tie").trim().to_string()
    };
    let addresses = [0, 1].map(|i| {
        let w: &Wallet = &wallets[i];
        [0, 1].map(|n| expected(w.network, &w.template, &w.key_args(), n))
    });
    let ties = [tie(&keyed[0]), tie(&keyed[1])];
    Pair { addresses, ties, keyed, keyless, differ, wallets }
}

impl Pair {
    /// Make a card with the `mk encode` form, by any of the fields that name a wallet.
    fn card(&self, rng: &mut Rng, place: Option<usize>, names: &[usize], ran: &mut usize) -> Card {
        let k = place.map_or(&self.wallets[1].keys[self.differ], |p| &self.wallets[0].keys[p]);
        let mut v = vec![
            ("--xpub", text(&k.xpub)),
            ("--origin-fingerprint", text(&k.fingerprint)),
            ("--origin-path", text(&k.path)),
        ];
        let dir = tempfile::tempdir().unwrap();
        for w in names {
            // A policy card is asked whether the key is in it.
            let holds = self.wallets[*w].keys.iter().any(|x| x.xpub == k.xpub);
            match if holds { rng.below(3) } else { 0 } {
                0 => v.push(("--tie", text(&self.ties[*w]))),
                1 => v.extend(rows("--from-md1", &self.keyed[*w])),
                _ => {
                    let file = dir.path().join(format!("policy{w}.txt"));
                    std::fs::write(&file, self.keyed[*w].join("\n")).unwrap();
                    v.push(("--from-md1-set", FlagValue::Path(file.display().to_string())));
                }
            }
        }
        if names.is_empty() {
            v.push(("--untied", FlagValue::Boolean(true)));
        }
        *ran += 1;
        let (code, out, err) = run_form(&schema::mk::SCHEMA, "encode", v, |_| {});
        assert_eq!(code, 0, "mk encode {names:?}: {err}");
        let strings = cards(&out, "mk1");
        let said = run("mk", &[&["inspect".to_string()], &strings[..]].concat());
        let id = said.lines().find_map(|l| l.strip_prefix("chunk_set_id:")).expect("a set id");
        Card {
            place,
            names: names.to_vec(),
            strings,
            id: id.split_whitespace().next().unwrap().to_string(),
        }
    }
}

/// What the window shows after a run: the exit line, and every line of text, with
/// "show stdout" and "show stderr" as `streams` says.
fn screen(argv: &[String], (code, out, err): &(i32, String, String), streams: bool) -> Vec<String> {
    use egui_kittest::kittest::{by, Queryable};
    let (cli, form) = (argv[0].as_str(), argv[1].as_str());
    let tab = mnemonic_gui::app::CliTab::from_bin_name(cli).unwrap();
    let found = || mnemonic_gui::path_detect::Detected::Found("/pinned/tool".into());
    let state = mnemonic_gui::app::AppState {
        mnemonic_detect: found(),
        md_detect: found(),
        ms_detect: found(),
        mk_detect: found(),
        mr_detect: found(),
        mt_detect: found(),
        me_detect: found(),
        active_tab: tab,
    };
    let loaded = mnemonic_gui::persistence::PersistedState {
        show_stdout: streams,
        show_stderr: streams,
        ..Default::default()
    };
    let mut app = mnemonic_gui::app_window::MnemonicGuiApp::new_headless(state, Some(loaded), None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, form.to_string());
    app.set_last_run(mnemonic_gui::runner::RunResult {
        mask: vec![false; argv.len()],
        argv: argv.to_vec(),
        exit_code: Some(*code),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: out.as_bytes().to_vec(),
        stderr: err.as_bytes().to_vec(),
        notes: Vec::new(),
    });
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::Vec2::new(2400.0, 5000.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut mnemonic_gui::app_window::MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    let labels = h.query_all(by()).filter(|n| n.role() == egui::accesskit::Role::Label);
    labels.flat_map(|n| n.value().unwrap_or_default().lines().map(String::from).collect::<Vec<_>>()).collect()
}

const KINDS: [&str; 10] = [
    "right", "untied", "one tied", "foreign key, tied", "foreign key, untied, among tied",
    "foreign key, all untied", "tied to the other wallet", "one missing", "swapped", "one too many",
];

/// The key cards of one kind of set. `own` is the place of the seed, whose card
/// `restore` does not take.
fn draw_set(p: &Pair, kind: &str, rng: &mut Rng, ran: &mut usize) -> Vec<Card> {
    let n = p.wallets[0].keys.len();
    let lucky = rng.below(n);
    let shares = |i: usize| i != p.differ;
    let mut set: Vec<(Option<usize>, Vec<usize>)> = (0..n)
        .map(|i| {
            let foreign = i == p.differ;
            match kind {
                "untied" => (Some(i), vec![]),
                "one tied" => (Some(i), if i == lucky { vec![0] } else { vec![] }),
                "foreign key, tied" if foreign => (None, vec![1]),
                // Some of the shared keys name both wallets.
                "foreign key, tied" if rng.below(4) == 0 => (Some(i), vec![0, 1]),
                "foreign key, untied, among tied" if foreign => (None, vec![]),
                "foreign key, all untied" => (if foreign { None } else { Some(i) }, vec![]),
                "tied to the other wallet" if shares(i) || rng.below(2) == 0 => (Some(i), vec![1]),
                _ => (Some(i), vec![0]),
            }
        })
        .collect();
    match kind {
        "one missing" => {
            set.remove(rng.below(n));
            // Not a set that is right without it, and not always tied.
            if rng.below(3) == 0 {
                set.iter_mut().for_each(|c| c.1.clear());
            }
        }
        "one too many" => set.push((None, if rng.below(2) == 0 { vec![1] } else { vec![] })),
        _ => {}
    }
    let mut out: Vec<Card> = set.into_iter().map(|(k, names)| p.card(rng, k, &names, ran)).collect();
    for i in (1..out.len()).rev() {
        out.swap(i, rng.below(i + 1));
    }
    out
}

/// Counts of what the runs came to.
#[derive(Default, Debug)]
struct Came {
    ran: usize,
    to: std::collections::BTreeMap<String, usize>,
}

/// An address without its first letters and its checksum.
fn core(address: &str) -> &str {
    match address.find('1') {
        Some(i) if address.starts_with("tb1") || address.starts_with("bcrt1") => {
            &address[i + 1..address.len() - 6]
        }
        _ => address,
    }
}

/// One set of cards through the forms that read it.
fn tie_round(round: u64, came: &mut Came, bad: &mut Vec<String>) {
    let rng = &mut Rng(0x7cb2_7ebf ^ (round << 16));
    let p = pair(rng, &mut came.ran);
    let w = &p.wallets[0];
    let n = w.keys.len();
    let kind = match KINDS[round as usize % KINDS.len()] {
        // A set of no card is none.
        "one missing" if n == 1 => "right",
        kind => kind,
    };
    let set = draw_set(&p, kind, rng, &mut came.ran);
    let accept = rng.below(3) == 0;
    let strings: Vec<String> = set.iter().flat_map(|c| c.strings.clone()).collect();
    // Two places exchanged, for the forms that take places. A place per card.
    let mut places: Vec<usize> = set.iter().map(|c| c.place.unwrap_or(p.differ)).collect();
    let swapped = kind == "swapped" && n > 1;
    if swapped {
        places.iter_mut().for_each(|i| *i = [1, 0].get(*i).copied().unwrap_or(*i));
    }

    let tick = || ("--accept-tie-mismatch", FlagValue::Boolean(true));
    // The cards it was given, the command, its exit code and output.
    type Run = (Vec<Card>, Vec<String>, (i32, String, String));
    let mut runs: Vec<Run> = Vec::new();
    for form in ["address", "descriptor"] {
        let mut v = vec![("--network", pick(w.network))];
        v.extend(rows("--from-mk1", &strings));
        if swapped {
            let seats: Vec<String> =
                set.iter().zip(&places).map(|(c, i)| format!("@{i}={}", c.id)).collect();
            v.extend(rows("--seat", &seats));
        }
        v.extend(accept.then(tick));
        let got = run_form(&schema::md::SCHEMA, form, v, |st| st.positionals = p.keyless.clone());
        runs.push((set.clone(), LAST_ARGV.take(), got));
    }
    if n > 1 {
        // The seed of a key that both wallets have; its card is left out.
        let own = (0..n).find(|i| *i != p.differ).unwrap();
        let of_others: Vec<(Card, usize)> =
            set.iter().cloned().zip(places.iter().copied()).filter(|(c, _)| c.place != Some(own)).collect();
        let place_them = swapped || (kind != "one too many" && kind != "one missing" && rng.below(2) == 0);
        let mut v = vec![
            ("--network", pick(w.network)),
            ("--from", text(&format!("phrase={}", w.keys[own].words))),
        ];
        v.extend(rows("--md1", &p.keyless));
        for (c, i) in &of_others {
            let at = if place_them { format!("@{i}=") } else { String::new() };
            v.extend(c.strings.iter().map(|s| ("--cosigner", text(&format!("{at}{s}")))));
        }
        v.extend(accept.then(tick));
        let got = run_form(&schema::mnemonic::SCHEMA, "restore", v, |_| {});
        runs.push((of_others.into_iter().map(|c| c.0).collect(), LAST_ARGV.take(), got));
    }
    {
        let json = rng.below(2) == 0;
        let mut v = w.fields();
        v.retain(|(f, _)| *f != "--account");
        v.push(("--json", FlagValue::Boolean(json)));
        v.extend(rows("--md1", &p.keyed[0]));
        v.extend(rows("--mk1", &strings));
        let got = run_form(&schema::mnemonic::SCHEMA, "verify-bundle", v, |st| st.slots.rows = w.slots(None));
        runs.push((set.clone(), LAST_ARGV.take(), got));
    }
    {
        let c = &set[rng.below(set.len())];
        let mut v = rows("--from-md1", &p.keyed[0]);
        v.push(("--json", FlagValue::Boolean(rng.below(2) == 0)));
        let got = run_form(&schema::mk::SCHEMA, "verify", v, |st| st.positionals = c.strings.clone());
        runs.push((vec![c.clone()], LAST_ARGV.take(), got));
    }
    {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("cards.txt");
        std::fs::write(&file, [&p.keyless[..], &strings[..]].concat().join("\n")).unwrap();
        let v = vec![("--in", FlagValue::Path(file.display().to_string()))];
        let got = run_form(&schema::me::SCHEMA, "bundle", v, |_| {});
        runs.push((set.clone(), LAST_ARGV.take(), got));
    }

    for (given, argv, got) in runs {
        let (cli, form) = (argv[0].as_str(), argv[1].as_str());
        came.ran += 1;
        let (code, out, err) = &got;
        let what = format!("[round {round}] {cli} {form}, {kind}, accept {accept}, {} of {n}", w.scheme);
        let mut fail = |why: &str| {
            let cards: Vec<String> =
                given.iter().map(|c| format!("{:?} names {:?}", c.place, c.names)).collect();
            let (is, ties) = (&p.addresses, &p.ties);
            bad.push(format!("{what}: {why}\n    {cards:?}\n    {ties:?} {is:?}\n    exit {code}\n    {out}\n    {err}"));
        };
        let quiet = screen(&argv, &got, false);
        let shows = |part: &str| quiet.iter().any(|l| l.contains(part));
        let is_address = |t: &&str| ["tb1", "bcrt1", "2", "m", "n"].iter().any(|p| t.starts_with(p)) && t.len() > 30 && t.bytes().all(|b| b.is_ascii_alphanumeric());
        let address = out.split_whitespace().chain(err.split_whitespace()).find(is_address);

        if *code != 0 {
            // Nothing of a wallet beside a refusal that is about the cards.
            let on_cards = err.contains("names ") && err.contains("wallet") || out.contains("mk1_wallet_tie");
            if on_cards && !shows("names ") && !shows("mk1_wallet_tie") {
                fail("the refusal is not on the screen");
            }
            // A program that says no may still name what it compared with.
            if form != "verify-bundle" && out.split_whitespace().any(|t| is_address(&t)) {
                fail("an address beside a refusal");
            }
            *came.to.entry(format!("{cli} {form}: refused")).or_default() += 1;
            continue;
        }

        // The wallet that these keys make: known by its first address, but for the
        // checks, which are on wallet 0.
        let made = match (form, address) {
            ("verify-bundle", _) => Some(0),
            ("verify", _) => Some(0),
            // `me` has no field for the network: it writes a regtest address as signet's,
            // which differs in its first letters and its checksum.
            ("bundle", Some(a)) if w.network == "regtest" && a.starts_with("tb1") => {
                p.addresses.iter().position(|of| of[0].starts_with("bcrt1") && core(&of[0]) == core(a))
            }
            (_, Some(a)) => p.addresses.iter().position(|of| of[0] == *a),
            (_, None) => None,
        };
        if made.is_none() && address.is_none() {
            // `me` plans the plates of a set that lacks a key, and shows no address. It
            // says nothing on ties then, but for two cards of different wallets (5.4).
            let tied: Vec<&Card> = given.iter().filter(|c| !c.names.is_empty()).collect();
            let part = tied.iter().any(|a| tied.iter().any(|b| !a.names.iter().any(|w| b.names.contains(w))));
            if form != "bundle" || !err.contains("missing") {
                fail("exit 0 and no address");
            }
            if part && !(shows("name different wallets") && shows("done, but")) {
                fail("cards of two wallets, and no word on it");
            }
            *came.to.entry(format!("{cli} {form}: a key missing")).or_default() += 1;
            continue;
        }
        // Every card names this wallet, or one does and the others name none.
        let named = made.is_some_and(|m| given.iter().any(|c| c.names.contains(&m)));
        let all_right =
            named && given.iter().all(|c| c.names.is_empty() || c.names.contains(&made.unwrap()));
        // A row of verify-bundle, and mk verify, is on each card by itself.
        let each = matches!(form, "verify-bundle" | "verify") && given.iter().any(|c| c.names.is_empty());
        let plain = shows("exit: 0 — done") && !shows("exit: 0 — done, but");
        if (!all_right || each) && plain {
            fail("a card of another wallet, or a tie that was not compared, and the window says done");
        }
        if !all_right && !quiet.iter().filter(|l| !l.starts_with("exit: ")).any(|l| l.contains("warning: ") || l.contains("another card names") || l.contains("not compared") || l.contains("name different wallets") || l.contains("only its key and path")) {
            fail("no warning on the screen");
        }
        if all_right && !each && !plain && !shows("UNVERIFIED") {
            fail("a warning on a right set");
        }
        if !all_right && matches!(form, "verify-bundle" | "verify") && given.iter().any(|c| c.place.is_none()) {
            fail("a check passed with a key that is not this wallet's");
        }
        // Asked to compare two addresses, the holder sees two, and the wallet's own.
        if let (Some(m), true) = (made, err.contains("first two addresses")) {
            if !p.addresses[m].iter().all(|a| shows(a) || form == "bundle" && shows(core(a))) {
                fail("asked for two addresses, and the window does not show them");
            }
            *came.to.entry(format!("{cli} {form}: two addresses shown")).or_default() += 1;
        }
        let class = if all_right && !each { "right" } else { "warned" };
        *came.to.entry(format!("{cli} {form}: {class}")).or_default() += 1;
        // With the streams shown, nothing is lost either.
        let open = screen(&argv, &got, true);
        for line in err.lines().filter(|l| l.contains("wallet") && l.contains("name")) {
            if !open.iter().any(|l| l == line) {
                fail(&format!("not on the screen: {line}"));
            }
        }
    }
}

/// No set of key cards shows an address or a plain "done" over a card of another
/// wallet without the program's refusal or warning on the screen.
/// `TIE_ROUNDS` runs more sets.
#[test]
fn no_card_of_another_wallet_passes_in_silence() {
    let rounds: u64 = std::env::var("TIE_ROUNDS").map_or(10, |v| v.parse().unwrap());
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(6)) as u64;
    let results: Vec<(Came, Vec<String>)> = std::thread::scope(|s| {
        let work = |t: u64| {
            move || {
                let (mut came, mut bad) = (Came::default(), Vec::new());
                for round in (0..rounds).filter(|r| r % threads == t) {
                    tie_round(round, &mut came, &mut bad);
                }
                (came, bad)
            }
        };
        let running: Vec<_> = (0..threads).map(|t| s.spawn(work(t))).collect();
        running.into_iter().map(|r| r.join().expect("a worker")).collect()
    });
    let mut all = Came::default();
    for (c, _) in &results {
        all.ran += c.ran;
        for (k, n) in &c.to {
            *all.to.entry(k.clone()).or_default() += n;
        }
    }
    let bad: Vec<&String> = results.iter().flat_map(|(_, b)| b).collect();
    println!("{rounds} sets of key cards, {} commands of the forms run, {} differences", all.ran, bad.len());
    for (k, n) in &all.to {
        println!("  {n:5} {k}");
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.iter().take(8).map(|b| b.as_str()).collect::<Vec<_>>().join("\n"));
    assert!(all.ran >= 80, "{}", all.ran);
}

#[test]
fn every_form_leads_to_the_wallets_own_address() {
    let rounds: u64 = std::env::var("FIRST_ADDRESS_ROUNDS").map_or(3, |v| v.parse().unwrap());
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(6)) as u64;
    let (mut ran, mut bad) = (0, Vec::new());
    std::thread::scope(|s| {
        let work = |t: u64| {
            move || {
                let (mut ran, mut bad) = (0, Vec::new());
                for round in (0..rounds).filter(|r| r % threads == t) {
                    one_round(&mut Rng(20261225 ^ (round << 16)), &mut ran, &mut bad);
                }
                (ran, bad)
            }
        };
        let running: Vec<_> = (0..threads).map(|t| s.spawn(work(t))).collect();
        for r in running {
            let (n, b) = r.join().expect("a worker");
            ran += n;
            bad.extend(b);
        }
    });
    println!("{ran} commands of the forms run, {} differences", bad.len());
    assert!(bad.is_empty(), "{} of {ran}:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
    assert!(ran >= 40, "{ran}");
}

/// Key plates of [`MR_CARD`] as in [`MR_PLATES`], but both name the wallet
/// `7cb27ebf`, which their keys do not make (`mk encode --tie 7cb27ebf`, mk 0.25.0).
const MR_FOREIGN: [&str; 2] = [
    "@0=mk1ppqa9xpqpcqhevn7haeutks2lcpue0vssqygrqyqsqygpqyqsqyqgdv8euqqqqqqswutq7j9flqzf92wchsg34q5jhpu7kuxvllvc9drsrxz mk1ppqa9xpphv3pwzuwpyxlz26x2etne6srgugayskd2lkmpd6c3n8xj4ct6gdzy9lranv70kpeelvz2dm9u4fqwjn9ecwmsrfk4fm2a9ryz",
    "@1=mk1pp4svgpqpcqhevn7h7ux3r03lcpue0vssqygrqyqsqygrqyqsqyqgdv8euqqqqqq4t39s0zpt6xlsercwwvc09urz3y02ps55875dz2n433l mk1pp4svgppv57zgcedfm04ek5a9azrvfcrgrw6a7xpthu9a75sngf0cq5ve5a8v2ehj2kremx3xygcqs592df6cxyglgax77z9u9s7e3es6",
];

/// `mr` warns, with exit 0, of key plates that name another wallet: with
/// `--accept-tie-mismatch`, and always in `export`. The window shows the warning
/// above the output, and its exit line is not a plain "done".
#[test]
fn an_mr_run_on_plates_of_another_wallet_is_no_plain_done() {
    if std::env::var_os("MR_BIN").is_none() {
        eprintln!("first_address: SKIP the mr plates: MR_BIN unset");
        return;
    }
    for form in ["address", "member", "export"] {
        let mut v = vec![("--network", pick("signet"))];
        if form == "export" {
            v.push(("--epochs", text("0..0")));
        } else {
            v.extend([
                ("--epoch", FlagValue::Number(0)),
                ("--slot", FlagValue::Number(0)),
                ("--height", FlagValue::Number(270_000)),
                ("--time", FlagValue::Number(1_790_000_000)),
                ("--accept-tip", FlagValue::Boolean(true)),
                ("--accept-tie-mismatch", FlagValue::Boolean(true)),
            ]);
        }
        if form == "address" {
            v.push(("--index", FlagValue::Number(0)));
        }
        v.extend(rows("--keys", &MR_FOREIGN.map(String::from)));
        v.extend(rows("--seat-check", &MR_CHECKS.map(String::from)));
        let got = run_form(&schema::mr::SCHEMA, form, v, |st| st.positionals = vec![MR_CARD.into()]);
        assert_eq!(got.0, 0, "mr {form}: {}", got.2);
        let shown = screen(&LAST_ARGV.take(), &got, false);
        assert!(shown.iter().any(|l| l == mnemonic_gui::tie_note::WARNED), "mr {form}: {shown:#?}");
        let warning = |l: &String| l.contains("key plates of another wallet may be among these");
        assert!(shown.iter().any(warning), "mr {form}: {shown:#?}");
    }
}
