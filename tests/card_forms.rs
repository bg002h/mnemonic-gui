//! Linux, with MD_BIN (portable), MD_MINIMAL_BIN (musl), MK_BIN, MS_BIN and MT_BIN pointing at the released
//! programs in pinned-upstream.toml. Run with cargo nextest run --locked
//! --offline --test card_forms --run-ignored only --no-tests=fail --retries 0.
//! The expected command is written by hand. The other side goes through the
//! actual widgets' storage, conditional emitter, private channel plan and runner.
//! Only public test vectors. Do not print inputs, command lines or output.
#![cfg(target_os = "linux")]
mod form_parity_common;

use form_parity_common::{binary, form, logical, Pair};
use mnemonic_gui::{
    form::channels::{self, RunPlan},
    runner::{run_plan, RunResult},
    schema::{md, mk, ms, mt, Schema},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
};
use tempfile::TempDir;

const JSON: Pair = ("--json", "");
const NET: Pair = ("--network", "signet");
const OFF: Pair = ("--offline", "");
const EXACT: Pair = ("--passphrase-exact", "");
const EN: Pair = ("--language", "english");
const GROUP: Pair = ("--group-size", "4");
const SPACE: Pair = ("--separator", "space");
const EXP: Pair = ("--experimental", "");
const POS: &str = "pos";
const CARD: &str = "secret-pos";
const STDIN: &str = "stdin";
const TEMPLATE: &str = "wpkh(@0/<0;1>/*)";
const ORIGIN: &str = "m/84'/1'/0'";
const FP: &str = "73c5da0a";
const NUMS: &str = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0";
const WORDS: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const ZERO: &str = "00000000000000000000000000000000";

// A hand invocation on Linux. One private input per reference command.
// A multi-share paste goes through one pipe, one line per share.
fn hand(binary: &str, verb: &str, fields: &[Pair]) -> RunPlan {
    let mut args = vec![binary.into(), verb.into()];
    let mut positional = Vec::<String>::new();
    let mut input = Vec::<String>::new();
    for &(name, value) in fields {
        match name {
            CARD => {
                if positional.is_empty() {
                    positional.push("-".into())
                }
                input.push(value.into());
            }
            POS => positional.push(value.into()),
            STDIN => input.push(value.into()),
            "--phrase" | "--hex" | "--ms1" | "--passphrase" | "--hashlock-phrase" => {
                args.extend([name.to_string(), "-".into()]);
                input.push(value.into());
            }
            _ => {
                args.push(name.into());
                if !value.is_empty() {
                    args.push(value.into());
                }
            }
        }
    }
    if !positional.is_empty() {
        args.push("--".into());
        args.extend(positional)
    }
    let mut plan = RunPlan::plain(args);
    if !input.is_empty() {
        assert!(
            input.len() == 1 || verb == "combine",
            "two inputs need separate channels"
        );
        plan.stdin = Some(format!("{}\n", input.join("\n")).into_bytes().into());
    }
    plan
}

fn payload(plan: &RunPlan) -> Option<&[u8]> {
    plan.stdin.as_ref().map(|s| {
        s.strip_suffix(b"\r\n")
            .or_else(|| s.strip_suffix(b"\n"))
            .unwrap_or(s)
    })
}

fn run(plan: &RunPlan) -> RunResult {
    run_plan(plan).expect("could not start test program")
}

fn fixture(binary: &str, verb: &str, fields: &[Pair]) -> Value {
    let r = run(&hand(binary, verb, fields));
    assert_eq!(r.exit_code, Some(0), "fixture for {verb}");
    json(&r.stdout)
}
fn json(b: &[u8]) -> Value {
    serde_json::from_slice(b).expect("fixture JSON")
}
fn string(v: &Value) -> &str {
    v.as_str().expect("text field")
}
fn lines(v: &Value) -> String {
    let items = v.as_array().expect("card list");
    assert!(!items.is_empty());
    items.iter().map(string).collect::<Vec<_>>().join("\n")
}

// Defaults in this table that may be suppressed by the form. The reference
// still sends the explicit value to the CLI, so semantic drift remains visible.
fn agrees(schema: &Schema, verb: &str, fields: &[Pair], a: &channels::Assembled) -> bool {
    let mut expected = vec![schema.cli_name.to_string(), verb.into()];
    let mut positional = Vec::new();
    let mut stdin = None;
    for &(k, v) in fields {
        if k == POS || k == CARD {
            positional.push(v.to_string());
            continue;
        }
        if k == STDIN {
            stdin = Some(v);
            continue;
        }
        if matches!(
            (k, v),
            ("--separator", "space")
                | ("--language", "english")
                | ("--chain", "receive")
                | ("--emit", "all")
                | ("--to", "phrase")
                | ("--method", "hardened")
        ) && !a.argv.iter().any(|arg| arg == k)
        {
            continue;
        }
        expected.push(k.into());
        if !v.is_empty() {
            expected.push(v.into());
        }
    }
    if !positional.is_empty() {
        expected.push("--".into());
        expected.extend(positional)
    }
    logical(&expected) == logical(&a.argv) && a.stdin_text.as_ref().map(|s| s.as_str()) == stdin
}

type Files = BTreeMap<String, Vec<u8>>;
fn snapshot(path: &Path, base: &Path, files: &mut Files) {
    if path.is_dir() {
        for e in fs::read_dir(path).unwrap() {
            snapshot(&e.unwrap().path(), base, files)
        }
    } else if path.exists() {
        files.insert(
            path.strip_prefix(base).unwrap().to_str().unwrap().into(),
            fs::read(path).unwrap(),
        );
    }
}
fn capture(plan: &RunPlan, out: Option<&Path>, tmp: &Path, replace: bool) -> (RunResult, Files) {
    if let Some(p) = out {
        assert_eq!(p.parent(), Some(tmp));
        assert!(!p.exists());
        if replace {
            fs::write(p, b"old fixture").unwrap()
        }
    }
    let r = run(plan);
    let mut files = Files::new();
    if let Some(p) = out {
        snapshot(p, tmp, &mut files);
        if p.is_dir() {
            fs::remove_dir_all(p).unwrap()
        } else if p.exists() {
            fs::remove_file(p).unwrap()
        }
    }
    (r, files)
}

// The shares and random preimages differ on every run. Check reconstruction
// or the digest of the actual saved card, on each side independently.
fn variable(binary: &str, verb: &str, r: &RunResult, files: &Files) -> bool {
    let doc = json(&r.stdout);
    let saved = files
        .values()
        .next()
        .map(|b| std::str::from_utf8(b).unwrap().trim());
    if verb == "split" {
        let data = saved
            .map(str::to_owned)
            .unwrap_or_else(|| lines(&doc["shares"]));
        let shares: Vec<_> = data.lines().collect();
        if shares.len() != 3 || doc["k"] != 2 || doc["n"] != 3 {
            return false;
        }
        return [(0, 1), (1, 2), (0, 2)].iter().all(|&(a, b)| {
            let got = fixture(
                binary,
                "combine",
                &[
                    (CARD, shares[a]),
                    (CARD, shares[b]),
                    ("--to", "entropy"),
                    JSON,
                ],
            );
            got["entropy_hex"] == ZERO
        });
    }
    let got = fixture(
        binary,
        "hashlock",
        &[
            (CARD, saved.expect("random card")),
            ("--kind", "sha256"),
            JSON,
            ("--no-engraving-card", ""),
        ],
    );
    doc["digest"].is_string() && got["digest"] == doc["digest"]
}

struct Suite {
    bin: String,
    schema: &'static Schema,
    tmp: TempDir,
    failed: Vec<&'static str>,
    seen: BTreeSet<(&'static str, String)>,
}
impl Suite {
    fn new(schema: &'static Schema) -> Self {
        Self {
            schema,
            bin: binary(schema).expect("set the pinned CLI binary"),
            tmp: tempfile::tempdir().unwrap(),
            failed: vec![],
            seen: BTreeSet::new(),
        }
    }
    fn file(&self, name: &str, data: &str) -> String {
        let p = self.tmp.path().join(name);
        fs::write(&p, data).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o600)).unwrap();
        p.to_str().unwrap().into()
    }
    fn output(&self) -> String {
        self.tmp.path().join("output").to_str().unwrap().into()
    }
    fn row(&mut self, id: &'static str, verb: &'static str, fields: &[Pair], code: i32) {
        let names: Vec<_> = fields.iter().map(|&(k, _)| k).collect();
        eprintln!(
            "row {id} {} {verb} {}",
            self.schema.cli_name,
            names.join(" ")
        );
        let sub = self
            .schema
            .subcommands
            .iter()
            .find(|s| s.name == verb)
            .expect("verb");
        let state = form(sub, fields);
        self.seen.insert((verb, String::new()));
        for &(key, _) in fields {
            self.seen.insert((verb, key.into()));
        }
        let assembled = channels::assemble(self.schema, sub, &state);
        let matches = agrees(self.schema, verb, fields, &assembled);
        let out = fields
            .iter()
            .find(|(k, _)| *k == "--out")
            .map(|p| Path::new(p.1));
        let replace = fields.contains(&("--replace", ""));
        let manual = hand(&self.bin, verb, fields);
        let (reference, files) = capture(&manual, out, self.tmp.path(), replace);
        let mut plan = match channels::plan_for_run(self.schema, sub, &state) {
            Ok(plan) => plan,
            Err(reason) => {
                eprintln!(
                    "{id} REFUSED {} hand={:?}",
                    reason.code, reference.exit_code
                );
                self.failed.push(id);
                return;
            }
        };
        // The same two form checks as the Run button, with no file picker pending.
        use mnemonic_gui::form::conditional::{keys_not_sent, run_block_text};
        if run_block_text(self.schema.cli_name, verb, &state)
            .or_else(|| keys_not_sent(sub, &state, &plan.argv))
            .is_some()
        {
            eprintln!("{id} BLOCKED hand={:?}", reference.exit_code);
            self.failed.push(id);
            return;
        }
        assert_eq!(plan.argv[0], self.schema.cli_name);
        plan.argv[0].clone_from(&self.bin);
        // These fixtures need at most one private pipe. Allow its line
        // terminator to differ, never any of the input bytes.
        let input_matches =
            plan.env.is_empty() && plan.fds.is_empty() && payload(&plan) == payload(&manual);
        let (actual, written) = capture(&plan, out, self.tmp.path(), replace);
        let codes = reference.exit_code == Some(code) && actual.exit_code == Some(code);
        if codes && self.schema.cli_name == "ms" && verb == "derive" {
            check_signet_account(fields, &actual);
        }
        let dynamic = verb == "split"
            || fields
                .iter()
                .any(|(k, _)| matches!(*k, "--random" | "--random-phrase"));
        let equal = if codes && dynamic {
            variable(&self.bin, verb, &reference, &files)
                && variable(&self.bin, verb, &actual, &written)
        } else {
            actual.stdout == reference.stdout
                && files == written
                && (out.is_none() || code != 0 || !written.is_empty())
                && (self.schema.cli_name != "mt" || actual.stderr == reference.stderr)
                && (code == 0 || !actual.stderr.is_empty() || !actual.stdout.is_empty())
        };
        let ok = matches && input_matches && codes && equal;
        if ok && code == 0 {
            form_parity_common::accepted(self.schema, sub);
        }
        eprintln!(
            "{id} {} argv={matches} input={input_matches} gui={:?} hand={:?} output={equal}",
            if ok { "YES" } else { "NO" },
            actual.exit_code,
            reference.exit_code
        );
        if !ok {
            self.failed.push(id)
        }
    }
    fn finish(self) {
        use mnemonic_gui::{
            form::invocation::is_gui_managed_flag,
            schema::{FlagKind, Visibility},
            secrets::flag_is_secret,
        };
        let tool = self.schema.cli_name;
        for sub in self.schema.subcommands {
            assert!(
                self.seen.contains(&(sub.name, String::new())),
                "missing form {}",
                sub.name
            );
            for flag in sub.flags {
                if self.seen.contains(&(sub.name, flag.name.into())) {
                    continue;
                }
                match (tool, flag.name) {
                    // A terminal switch that has no input widget of its own.
                    // Its matching phrase field above drives the private channel.
                    ("ms", "--passphrase-stdin" | "--hashlock-phrase-stdin") => {
                        assert!(flag_is_secret(flag) && matches!(flag.kind, FlagKind::Boolean));
                    }
                    ("mt", "--bitcoin-cli") => {
                        let state = form(sub, &[OFF]);
                        let rules = sub.conditional.expect("offline node rule")(&state);
                        assert!(rules.contains(&(flag.name, Visibility::Disabled)));
                    }
                    (_, "--allow-argv-secret" | "--accept-coin-type-mismatch") => {
                        assert!(is_gui_managed_flag(flag.name))
                    }
                    _ => panic!("missing field {tool} {} {}", sub.name, flag.name),
                }
            }
        }
        assert!(self.failed.is_empty(), "failed rows {:?}", self.failed);
    }
}

// Published BIP39 example, account m/84'/1'/0'.
const ACCOUNT:&str="tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
// Regtest package accepted by Core 32.1. The two transaction fields
// from mt-cli/tests/fixtures/anchor_parent_v1.json at mt-cli-v0.7.0.
const PAYMENT:&str="03000000000102fd345bd241c791c4aa9a574c051606e15aacc60fc7c695453e103ebdeefbd40e0100000000fdffffff99a36315e5251b5679dd64df6db51e658e4f49245163b6b38facf4f7c5c18acb0000000000fdffffff01f0ca052a01000000160014973fa15d47d3b2507645436040bad4abd0981944000247304402201034492595bdc83f4c2ca72f49dfe3ef2c6415f9e79f8c21ecac26935170b1ad022016604b210c105d8c14482737de90ba8567615afc86469b4039f7fd0453e7d476012103b838931c1c2bb76e4eb6d2e3f3ed0b171ce60dac725f6ce0636b98a899e6fc4a00000000";
const PARENT:&str="030000000001011e5a0c472d4b278c7e1855e4ee6145a703ec7ce793971772c11d04d5e03c41bf0000000000fdffffff0200f2052a0100000016001473ff93c90eade0c71d8a225933cf1a7e55be6aca00000000000000000451024e7302473044022017f8bec68586c89d8c4c5147c6ca23e13fc264ec924090dafb619b0545abe46602204307f45a7dea8b7cb2e1a0ba697593be72881da2679f5809ff1cc6b70ae2b5b0012103b838931c1c2bb76e4eb6d2e3f3ed0b171ce60dac725f6ce0636b98a899e6fc4a00000000";

const CHUNK: Pair = ("--chunk-set-id", "abcde");
const SEAT: Pair = ("--seat", "@0=abcde");
const XPUB: Pair = ("--xpub", ACCOUNT);
const PATH: Pair = ("--origin-path", ORIGIN);
const FINGER: Pair = ("--origin-fingerprint", FP);
const UNTIED: Pair = ("--untied", "");
const MD_PATH: Pair = ("--path", ORIGIN);
const MD_FP: Pair = ("--fingerprint", "@0=73c5da0a");
const COMPILER: Pair = ("--context", "tap");
const UNSPENDABLE: Pair = ("--unspendable-key", NUMS);
const CHANGE: Pair = ("--change", "");
const ACCEPT: Pair = ("--accept-tie-mismatch", "");
const ALLOW: Pair = ("--allow-invalid-miniscript", "");
const TM: Pair = ("--template", TEMPLATE);
const ENCODE: Pair = (POS, TEMPLATE);

// The two public Signet accounts in mnemonic-toolkit's cli_convert_account.rs.
const ACCOUNT_3:&str="tpubDC8msFGeGuwnSsiDodPKT5czjv1psTKmAnqF8tmt8cJ8Besyz2KEbSCkA5M2xdvVZfcTWpBohyLzKNVKhDR1ysXy9aoZMVrS56hjFNJCCNR";
fn check_signet_account(fields: &[Pair], r: &RunResult) {
    let doc = json(&r.stdout);
    let account = string(&doc["account_xpub"]);
    let fingerprint = string(&doc["master_fingerprint"]);
    let number = if fields.contains(&("--account", "3")) {
        3
    } else {
        0
    };
    if fields.contains(&EXACT) {
        assert!(account != ACCOUNT_3 && fingerprint != FP);
    } else {
        assert!(account == if number == 0 { ACCOUNT } else { ACCOUNT_3 });
        assert!(fingerprint == FP);
    }
    let md = binary(&md::SCHEMA).unwrap();
    let key = format!("@0={account}");
    let fp = format!("@0={fingerprint}");
    let path = format!("m/84'/1'/{number}'");
    let addresses = fixture(
        &md,
        "address",
        &[
            TM,
            ("--key", &key),
            ("--fingerprint", &fp),
            ("--path", &path),
            NET,
            ("--count", "1"),
            JSON,
        ],
    );
    assert!(
        addresses["network"] == "signet"
            && string(&addresses["addresses"][0]["address"]).starts_with("tb1q")
    );
}

fn cards(md: &str, key: &str) -> Value {
    fixture(
        md,
        "encode",
        &[
            ENCODE,
            ("--key", key),
            MD_FP,
            MD_PATH,
            NET,
            ("--force-chunked", ""),
            JSON,
        ],
    )
}
fn tied(mk: &str, md_file: &str) -> Value {
    fixture(
        mk,
        "encode",
        &[XPUB, FINGER, PATH, ("--from-md1-set", md_file), CHUNK, JSON],
    )
}
fn repeat<'a>(name: &'a str, cards: &'a str, options: &[Pair<'a>]) -> Vec<Pair<'a>> {
    options
        .iter()
        .copied()
        .chain(cards.lines().map(|line| (name, line)))
        .collect()
}

#[test]
#[ignore = "needs released MD_BIN with compiler and MK_BIN"]
fn descriptor_forms() {
    let mut t = Suite::new(&md::SCHEMA);
    let mk = binary(&mk::SCHEMA).unwrap();
    let k = format!("@0={ACCOUNT}");
    let key = ("--key", k.as_str());
    let data = lines(&cards(&t.bin, &k)["chunks"]);
    let file = t.file("descriptor", &data);
    let input = ("--in", file.as_str());
    let template = t.file("template", TEMPLATE);
    let policy = fixture(&t.bin, "encode", &[ENCODE, MD_PATH, NET, JSON]);
    let p = (POS, string(&policy["phrase"]));
    let mk_set = lines(&tied(&mk, &file)["mk1_strings"]);
    let mk_file = t.file("key", &mk_set);
    let from_file = ("--from-mk1-file", mk_file.as_str());
    let desc = format!("wpkh([{FP}/84'/1'/0']{ACCOUNT}/<0;1>/*)");
    let concrete = t.file("concrete", &desc);
    let out = t.output();
    let output = ("--out", out.as_str());
    for (id, verb) in [
        ("md-read", "inspect"),
        ("md-unpack", "decode"),
        ("md-bytecode", "bytecode"),
    ] {
        t.row(id, verb, &[input, JSON], 0);
        t.row(verb, verb, &repeat(POS, &data, &[]), 0);
    }
    t.row(
        "md-encode",
        "encode",
        &[
            ENCODE,
            key,
            MD_FP,
            MD_PATH,
            NET,
            ("--force-chunked", ""),
            JSON,
        ],
        0,
    );
    t.row(
        "md-grouped",
        "encode",
        &[
            ("--in", &template),
            key,
            MD_FP,
            MD_PATH,
            NET,
            GROUP,
            SPACE,
            ("--policy-id-fingerprint", ""),
            EXP,
            output,
        ],
        0,
    );
    t.row(
        "md-policy",
        "encode",
        &[
            ("--from-policy", "pk(@0)"),
            COMPILER,
            UNSPENDABLE,
            NET,
            JSON,
        ],
        0,
    );
    t.row(
        "md-check",
        "verify",
        &[input, TM, key, MD_FP, MD_PATH, NET, EXP],
        0,
    );
    t.row(
        "md-build",
        "compile",
        &[(POS, "pk(@0)"), COMPILER, UNSPENDABLE, JSON],
        0,
    );
    t.row(
        "md-scheme",
        "compose",
        &[
            ("--wrapper", "tr"),
            ("--scheme", "kofn-recovery,2of3,older=26280"),
            ("--unspendable", "nums"),
            JSON,
        ],
        0,
    );
    t.row(
        "md-paths",
        "compose",
        &[
            ("--wrapper", "wsh"),
            ("--spend-path", "1of2"),
            ("--spend-path", "1of1,older=25"),
            ("--md-only", ""),
            EXP,
            JSON,
        ],
        0,
    );
    t.row("md-shape", "shape-key", &[("--descriptor", &desc)], 0);
    t.row("md-card-shape", "shape-key", &repeat(POS, &data, &[]), 0);
    t.row(
        "md-parts",
        "decompose",
        &[(POS, &desc), ("--emit", "keys"), NET],
        0,
    );
    t.row("md-parts-file", "decompose", &[("--in", &concrete), NET], 0);
    t.row(
        "md-address",
        "address",
        &[
            TM,
            key,
            MD_FP,
            MD_PATH,
            NET,
            ("--chain", "1"),
            ("--index", "3"),
            ("--count", "2"),
            EXP,
            ALLOW,
            JSON,
        ],
        0,
    );
    t.row(
        "md-address-file",
        "address",
        &[
            p,
            from_file,
            SEAT,
            NET,
            CHANGE,
            ("--index", "2"),
            ("--count", "3"),
            JSON,
        ],
        0,
    );
    t.row(
        "md-address-keys",
        "address",
        &repeat("--from-mk1", &mk_set, &[p, SEAT, NET, ACCEPT, JSON]),
        0,
    );
    t.row(
        "md-descriptor",
        "descriptor",
        &[
            TM,
            key,
            MD_FP,
            MD_PATH,
            NET,
            ("--verify-against", &file),
            CHANGE,
            ALLOW,
            EXP,
            JSON,
        ],
        0,
    );
    t.row(
        "md-descriptor-file",
        "descriptor",
        &[p, from_file, SEAT, NET, ("--chain", "1"), JSON],
        0,
    );
    t.row(
        "md-descriptor-keys",
        "descriptor",
        &repeat(
            "--from-mk1",
            &mk_set,
            &[
                p,
                SEAT,
                NET,
                ACCEPT,
                ("--emit", "md1"),
                GROUP,
                SPACE,
                output,
            ],
        ),
        0,
    );
    t.row("md-vectors", "vectors", &[output], 0);
    t.row("md-man", "gen-man", &[output], 0);
    t.finish();
}

#[test]
#[ignore = "needs released MD_BIN and MD_MINIMAL_BIN without compiler"]
fn without_compiler() {
    let mut t = Suite::new(&md::SCHEMA);
    t.bin = form_parity_common::named_binary(&md::SCHEMA, "MD_MINIMAL_BIN").unwrap();
    t.row(
        "md-no-compiler",
        "compile",
        &[(POS, "pk(@0)"), COMPILER, UNSPENDABLE, JSON],
        32,
    );
    t.row(
        "md-no-policy",
        "encode",
        &[
            ("--from-policy", "pk(@0)"),
            COMPILER,
            UNSPENDABLE,
            NET,
            JSON,
        ],
        32,
    );
    assert!(t.failed.is_empty());
}

#[test]
#[ignore = "needs released MK_BIN and MD_BIN"]
fn key_forms() {
    let mut t = Suite::new(&mk::SCHEMA);
    let md = binary(&md::SCHEMA).unwrap();
    let data = lines(&cards(&md, &format!("@0={ACCOUNT}"))["chunks"]);
    let file = t.file("descriptor", &data);
    let source = ("--from-md1-set", file.as_str());
    let set = lines(&tied(&t.bin, &file)["mk1_strings"]);
    let mk_file = t.file("key", &set);
    let input = ("--in", mk_file.as_str());
    let record = t.file("batch", &format!("[{FP}/84'/1'/0']{ACCOUNT}\n"));
    let out = t.output();
    let output = ("--out", out.as_str());
    let tie = ("--tie", "1234abcd");
    let short = ("--short-path", "");
    let encoded = fixture(
        &t.bin,
        "encode",
        &[XPUB, FINGER, PATH, short, tie, CHUNK, JSON],
    );
    let other = lines(&encoded["mk1_strings"]);
    let no_tie = fixture(&t.bin, "encode", &[XPUB, FINGER, PATH, UNTIED, JSON]);
    let plain = lines(&no_tie["mk1_strings"]);
    t.row("mk-batch", "encode", &[("--in", &record), UNTIED, JSON], 0);
    t.row(
        "mk-wallet",
        "encode",
        &[XPUB, FINGER, PATH, source, CHUNK, JSON],
        0,
    );
    t.row(
        "mk-wallet-cards",
        "encode",
        &repeat(
            "--from-md1",
            &data,
            &[XPUB, FINGER, PATH, CHUNK, GROUP, SPACE, output],
        ),
        0,
    );
    t.row(
        "mk-short",
        "encode",
        &[XPUB, FINGER, PATH, short, tie, CHUNK, JSON],
        0,
    );
    t.row(
        "mk-private",
        "encode",
        &[
            XPUB,
            PATH,
            UNTIED,
            ("--privacy-preserving", ""),
            ("--path-exact", ""),
            JSON,
        ],
        0,
    );
    t.row("mk-inspect", "inspect", &[input, JSON], 0);
    t.row("mk-decode", "decode", &[input, JSON], 0);
    t.row(
        "mk-check",
        "verify",
        &[input, XPUB, FINGER, PATH, source, JSON],
        0,
    );
    t.row(
        "mk-check-cards",
        "verify",
        &repeat("--from-md1", &data, &[input, XPUB, FINGER, PATH, JSON]),
        0,
    );
    t.row(
        "mk-check-tie",
        "verify",
        &repeat(POS, &other, &[XPUB, FINGER, PATH, tie, JSON]),
        0,
    );
    t.row(
        "mk-check-untied",
        "verify",
        &repeat(POS, &plain, &[XPUB, FINGER, PATH, UNTIED, JSON]),
        0,
    );
    let style = ("--address-type", "p2wpkh");
    t.row(
        "mk-range",
        "address",
        &[
            input,
            NET,
            style,
            ("--range", "3,4"),
            ("--chain", "both"),
            JSON,
        ],
        0,
    );
    t.row(
        "mk-change",
        "address",
        &repeat(
            POS,
            &set,
            &[NET, style, ("--count", "2"), ("--chain", "change"), JSON],
        ),
        0,
    );
    t.row(
        "mk-other",
        "address",
        &repeat(
            POS,
            &other,
            &[NET, style, ("--count", "2"), ("--chain", "change"), JSON],
        ),
        2,
    );
    t.row("mk-child", "derive", &[input, ("--path", "m/1/3"), JSON], 0);
    t.row(
        "mk-index",
        "derive",
        &repeat(POS, &set, &[("--index", "3"), JSON]),
        0,
    );
    t.row("mk-vectors", "vectors", &[("--pretty", ""), output], 0);
    t.row("mk-man", "gen-man", &[output], 0);
    t.finish();
}

const QUIET: Pair = ("--quiet", "");
#[test]
#[ignore = "needs released MT_BIN"]
fn transaction_forms() {
    let mut t = Suite::new(&mt::SCHEMA);
    let parent = t.file("parent", PARENT);
    let payment = t.file("payment", PAYMENT);
    let with_parent = ("--parent", parent.as_str());
    let tx = ("--in", payment.as_str());
    let raw = (STDIN, PAYMENT);
    let out = t.output();
    let reference = run(&hand(&t.bin, "encode", &[OFF, with_parent, raw]));
    assert_eq!(reference.exit_code, Some(0));
    let data = std::str::from_utf8(&reference.stdout).unwrap().trim();
    assert!(!data.is_empty());
    let cards = t.file("cards", data);
    let input = ("--in", cards.as_str());
    let paste = (STDIN, data);
    let verify = ("--transaction", payment.as_str());
    t.row(
        "mt-labels",
        "encode",
        &[
            OFF,
            tx,
            with_parent,
            ("--from", "12345678"),
            ("--to", "34567890"),
            ("--to-label", "Bob"),
            ("--input-value", "0:0"),
            ("--input-value", "1:50"),
            ("--elide-prefix", ""),
            ("--group-size", "6"),
            ("--separator", "\t"),
            QUIET,
        ],
        0,
    );
    t.row("mt-qr", "encode", &[OFF, raw, with_parent, ("--qr", "")], 0);
    // The warning identifies long --out values by argument number.
    // Keep that number identical and compare the entire warning verbatim.
    t.row(
        "mt-save",
        "encode",
        &[
            ("--allow-world-readable", ""),
            OFF,
            ("--out", &out),
            with_parent,
            raw,
        ],
        0,
    );
    t.row("mt-no-parent", "encode", &[OFF, raw], 2);
    t.row("mt-file", "decode", &[OFF, input, JSON], 0);
    t.row("mt-quiet", "decode", &[OFF, paste, QUIET], 0);
    t.row("mt-conflict", "decode", &[OFF, input, QUIET, JSON], 64);
    t.row("mt-verify", "verify", &[OFF, input, verify], 0);
    t.row("mt-verify-paste", "verify", &[OFF, paste, verify], 0);
    t.row("mt-inspect", "inspect", &[OFF, tx, JSON], 0);
    t.row("mt-inspect-cards", "inspect", &[OFF, paste, JSON], 0);
    t.finish();
}

#[test]
#[ignore = "needs released MD_BIN"]
fn command_and_address_controls() {
    let bin = binary(&md::SCHEMA).unwrap();
    let sub = md::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == "address")
        .unwrap();
    let k = format!("@0={ACCOUNT}");
    let fields = [
        TM,
        ("--key", k.as_str()),
        MD_FP,
        MD_PATH,
        NET,
        JSON,
        ("--index", "3"),
        ("--count", "2"),
        CHANGE,
    ];
    let expected = fixture(&bin, "address", &fields);
    assert_eq!(expected["addresses"].as_array().unwrap().len(), 2);
    let mut swapped = fields;
    swapped[6].1 = "2";
    swapped[7].1 = "3";
    for (case, row) in [
        ("same", &fields[..]),
        ("swapped", &swapped[..]),
        ("dropped", &fields[..8]),
    ] {
        let state = form(sub, row);
        let same = agrees(
            &md::SCHEMA,
            "address",
            &fields,
            &channels::assemble(&md::SCHEMA, sub, &state),
        );
        let mut plan = channels::plan_for_run(&md::SCHEMA, sub, &state).unwrap();
        plan.argv[0].clone_from(&bin);
        let r = run(&plan);
        assert_eq!(r.exit_code, Some(0));
        let got = json(&r.stdout);
        assert!(got["addresses"].is_array());
        assert_eq!(case == "same", same, "command control {case}");
        assert_eq!(
            case == "same",
            got["addresses"] == expected["addresses"],
            "address control {case}"
        );
        eprintln!("control {case} argv_equal={same} addresses_equal={same}");
    }
}

const PHRASE: Pair = ("--phrase", WORDS);
const HEX: Pair = ("--hex", ZERO);
const NO_CARD: Pair = ("--no-engraving-card", "");
const REPLACE: Pair = ("--replace", "");
const K: Pair = ("--threshold", "2");
const N: Pair = ("--shares", "3");
const SHA: Pair = ("--kind", "sha256");
const FAST: Pair = ("--method", "sha256");

#[test]
#[ignore = "needs released MS_BIN"]
fn seed_forms() {
    let mut t = Suite::new(&ms::SCHEMA);
    let words = t.file("words", WORDS);
    let phrase_file = ("--in", words.as_str());
    let doc = fixture(&t.bin, "encode", &[PHRASE, EN, NO_CARD, JSON]);
    let ms1 = string(&doc["ms1"]);
    let card = t.file("card", ms1);
    let input = ("--in", card.as_str());
    let paste = (CARD, ms1);
    let out = t.output();
    let output = ("--out", out.as_str());
    t.row(
        "ms-encode",
        "encode",
        &[PHRASE, EN, GROUP, SPACE, JSON, NO_CARD],
        0,
    );
    t.row("ms-from-hex", "encode", &[HEX, JSON, NO_CARD], 0);
    t.row(
        "ms-write",
        "encode",
        &[phrase_file, EN, output, REPLACE, NO_CARD],
        0,
    );
    t.row("ms-inspect", "inspect", &[input, JSON], 0);
    t.row("ms-paste", "inspect", &[paste, JSON], 0);
    t.row("ms-decode", "decode", &[paste, EN, JSON], 0);
    t.row("ms-to-file", "decode", &[input, EN, output, REPLACE], 0);
    t.row("ms-match", "verify", &[input, PHRASE, EN, JSON], 0);
    t.row("ms-check", "verify", &[paste, JSON], 0);
    let mut damaged = ms1.to_string();
    damaged.replace_range(8..9, if &ms1[8..9] == "q" { "p" } else { "q" });
    t.row("ms-repair", "repair", &[("--ms1", &damaged), JSON], 20);
    t.row("ms-intact", "repair", &[input, output, REPLACE], 0);
    // ms names the shared Signet/regtest account serialization "testnet".
    // It selects the coin type and xpub version only. md selects Signet.
    let test_encoding = ("--network", "testnet");
    let bip84 = ("--origin-path", "bip84");
    let third = ("--account", "3");
    t.row(
        "ms-fingerprint",
        "derive",
        &[paste, bip84, test_encoding, JSON],
        0,
    );
    t.row(
        "ms-derive-phrase",
        "derive",
        &[PHRASE, EN, bip84, third, test_encoding, JSON],
        0,
    );
    t.row(
        "ms-derive-hex",
        "derive",
        &[HEX, bip84, third, test_encoding, JSON],
        0,
    );
    // The published BIP39 passphrase example, with the seed in a file.
    t.row(
        "ms-password",
        "derive",
        &[
            input,
            ("--passphrase", "TREZOR"),
            EXACT,
            bip84,
            third,
            test_encoding,
            JSON,
        ],
        0,
    );

    let doc = fixture(&t.bin, "split", &[HEX, K, N, JSON]);
    let shares = lines(&doc["shares"]);
    let share_file = t.file("shares", &shares);
    t.row(
        "ms-split",
        "split",
        &[PHRASE, EN, K, N, GROUP, SPACE, JSON],
        0,
    );
    t.row(
        "ms-split-file",
        "split",
        &[phrase_file, K, N, output, JSON],
        0,
    );
    t.row("ms-split-hex", "split", &[HEX, K, N, JSON], 0);
    t.row(
        "ms-combine",
        "combine",
        &repeat(CARD, &shares, &[("--to", "entropy"), JSON]),
        0,
    );
    t.row(
        "ms-combine-file",
        "combine",
        &[("--in", &share_file), ("--to", "ms1"), output, REPLACE],
        0,
    );

    let bytes = "0".repeat(64);
    let secret = ("--hex", bytes.as_str());
    let pre = fixture(&t.bin, "hashlock", &[secret, SHA, NO_CARD, JSON]);
    let image = string(&pre["preimage_ms1"]);
    let stored = t.file("preimage", image);
    t.row(
        "ms-hash-bytes",
        "hashlock",
        &[secret, SHA, NO_CARD, JSON],
        0,
    );
    t.row(
        "ms-hash-paste",
        "hashlock",
        &[(CARD, image), SHA, NO_CARD, JSON],
        0,
    );
    t.row(
        "ms-hash-read",
        "hashlock",
        &[("--in", &stored), SHA, output, REPLACE, JSON],
        0,
    );
    t.row(
        "ms-hash-phrase",
        "hashlock",
        &[
            ("--hashlock-phrase", "test vector"),
            SHA,
            FAST,
            ("--emit-record", ""),
            GROUP,
            SPACE,
            NO_CARD,
            JSON,
        ],
        0,
    );
    t.row(
        "ms-hash-confirm",
        "hashlock",
        &[
            ("--hashlock-phrase", &bytes),
            ("--phrase-looks-like-digest-ok", ""),
            SHA,
            FAST,
            NO_CARD,
            JSON,
        ],
        0,
    );
    t.row(
        "ms-random",
        "hashlock",
        &[("--random", ""), SHA, output, JSON],
        0,
    );
    t.row(
        "ms-random-words",
        "hashlock",
        &[("--random-phrase", ""), SHA, output, JSON],
        0,
    );
    t.row("ms-vectors", "vectors", &[("--pretty", "")], 0);
    t.row("ms-man", "gen-man", &[output], 0);
    t.finish();
}

// The window reads the executable's own exit scheme. Check the nonzero
// outcomes exercised above against the actual badge logic, with no window.
#[test]
#[ignore = "needs all four released programs and the minimal md build"]
fn nonzero_results_are_not_success_badges() {
    use mnemonic_gui::{
        cli_version::exit_scheme_cached,
        exit_badge::{classify_run, BadgeKind},
    };
    for (schema, name, verb, code, expected) in [
        (
            &md::SCHEMA,
            "MD_MINIMAL_BIN",
            "compile",
            32,
            BadgeKind::Failed,
        ),
        (
            &md::SCHEMA,
            "MD_MINIMAL_BIN",
            "encode",
            32,
            BadgeKind::Failed,
        ),
        (&mk::SCHEMA, "MK_BIN", "address", 2, BadgeKind::Failed),
        (&mt::SCHEMA, "MT_BIN", "encode", 2, BadgeKind::Failed),
        (&mt::SCHEMA, "MT_BIN", "decode", 64, BadgeKind::Failed),
        (&ms::SCHEMA, "MS_BIN", "repair", 20, BadgeKind::VerifyMe),
    ] {
        let path = form_parity_common::named_binary(schema, name).unwrap();
        let scheme = exit_scheme_cached(&path);
        let argv = [schema.cli_name.to_string(), verb.to_owned()];
        let badge = classify_run(&argv, Some(code), None, &scheme, b"");
        assert_eq!(badge.kind, expected, "{name} {verb} {code}");
    }
}
