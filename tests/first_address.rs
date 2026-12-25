//! Money check (2026-12-25), the real programs: wallets are drawn at random,
//! typed into the forms, and each form's command is run as Run runs it. The
//! address it leads to is compared with `md address` on a descriptor that this
//! test writes from the wallet, not from the form.
//!
//! `MNEMONIC_BIN`, `MD_BIN`, `MK_BIN` and `MR_BIN` name the programs. The seed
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
const MR_PLATES: [&str; 2] = [
    "@0=mk1qpwq0lpqqsqs464zafeutks2lcpue0vssqygrqyqsqygpqyqsqyqgdv8eajk8446swutq7j9flqzf92wchsg34q5jhpu7mvx0qn28xxlte2x mk1qpwq0lpphv3pwzuwpyxlz26x2etne6srgugayskd2lkmpd6c3n8xj4ct6gdzy9lranv70kpeelvz2dm9u4f8q8lhdgmeld7cu8r5gye7l",
    "@1=mk1qpzlydpqqsqs464za2ux3r03lcpue0vssqygrqyqsqygrqyqsqyqgdv8e7wey5wz4t39s0zpt6xlsercwwvc09urz3y029yz0u70y8puxqys mk1qpzlydppv57zgcedfm04ek5a9azrvfcrgrw6a7xpthu9a75sngf0cq5ve5a8v2ehj2kremx3xygcqs592df30jxmzcwh4vygpa4xkfqa3",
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

    let run = run_form(&schema::mk::SCHEMA, "encode", vec![
        ("--xpub", text(&k.xpub)),
        ("--origin-fingerprint", text(&k.fingerprint)),
        ("--origin-path", text(&k.path)),
        ("--policy-id-stub", text("01020304")),
    ], |_| {});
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
    // has none.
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
