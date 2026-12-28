//! The one-click wallet run (design/SPEC_gui_one_click_wallet.md §4, §5, §10)
//! against a stand-in `mnemonic`: a shell script that answers from files
//! beside it and logs every call. Published test words only.

#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use mnemonic_gui::one_click::{run, Job, Outcome, CORE_FILE, SPARROW_FILE};
use mnemonic_gui::seed_place::{look, SeedStatus};
use serde_json::{json, Value};

const ABANDON: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const LEGAL: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
const FP: &str = "73c5da0a";
const XPUB: &str = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
const ADDRESS: &str = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

const FAKE: &str = r#"#!/bin/sh
d=$(dirname "$0")
case "$1" in
  --version) key=version ;;
  --help) key=help ;;
  bundle) key=bundle ;;
  verify-bundle) key=verify ;;
  restore) case "$*" in *bitcoin-core*) key=core ;; *) key=sparrow ;; esac ;;
  *) key=other ;;
esac
echo "$key" >> "$d/calls"
env >> "$d/env"
for a in "$@"; do printf '%s\n' "$a" >> "$d/argv"; done
case "$key" in
  version|help) ;;
  *) for a in "$@"; do printf '%s\n' "$a" >> "$d/$key.argv"; done
     cat > "$d/$key.stdin" ;;
esac
if [ "$key" = verify ]; then cat <&3 > "$d/verify.fd3"; fi
if [ -f "$d/$key.sh" ]; then . "$d/$key.sh"; fi
if [ -f "$d/$key.err" ]; then cat "$d/$key.err" >&2; fi
if [ -f "$d/$key.out" ]; then cat "$d/$key.out"; fi
if [ -f "$d/$key.exit" ]; then exit "$(cat "$d/$key.exit")"; fi
exit 0
"#;

/// Written once, before any test spawns: a script still open for writing
/// cannot be run. Each test links to it.
fn script() -> &'static Path {
    static SCRIPT: OnceLock<PathBuf> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("fake-one-click-{}", std::process::id()));
        fs::write(&path, FAKE).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    })
}

fn bundle() -> Value {
    json!({
        "mode": "full", "network": "mainnet", "template": "bip84", "account": 0,
        "origin_path": "m/84'/0'/0'", "master_fingerprint": FP, "multisig": null,
        "ms1": [MS1], "mk1": ["mk1first", "mk1second"], "md1": ["md1only"],
    })
}

fn checks() -> Value {
    let rows: Vec<Value> = [
        "ms1_decode",
        "ms1_entropy_match",
        "mk1_xpub_match",
        "mk1_fingerprint_match",
        "mk1_path_match",
        "md1_xpub_match",
        "md1_origin_match",
    ]
    .iter()
    .map(|n| json!({"name": n, "status": "ok"}))
    .collect();
    json!({"result": "ok", "checks": rows})
}

fn core_payload(xpub: &str) -> String {
    let d = |i: u8| format!("wpkh([{FP}/84'/0'/0']{xpub}/{i}/*)#abcdefgh");
    serde_json::to_string_pretty(&json!([
        {"desc": d(0), "internal": false}, {"desc": d(1), "internal": true},
    ]))
    .unwrap()
}

fn sparrow_payload(xpub: &str) -> String {
    serde_json::to_string_pretty(&json!({
        "network": "mainnet", "policyType": "SINGLE", "scriptType": "P2WPKH",
        "keystores": [{
            "keyDerivation": {"masterFingerprint": FP, "derivationPath": "m/84'/0'/0'"},
            "extendedPublicKey": xpub,
        }],
    }))
    .unwrap()
}

fn restore(xpub: &str, payload: String) -> Value {
    json!({
        "network": "mainnet", "master_fingerprint": FP, "passphrase_applied": false,
        "verification": {"status": "verified"},
        "wallets": [{
            "wallet_type": "bip84", "first_addresses": [ADDRESS],
            "descriptor": format!("wpkh([{FP}/84'/0'/0']{xpub}/<0;1>/*)#abcdefgh"),
        }],
        "import_payload": payload,
    })
}

struct Fake {
    dir: tempfile::TempDir,
}

impl Fake {
    fn new() -> Self {
        let script = script();
        let fake = Fake { dir: tempfile::tempdir().unwrap() };
        std::os::unix::fs::symlink(script, fake.program()).unwrap();
        fs::create_dir(fake.folder()).unwrap();
        fake.seed(ABANDON);
        fake.set("version.out", "mnemonic 0.116.0\n");
        fake.good(XPUB);
        fake
    }
    fn good(&self, xpub: &str) {
        self.answer("bundle", bundle());
        self.answer("verify", checks());
        self.answer("core", restore(xpub, core_payload(xpub)));
        self.answer("sparrow", restore(xpub, sparrow_payload(xpub)));
    }
    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
    fn program(&self) -> PathBuf {
        self.path("mnemonic")
    }
    fn folder(&self) -> PathBuf {
        self.path("out")
    }
    fn seed_file(&self) -> PathBuf {
        self.path("seed.txt")
    }
    fn core(&self) -> PathBuf {
        self.folder().join(CORE_FILE)
    }
    fn sparrow(&self) -> PathBuf {
        self.folder().join(SPARROW_FILE)
    }
    fn seed(&self, words: &str) {
        fs::write(self.seed_file(), format!("{words}\n")).unwrap();
        fs::set_permissions(self.seed_file(), fs::Permissions::from_mode(0o600)).unwrap();
    }
    fn set(&self, name: &str, text: &str) {
        fs::write(self.path(name), text).unwrap();
    }
    fn answer(&self, key: &str, v: Value) {
        self.set(&format!("{key}.out"), &v.to_string());
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap_or_default()
    }
    fn calls(&self) -> Vec<String> {
        self.read("calls").lines().map(str::to_string).collect()
    }
    /// The calls but for the `--help` and `--version` probes.
    fn steps(&self) -> Vec<String> {
        let mut c = self.calls();
        c.retain(|k| k != "help" && k != "version");
        c
    }
    fn job(&self) -> Job {
        Job {
            seed_file: self.seed_file(),
            folder: self.folder(),
            shown: look(&self.seed_file()),
        }
    }
    fn run(&self) -> Outcome {
        self.run_job(&self.job())
    }
    /// Every run is checked: no seed in an argv, the environment, a file
    /// written, a message or the `Debug` text.
    fn run_job(&self, job: &Job) -> Outcome {
        let out = run(job, Ok(self.program()));
        let mut seen = vec![self.read("argv"), self.read("env"), format!("{out:?}")];
        seen.extend(out.error.clone());
        seen.extend(out.warnings.clone());
        seen.extend([self.core(), self.sparrow()].map(|p| fs::read_to_string(p).unwrap_or_default()));
        for text in seen {
            assert_no_words(&text);
        }
        assert!(!format!("{out:?}").contains("ms1"), "Debug shows a field");
        out
    }
    fn no_file(&self) {
        assert!(fs::symlink_metadata(self.core()).is_err(), "Core file written");
        assert!(fs::symlink_metadata(self.sparrow()).is_err(), "Sparrow file written");
    }
}

fn assert_no_words(text: &str) {
    let folded = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for seed in [ABANDON, LEGAL] {
        for w in seed.split(' ').collect::<Vec<_>>().windows(3) {
            assert!(!folded.contains(&w.join(" ")), "seed words in: {text}");
        }
    }
}

const NO_CARDS: &str = " No wallet file was written, and no card is shown.";
const WITH_CARDS: &str = " No wallet file was written. The cards above are made and checked.";
const HIDDEN: &str = "(the program's message is hidden, because it may hold the seed)";

fn step(n: u8, why: &str) -> String {
    let (name, end) = match n {
        1 => ("make the cards", NO_CARDS),
        2 => ("check the cards", NO_CARDS),
        _ => ("write the wallet files", WITH_CARDS),
    };
    let stop = if why.ends_with('.') { "" } else { "." };
    format!("Step {n} of 3 failed ({name}): {why}{stop}{end}")
}

fn unexpected(n: u8, what: &str) -> String {
    step(n, &format!("its answer is not as expected ({what})"))
}

/// The run stopped at step `n` with `error`; nothing later ran, no file.
fn assert_failed(fake: &Fake, out: &Outcome, n: u8, error: &str) {
    assert_eq!(out.error.as_deref(), Some(error));
    fake.no_file();
    assert!(out.files.is_none());
    assert_eq!(out.cards.is_some(), n == 3, "cards at step {n}");
    if n < 3 {
        assert!(!fake.steps().contains(&"core".to_string()), "step 3 ran");
    }
}

#[test]
fn a_good_run() {
    let fake = Fake::new();
    fake.set(
        "bundle.err",
        "note: the card names wallet 24ce9718\nwarning: stdout carries private key material (can spend) - x\nwarning: one thing\n",
    );
    fake.set("verify.err", "warning: one thing\nmd1: UNVERIFIED: another\n");
    let out = fake.run();
    assert_eq!(out.error, None);
    assert_eq!(fake.steps(), ["bundle", "verify", "core", "sparrow"]);
    let argv = |k: &str| fake.read(&format!("{k}.argv")).lines().map(str::to_string).collect::<Vec<_>>();
    let split = |s: &str| s.split(' ').map(str::to_string).collect::<Vec<_>>();
    assert_eq!(
        argv("bundle"),
        split("bundle --network mainnet --scheme bip84 --account 0 --slot @0.phrase=- --json")
    );
    assert_eq!(
        argv("verify"),
        split("verify-bundle --network mainnet --scheme bip84 --account 0 --slot @0.phrase=- --bundle-json /dev/fd/3 --json")
    );
    for (key, format) in [("core", "bitcoin-core"), ("sparrow", "sparrow")] {
        assert_eq!(
            argv(key),
            split(&format!("restore --from phrase=- --network mainnet --scheme bip84 --account 0 --expect-fingerprint {FP} --format {format} --json"))
        );
    }
    for key in ["bundle", "verify", "core", "sparrow"] {
        assert_eq!(fake.read(&format!("{key}.stdin")), format!("{ABANDON}\n"), "{key}");
    }
    assert_eq!(fake.read("verify.fd3"), fake.read("bundle.out"));
    let cards = out.cards.as_ref().unwrap();
    assert_eq!(cards.fingerprint, FP);
    assert_eq!(cards.ms1.as_str(), MS1);
    assert_eq!(cards.mk1, ["mk1first", "mk1second"]);
    assert_eq!(cards.md1, ["md1only"]);
    assert_eq!(out.first_address.as_deref(), Some(ADDRESS));
    assert_eq!(out.warnings, ["warning: one thing", "md1: UNVERIFIED: another"]);
    assert_eq!(out.seed_file, fake.seed_file());
    let files = out.files.as_ref().unwrap();
    assert_eq!((&files.core, &files.sparrow), (&fake.core(), &fake.sparrow()));
    for (path, payload) in [(fake.core(), core_payload(XPUB)), (fake.sparrow(), sparrow_payload(XPUB))] {
        assert_eq!(fs::read_to_string(&path).unwrap(), format!("{payload}\n"));
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }
}

#[test]
fn the_check_must_say_ok_for_every_row() {
    let with = |result: &str, edit: &dyn Fn(&mut Vec<Value>)| {
        let mut v = checks();
        v["result"] = json!(result);
        edit(v["checks"].as_array_mut().unwrap());
        v
    };
    let fail = |rows: &mut Vec<Value>| rows[2]["status"] = json!("fail");
    let says = step(2, "the check says mismatch: mk1_xpub_match");
    for (answer, exit, error) in [
        (with("mismatch", &fail), "1", says.clone()),
        (with("mismatch", &fail), "0", says),
        (with("mismatch", &|_| ()), "1", step(2, "the check says mismatch")),
        (with("ok", &|r| drop(r.remove(2))), "0", unexpected(2, "mk1_xpub_match")),
        (with("ok", &fail), "0", unexpected(2, "mk1_xpub_match")),
        (with("ok", &|r| r[0]["status"] = json!("fail")), "0", unexpected(2, "ms1_decode")),
    ] {
        let fake = Fake::new();
        fake.answer("verify", answer);
        fake.set("verify.exit", exit);
        fake.set("verify.err", "error: not part of this message\n");
        let out = fake.run();
        assert_failed(&fake, &out, 2, &error);
    }
}

#[test]
fn a_step_that_ends_badly_is_named() {
    for (key, n) in [("bundle", 1), ("core", 3), ("sparrow", 3)] {
        let fake = Fake::new();
        fake.set(&format!("{key}.exit"), "2");
        fake.set(&format!("{key}.err"), "error: it\x1b broke.\n");
        let out = fake.run();
        assert_failed(&fake, &out, n, &step(n, "exit 2: error: it broke."));
    }
    let fake = Fake::new();
    fake.set("bundle.sh", "kill -9 $$\n");
    let out = fake.run();
    assert_failed(&fake, &out, 1, &step(1, "the program was stopped"));
    // The program is gone by the time of step 1.
    let fake = Fake::new();
    fake.set("version.sh", "rm \"$0\"\n");
    let out = fake.run();
    assert_failed(&fake, &out, 1, &step(1, "the program could not run (entity not found)"));
}

#[test]
fn an_answer_of_step_1_that_is_not_as_required() {
    let with = |key: &str, v: Option<Value>| {
        let mut b = bundle();
        match v {
            Some(v) => b[key] = v,
            None => drop(b.as_object_mut().unwrap().remove(key)),
        }
        b.to_string()
    };
    for (answer, what) in [
        ("no".to_string(), "JSON"),
        (with("long", Some(json!("x".repeat(4096)))), "length"),
        (with("network", Some(json!("testnet"))), "network"),
        (with("template", Some(json!("bip86"))), "template"),
        (with("account", Some(json!(1))), "account"),
        (with("mode", Some(json!("watch-only"))), "mode"),
        (with("multisig", Some(json!({}))), "multisig"),
        (with("multisig", None), "multisig"),
        (with("origin_path", None), "origin_path"),
        (with("master_fingerprint", Some(json!("73C5DA0A"))), "master_fingerprint"),
        (with("ms1", Some(json!([MS1, MS1]))), "ms1"),
        (with("ms1", None), "ms1"),
        (with("mk1", Some(json!([]))), "mk1"),
        (with("md1", Some(json!(["mk1x"]))), "md1"),
    ] {
        let fake = Fake::new();
        fake.set("bundle.out", &answer);
        let out = fake.run();
        assert_failed(&fake, &out, 1, &unexpected(1, what));
    }
}

#[test]
fn an_answer_of_step_3_that_is_not_as_required() {
    let other = "bc1qother";
    let core = || restore(XPUB, core_payload(XPUB));
    let sparrow = || restore(XPUB, sparrow_payload(XPUB));
    let edit = |mut v: Value, f: &dyn Fn(&mut Value)| {
        f(&mut v);
        v
    };
    let payload = |mut v: Value, from: &str, to: &str| {
        let p = v["import_payload"].as_str().unwrap().replace(from, to);
        v["import_payload"] = json!(p);
        v
    };
    let cases: Vec<(&str, Value, &str)> = vec![
        ("core", edit(core(), &|v| v["network"] = json!("testnet")), "network"),
        ("core", edit(core(), &|v| v["master_fingerprint"] = json!("00000000")), "master_fingerprint"),
        ("sparrow", edit(sparrow(), &|v| v["passphrase_applied"] = json!(true)), "passphrase_applied"),
        ("core", edit(core(), &|v| v["verification"]["status"] = json!("unverified")), "verification.status"),
        ("core", edit(core(), &|v| v["wallets"] = json!([])), "wallets"),
        ("core", edit(core(), &|v| v["wallets"][0]["wallet_type"] = json!("bip86")), "wallets.wallet_type"),
        ("core", edit(core(), &|v| v["wallets"][0]["first_addresses"] = json!(["bc1pother"])), "wallets.first_addresses"),
        ("sparrow", edit(sparrow(), &|v| v["wallets"][0]["first_addresses"] = json!([other])), "wallets.first_addresses"),
        ("sparrow", edit(sparrow(), &|v| v["wallets"][0]["descriptor"] = json!("wpkh(other)")), "wallets.descriptor"),
        ("core", payload(core(), "wpkh(", "pkh("), "import_payload"),
        ("core", payload(core(), "\"internal\": true", "\"internal\": false"), "import_payload"),
        ("sparrow", payload(sparrow(), "P2WPKH", "P2PKH"), "import_payload"),
        ("sparrow", payload(sparrow(), "\"network\"", "\"label\": \"xprv9abc\",\n  \"network\""), "import_payload"),
        ("sparrow", payload(sparrow(), "\"network\"", "\"label\": \"ms1abc\",\n  \"network\""), "import_payload"),
        ("sparrow", payload(sparrow(), "\"network\"", "\"label\": \"abandon abandon abandon\",\n  \"network\""), "import_payload"),
    ];
    for (key, answer, what) in cases {
        let fake = Fake::new();
        fake.answer(key, answer);
        let out = fake.run();
        assert_failed(&fake, &out, 3, &unexpected(3, what));
    }
    // A good xpub can hold `ms1` by chance.
    let fake = Fake::new();
    let chance = XPUB.replace("WdiZ", "Wms1");
    fake.good(&chance);
    assert_eq!(fake.run().error, None);
}

#[test]
fn a_file_that_is_there_stops_before_any_call() {
    for (name, dangling) in [(CORE_FILE, false), (SPARROW_FILE, false), (SPARROW_FILE, true)] {
        let fake = Fake::new();
        let path = fake.folder().join(name);
        if dangling {
            std::os::unix::fs::symlink("/nowhere/at/all", &path).unwrap();
        } else {
            fs::write(&path, "mine").unwrap();
        }
        let out = fake.run();
        let want = format!("{} already exists, and this button never replaces a file. Choose another folder. Nothing was run.", path.display());
        assert_eq!(out.error, Some(want));
        assert!(fake.calls().is_empty());
        if dangling {
            assert_eq!(fs::read_link(&path).unwrap(), Path::new("/nowhere/at/all"));
        } else {
            assert_eq!(fs::read_to_string(&path).unwrap(), "mine");
        }
    }
    let fake = Fake::new();
    fs::remove_dir(fake.folder()).unwrap();
    let out = fake.run();
    let want = format!("The folder {} does not exist. Choose another one. Nothing was run.", fake.folder().display());
    assert_eq!(out.error, Some(want));
    assert!(fake.calls().is_empty());
}

#[test]
fn a_file_that_appears_during_the_run_is_left() {
    let fake = Fake::new();
    fake.set("sparrow.sh", &format!("printf mine > '{}'\n", fake.sparrow().display()));
    let out = fake.run();
    let want = format!("{} appeared during the run and was left as it is.{WITH_CARDS}", fake.sparrow().display());
    assert_eq!(out.error, Some(want));
    assert!(out.cards.is_some() && out.files.is_none());
    assert_eq!(fs::read_to_string(fake.sparrow()).unwrap(), "mine");
    assert!(!fake.core().exists(), "the Core file of this run stayed");
}

#[test]
fn a_seed_file_that_is_refused() {
    let refused = |e: &str| format!("The seed file was refused: {e}.");
    let count = "The seed file holds 11 words. A seed has 12, 15, 18, 21 or 24.";
    let spelled = "Word 3 in the seed file is not in the English word list. Check its spelling; all letters must be small.";
    let wrong = "These words do not belong together: at least one is wrong or in the wrong place. Compare every word with your paper or steel copy. Do not just change the last word: that would make another seed.";
    let misspelled = ABANDON.replacen("abandon abandon abandon", "abandon abandon abandn", 1);
    let eleven = ABANDON.strip_prefix("abandon ").unwrap().to_string();
    let others = |f: &Fake| format!("Other users of this computer can read or change {0}. Run: chmod 600 {0}", f.seed_file().display());
    let write = |f: &Fake, text: &str| fs::write(f.seed_file(), text).unwrap();
    let mode = |f: &Fake, m| fs::set_permissions(f.seed_file(), fs::Permissions::from_mode(m)).unwrap();
    type Case<'a> = (Box<dyn Fn(&Fake) -> String + 'a>, &'a str);
    let cases: Vec<Case<'_>> = vec![
        (Box::new(|f| {
            fs::remove_file(f.seed_file()).unwrap();
            format!("There is no file {}. The ? button beside this one says how to make it.", f.seed_file().display())
        }), "no file"),
        (Box::new(|f| { write(f, ""); refused("that file is empty") }), "empty"),
        (Box::new(|f| {
            write(f, "abandon abandon\nabout\n");
            refused("that file holds more than one line; use a file with a single line")
        }), "two lines"),
        (Box::new(|f| { f.seed(&misspelled); spelled.into() }), "misspelled"),
        (Box::new(|f| { f.seed(&ABANDON.replace("about", "abandon")); wrong.into() }), "last word"),
        (Box::new(|f| { f.seed(&eleven); count.into() }), "11 words"),
        (Box::new(|f| {
            fs::rename(f.seed_file(), f.path("real")).unwrap();
            std::os::unix::fs::symlink(f.path("real"), f.seed_file()).unwrap();
            refused("that is a symbolic link or junction; choose the file itself")
        }), "link"),
        (Box::new(|f| {
            fs::remove_file(f.seed_file()).unwrap();
            fs::create_dir(f.seed_file()).unwrap();
            refused("that is not a regular file")
        }), "directory"),
        (Box::new(|f| { mode(f, 0o644); others(f) }), "0644"),
        (Box::new(|f| { mode(f, 0o640); others(f) }), "0640"),
    ];
    for (make, name) in cases {
        let fake = Fake::new();
        let message = make(&fake);
        let out = fake.run();
        assert_eq!(out.error, Some(format!("{message} Nothing was run.")), "{name}");
        assert_eq!(fake.calls(), ["version"], "{name}");
        assert!(!out.error.unwrap().contains("abandn"));
        fake.no_file();
    }
}

#[test]
fn the_seed_is_read_once() {
    let fake = Fake::new();
    fake.set("bundle.sh", &format!("echo '{LEGAL}' > '{}'\n", fake.seed_file().display()));
    assert_eq!(fake.run().error, None);
    assert_eq!(fs::read_to_string(fake.seed_file()).unwrap(), format!("{LEGAL}\n"));
    for key in ["bundle", "verify", "core", "sparrow"] {
        assert_eq!(fake.read(&format!("{key}.stdin")), format!("{ABANDON}\n"), "{key}");
    }
}

#[test]
fn an_old_or_another_program_reads_no_seed() {
    for (version, why) in [
        ("mnemonic 0.115.0\n", "the `mnemonic` this GUI runs is version 0.115.0, older than the pinned mnemonic 0.116.0"),
        ("md 0.116.0\n", "the `mnemonic` this GUI runs reports itself as `md`, not `mnemonic`"),
    ] {
        let fake = Fake::new();
        fake.set("version.out", version);
        fs::remove_file(fake.seed_file()).unwrap();
        let out = fake.run();
        assert_eq!(out.error, Some(format!("{why}. Install mnemonic 0.116.0 or newer. Nothing was run.")));
        assert_eq!(fake.calls(), ["version"]);
    }
    let fake = Fake::new();
    let missing = "`mnemonic` was not found on the search path. Nothing was run.";
    let out = run(&fake.job(), Err(missing.into()));
    assert_eq!(out.error.as_deref(), Some(missing));
    assert!(fake.calls().is_empty());
}

#[test]
fn a_message_that_may_hold_the_seed_is_hidden() {
    let lines = ABANDON.replace(' ', "\n");
    let tabs = ABANDON.replace(' ', "\t");
    for text in [
        format!("error: bad phrase {ABANDON}\n"),
        format!("{lines}\n"),
        format!("error: {tabs}\n"),
        format!("error: {MS1}\n"),
    ] {
        let fake = Fake::new();
        fake.set("bundle.exit", "2");
        fake.set("bundle.err", &text);
        let out = fake.run();
        assert_failed(&fake, &out, 1, &step(1, &format!("exit 2: {HIDDEN}")));
    }
    let fake = Fake::new();
    fake.set("bundle.err", &format!("warning: {ABANDON}\nwarning: {MS1}\nwarning: kept\n"));
    assert_eq!(fake.run().warnings, ["warning: kept"]);
}

#[test]
fn a_place_that_warns_must_have_been_shown() {
    let fake = Fake::new();
    let SeedStatus::Ready(place) = look(&fake.seed_file()) else {
        panic!("the seed file is not ready")
    };
    if place.warning().is_none() {
        eprintln!("the temporary folder is a safe place: nothing to test here");
        return;
    }
    let job = Job { shown: SeedStatus::Missing, ..fake.job() };
    let out = fake.run_job(&job);
    assert_eq!(out.error.as_deref(), Some("The place of the seed file has changed since the window looked. Read the line beside the button, then press it again. Nothing was run."));
    assert_eq!(fake.calls(), ["version"]);
}
