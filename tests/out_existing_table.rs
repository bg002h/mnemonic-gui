//! `schema::out_existing::OUTPUT_ON_EXISTING` against the pinned programs:
//! each row's program is run on an existing file, and the exit status and the
//! file's bytes must say what the row says.
//!
//! Binaries: `<CLI>_BIN`. A program whose variable is unset is skipped with a
//! SKIP line. Inputs are published values only: the BIP-39 "abandon ... about"
//! and "legal winner ... yellow" words, BIP-143's signed example and the
//! toolkit's electrum-decrypt vector.

#![cfg(unix)]

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use mnemonic_gui::schema::out_existing::{OnExisting, OUTPUT_ON_EXISTING, REPLACE_FLAG};

const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const WORDS_2: &str =
    "legal winner thank year wave sausage worth useful legal winner thank yellow";
const TPUB: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
/// The two seats of an `owner-heir` card made from [`WORDS`] and [`WORDS_2`].
const SEATS: [&str; 2] = [
    "@0=[73c5da0a/270028'/1'/0']tpubDCmd3DF5NCwVU66Y91PuGZPQTX2syRoWJ7uKava8bwmUEQii1FbxG3A15or8SqKqRL46RRd2jdy95CkoUNXFZ5e7bqHh4nMQvefXGQ8hC39",
    "@1=[b8688df1/270028'/1'/1']tpubDDBaBg1mkcLSAHWW7W3VH5hHaXpugFPDdvbYM1hXFgsyxsw8HJsuDWaTGkk8JthcLHojk6CZwxoMWq2KfNRcgsctVFjXeh4BoVv4h3YveNa",
];
const PATH_84: &str = "m/84'/1'/0'";
const TEMPLATE: &str = "wpkh(@0/<0;1>/*)";
const TX: &str = concat!(
    "01000000000102fff7f7881a8099afa6940d42d1e7f6362bec38171ea3edf433541db4e4ad969f00000000494830450221008b9d1dc26ba6a9cb62127b027",
    "42fa9d754cd3bebf337f7a55d114c8e5cdd30be022040529b194ba3f9281a99f2b1c0a19c0489bc22ede944ccf4ecbab4cc618ef3ed01eeffffffef51e1",
    "b804cc89d182d279655c3aa89e815b1b309fe287d9b2b55d57b90ec68a0100000000ffffffff02202cb206000000001976a9148280b37df378db99f66f",
    "85c95a783a76ac7a6d5988ac9093510d000000001976a9143bde42dbee7e4dbe6a21b2d50ce2f0167faa815988ac000247304402203609e17b84f6a7d3",
    "0c80bfa610b5b4542f32a8a0d5447a12fb1366d7f01cc44d0220573a954c4518331561406f90300e8f3358f51928d43c212a8caed02de67eebee012102",
    "5476c2e83188368da1ff3e292e7acafcdb3566bb0ad253f62fc70f07aeee635711000000"
);

fn bin(cli: &str) -> Option<String> {
    std::env::var(format!("{}_BIN", cli.to_ascii_uppercase()))
        .ok()
        .filter(|v| !v.is_empty())
}

fn run(dir: &Path, program: &str, args: &[String], stdin: &str) -> Output {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .envs(env_shares(dir))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn {program}: {e}"));
    let mut pipe = child.stdin.take().unwrap();
    // A program that refuses before it reads closes the pipe.
    let _ = pipe.write_all(stdin.as_bytes());
    drop(pipe);
    child.wait_with_output().unwrap()
}

/// `SHARE_<n>` from the file `shares` the recipe wrote, one per line.
fn env_shares(dir: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(dir.join("shares"))
        .unwrap_or_default()
        .lines()
        .enumerate()
        .map(|(i, l)| (format!("SHARE_{i}"), l.to_string()))
        .collect()
}

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| a.to_string()).collect()
}

/// The output lines of one helper run that start with `prefix`.
fn made(dir: &Path, program: &str, args: &[&str], stdin: &str, prefix: &str) -> Vec<String> {
    let o = run(dir, program, &owned(args), stdin);
    assert!(
        o.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    let lines: Vec<String> = String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && l.starts_with(prefix))
        .collect();
    assert!(!lines.is_empty(), "{program} {args:?}: no `{prefix}` line");
    lines
}

fn file(dir: &Path, name: &str, lines: &[String]) -> String {
    let p = dir.join(name);
    std::fs::write(&p, lines.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
    p.to_string_lossy().into_owned()
}

/// The words of one command line that ends in `flag`, and its stdin.
fn recipe(dir: &Path, program: &str, cli: &str, sub: &str, flag: &str, random: bool) -> (Vec<String>, String) {
    let words = || WORDS.to_string();
    let ms1 = || made(dir, program, &["encode", "--phrase", "-"], WORDS, "ms1")[0].replace(' ', "");
    let shares = || made(dir, program, &["split", "--threshold", "2", "--shares", "3", "--phrase", "-"], WORDS, "ms1");
    let (mut args, stdin): (Vec<String>, String) = match (cli, sub) {
        ("mnemonic", "export-wallet") => (owned(&["export-wallet", "--network", "signet", "--scheme", "bip84", "--slot", &format!("@0.xpub={TPUB}"), "--slot", "@0.fingerprint=73c5da0a"]), String::new()),
        ("mnemonic", "restore") => (owned(&["restore", "--from", "phrase=-", "--network", "signet", "--template", "bip84"]), words()),
        ("mnemonic", "electrum-decrypt") => {
            let pw = file(dir, "pw", &["test-password".to_string()]);
            (owned(&["electrum-decrypt", "--ciphertext", "ABEiM0RVZneImaq7zN3u/zY0181f7qAY/NWiVQFLdHE=", "--decrypt-password-file", &pw]), String::new())
        }
        ("mnemonic", "final-word") => (owned(&["final-word", "--from", "phrase=-"]), WORDS.rsplit_once(' ').unwrap().0.to_string()),
        ("mnemonic", "seed-xor-split") => (owned(&["seed-xor", "split", "--from", "phrase=-", "--shares", "2"]), words()),
        ("mnemonic", "seed-xor-combine") => {
            let parts = made(dir, program, &["seed-xor", "split", "--from", "phrase=-", "--shares", "2"], WORDS, "");
            file(dir, "shares", &parts[..2]);
            (owned(&["seed-xor", "combine", "--share", "phrase=@env:SHARE_0", "--share", "phrase=@env:SHARE_1", "--shares", "2"]), String::new())
        }
        ("mnemonic", "seedqr-encode") => (owned(&["seedqr", "encode", "--from", "phrase=-"]), words()),
        ("mnemonic", "seedqr-decode") => {
            let qr = made(dir, program, &["seedqr", "encode", "--from", "phrase=-"], WORDS, "");
            (owned(&["seedqr", "decode", "--from", "seedqr=-"]), qr.last().unwrap().clone())
        }
        ("mnemonic", "slip39-split") => (owned(&["slip39", "split", "--from", "phrase=-", "--group-threshold", "1", "--group", "3,2"]), words()),
        ("mnemonic", "slip39-combine") => {
            let parts: Vec<String> = made(dir, program, &["slip39", "split", "--from", "phrase=-", "--group-threshold", "1", "--group", "3,2"], WORDS, "")
                .into_iter()
                .filter(|l| l.split_whitespace().count() >= 20 && *l == l.to_lowercase())
                .collect();
            file(dir, "shares", &parts[..2]);
            (owned(&["slip39", "combine", "--share", "@env:SHARE_0", "--share", "@env:SHARE_1"]), String::new())
        }
        ("mnemonic", "repair") => {
            let card = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
            (owned(&["repair", "--ms1", "-"]), card.to_string())
        }
        ("md", "encode") => (owned(&["encode", TEMPLATE, "--key", &format!("@0={TPUB}"), "--path", PATH_84, "--network", "signet"]), String::new()),
        ("md", "descriptor") => {
            // `--out` is only for `--emit md1`, from a keyless card and mk1 cards.
            let policy = made(dir, program, &["encode", TEMPLATE, "--path", PATH_84, "--network", "signet"], "", "md1");
            let mk = bin("mk").expect("MK_BIN is needed for the md descriptor row");
            let mk1 = made(dir, &mk, &["encode", "--xpub", TPUB, "--origin-fingerprint", "73c5da0a", "--origin-path", PATH_84, "--from-md1", &policy[0]], "", "mk1");
            let mut a = owned(&["descriptor", &policy[0], "--from-mk1"]);
            a.extend(mk1);
            a.extend(owned(&["--network", "signet", "--emit", "md1"]));
            (a, String::new())
        }
        ("ms", "encode") => (owned(&["encode", "--phrase", "-"]), words()),
        ("ms", "decode") => {
            let card = file(dir, "card", &[ms1()]);
            (owned(&["decode", "--in", &card]), String::new())
        }
        ("ms", "repair") => (owned(&["repair", "--ms1", "-"]), ms1()),
        ("ms", "split") => (owned(&["split", "--threshold", "2", "--shares", "3", "--phrase", "-"]), words()),
        ("ms", "combine") => {
            let s = shares();
            (owned(&["combine", &s[0], &s[1]]), String::new())
        }
        ("ms", "hashlock") if random => (owned(&["hashlock", "--kind", "sha256", "--random"]), String::new()),
        ("ms", "hashlock") => (owned(&["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"]), "correct horse battery staple zoo".to_string()),
        ("mk", "encode") => (owned(&["encode", "--xpub", TPUB, "--origin-fingerprint", "73c5da0a", "--origin-path", PATH_84, "--policy-id-stub", "01020304"]), String::new()),
        ("mr", "export") => {
            let seeds = [file(dir, "seed0", &[words()]), file(dir, "seed1", &[WORDS_2.to_string()])];
            let tip = ["--height", "270000", "--time", "1790000000"];
            let mut create = owned(&["create", "--scheme", "owner-heir", "--network", "signet", "--preset", "classic", "--accept-tip", "--accept-12-word", "1", "--accept-12-word", "2", "--no-other-cards-on-these-paths", "--role", "owner=creator:A", "--role", "kid=heir:H", "--seeds-file", &seeds[0], "--seeds-file", &seeds[1], "--keys", SEATS[0], SEATS[1]]);
            create.extend(owned(&tip));
            let create: Vec<&str> = create.iter().map(String::as_str).collect();
            let card = made(dir, program, &create, "", "mr1");
            let mut a = owned(&["export"]);
            a.extend(card);
            a.extend(owned(&["--network", "signet", "--seeds-file", &seeds[0], "--seeds-file", &seeds[1]]));
            a.extend(owned(&tip));
            (a, String::new())
        }
        ("mt", "encode") => (owned(&["encode", "--offline"]), format!("{TX}\n")),
        ("me", "ndef") => (owned(&["ndef"]), me_md1()[0].clone()),
        ("me", "bundle") => (owned(&["bundle", "--in", &file(dir, "cards", &me_md1())]), String::new()),
        ("me", "seal") => (owned(&["seal", "--in", &file(dir, "cards", &me_md1())]), String::new()),
        ("me", "sysw-pack") => (owned(&["sysw", "pack", "--in", &file(dir, "cards", &me_md1())]), String::new()),
        ("me", "sysw-wipe") => (owned(&["sysw", "wipe"]), String::new()),
        other => panic!("no recipe for {other:?}: a new table row needs one"),
    };
    args.push(flag.to_string());
    (args, stdin)
}

/// The two md1 strings of [`TEMPLATE`] with [`TPUB`] (`md` 0.25.0), for `me`,
/// so its rows do not need `md`.
fn me_md1() -> Vec<String> {
    vec![
        "md1pud2ksgqyq802guyqqcq92pq7gcgphaexpvgw6p56gmdg3vdcf5c3dp55r3h0xmpqec5g8jav59yw0j75d".to_string(),
        "md1pud2ksg8mrq8rzqwugura78ajxxdldjw7qcremsslu7lf938j7ezz82nnyqgp84zgtgadc45le7u6uxr".to_string(),
    ]
}

/// Run `args <file> extra` on an existing file (`old`) or a fresh path; the
/// exit status, the stderr and whether the file holds something new.
fn attempt(program: &str, dir: &Path, args: &[String], stdin: &str, extra: &[&str], existing: bool) -> (i32, String, bool) {
    let target = dir.join("target");
    let _ = std::fs::remove_file(&target);
    if existing {
        file(dir, "target", &["OLD".to_string()]);
    }
    let mut argv = args.to_vec();
    argv.push(target.to_string_lossy().into_owned());
    argv.extend(owned(extra));
    let o = run(dir, program, &argv, stdin);
    let new = std::fs::read(&target).is_ok_and(|b| b != b"OLD\n");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stderr).into_owned(), new)
}

fn check(cli: &str) {
    let Some(program) = bin(cli) else {
        eprintln!("out_existing_table: SKIP {cli}: {}_BIN unset", cli.to_ascii_uppercase());
        return;
    };
    let rows: Vec<_> = OUTPUT_ON_EXISTING.iter().filter(|r| r.cli == cli).collect();
    assert!(!rows.is_empty(), "no table row for {cli}");
    let mut wrong = Vec::new();
    for row in rows {
        let name = format!("{cli} {} {}", row.sub, row.flag);
        let d = tempfile::tempdir().unwrap();
        let (args, stdin) = recipe(d.path(), &program, cli, row.sub, row.flag, false);
        // The recipe is good: a fresh path is written.
        let (code, err, new) = attempt(&program, d.path(), &args, &stdin, &[], false);
        assert!(code == 0 && new, "{name}: fresh path: exit {code}: {err}");
        let (code, err, new) = attempt(&program, d.path(), &args, &stdin, &[], true);
        let never = |code: i32, err: &str, new: bool| code != 0 && !new && err.contains("already exists");
        match row.on {
            OnExisting::Replaces => {
                if !(code == 0 && new) {
                    wrong.push(format!("{name}: says Replaces; exit {code}: {err}"));
                }
            }
            OnExisting::Never => {
                if !never(code, &err, new) {
                    wrong.push(format!("{name}: says Never; exit {code}: {err}"));
                }
            }
            OnExisting::ReplaceFlag { never_with } => {
                if !never(code, &err, new) {
                    wrong.push(format!("{name}: without {REPLACE_FLAG}: exit {code}: {err}"));
                }
                let (code, err, new) = attempt(&program, d.path(), &args, &stdin, &[REPLACE_FLAG], true);
                if !(code == 0 && new) {
                    wrong.push(format!("{name}: with {REPLACE_FLAG}: exit {code}: {err}"));
                }
                for token in never_with {
                    let (mut args, stdin) = recipe(d.path(), &program, cli, row.sub, row.flag, true);
                    let at = args.iter().position(|a| a == "--random").expect("the recipe is a random one");
                    args[at] = token.to_string();
                    for extra in [&[][..], &[REPLACE_FLAG][..]] {
                        let (code, err, new) = attempt(&program, d.path(), &args, &stdin, extra, true);
                        if code == 0 || new {
                            wrong.push(format!("{name} {token} {extra:?}: exit {code}: {err}"));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "table and program differ:\n{}", wrong.join("\n"));
}

#[test]
fn mnemonic_rows_match_the_program() {
    check("mnemonic");
}

#[test]
fn md_rows_match_the_program() {
    check("md");
}

#[test]
fn ms_rows_match_the_program() {
    check("ms");
}

#[test]
fn mk_rows_match_the_program() {
    check("mk");
}

#[test]
fn mr_rows_match_the_program() {
    check("mr");
}

#[test]
fn mt_rows_match_the_program() {
    check("mt");
}

#[test]
fn me_rows_match_the_program() {
    check("me");
}
