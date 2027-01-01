//! Form/CLI agreement on public BIP39 fixtures (Signet only). Set MNEMONIC_BIN,
//! ME_BIN and MR_BIN to the pinned executables, then select the ignored tests
//! in this target. No node, hardware or window.
//! Pairs below are the command a person would type, in their own order. The
//! hand side never uses schema defaults, GUI emission or the channel planner.
//! Compare logical tokens before delivery AND run both jobs. Never dump argv,
//! stdout, stderr, input or generated backup material on failure.
#![cfg(target_os = "linux")]
mod form_parity_common;
use form_parity_common::{binary, form, logical, Pair};
use mnemonic_gui::{
    form::{
        channels::{self, RunPlan},
        conditional,
    },
    runner::{run_plan, RunResult},
    schema::{self, Schema},
};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};
use tempfile::TempDir;
const NET: Pair = ("--network", "signet");
const JSON: Pair = ("--json", "");
const EXACT: Pair = ("--passphrase-exact", "");
const PASS: Pair = ("--passphrase", "TREZOR");
const NR: Pair = ("--no-auto-repair", "");
const EN: Pair = ("--language", "english");
const YES: i32 = 0;
const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const SECOND: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
const FROM: Pair = (
    "--from",
    "phrase=abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
);
const SLOT: Pair = (
    "--slot",
    "@0.phrase=abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
);

// Signet owner/heir fixtures from the GUI's first_address test.
const MR_CARD: &str =
    "mr1ppgpq30yd2rzsgg874anyqpqggqpsfs2ye5hdsqyeeuq9uyw0za5zkux3r03w2v8kjwajslmc";
const MR_PLATES: [&str; 2] = [
    "@0=mk1ppycnxpqpcq6dsxh99eutks2lcpue0vssqygrqyqsqygpqyqsqyqgdv8eajk8446swutq7j9flqzf92wchsg34q5jhpu7n39e34mxny2vjvu mk1ppycnxpphv3pwzuwpyxlz26x2etne6srgugayskd2lkmpd6c3n8xj4ct6gdzy9lranv70kpeelvz2dm9u4fzvfngms3m0wtrnqek868fw",
    "@1=mk1pp8qwwpqpcq6dsxh9xux3r03lcpue0vssqygrqyqsqygrqyqsqyqgdv8e7wey5wz4t39s0zpt6xlsercwwvc09urz3y02mg6jh9rct60dadd mk1pp8qwwppv57zgcedfm04ek5a9azrvfcrgrw6a7xpthu9a75sngf0cq5ve5a8v2ehj2kremx3xygcqs592dfns88x9yrhduy6ht9rrkr04",
];
const MR_CHECKS: [&str; 2] = [
    "@0=sc:0033-79b1-95fd-3adc-cdf7-3d82-f247-e4cc",
    "@1=sc:f1b5-5f95-1b7e-a52b-2092-c0e1-9fdf-3fee",
];

// Independent channel choice for the reference command. Only fixture bytes.
// Never pass a typed phrase (even a public vector) to a child as a literal.
fn payload<'a>(k: &str, v: &'a str) -> Option<(&'a str, &'a str)> {
    if matches!(
        k,
        "--phrase"
            | "--passphrase"
            | "--bip38-passphrase"
            | "--decrypt-password"
            | "--ms1"
            | "--secret"
            | "--digits"
    ) {
        return Some(("", v));
    }
    if let Some((head, body)) = v.split_once('=') {
        if matches!(k, "--slot" | "--share" | "--from")
            && matches!(
                head.rsplit('.').next(),
                Some("phrase" | "ms1" | "entropy" | "seedqr" | "xprv" | "wif")
            )
        {
            return Some((&v[..head.len() + 1], body));
        }
    }
    if k == "--share" {
        return Some(("", v));
    }
    None
}

fn hand(bin: &str, verb: &str, pairs: &[Pair]) -> RunPlan {
    let mut plan = RunPlan::plain(vec![bin.into()]);
    plan.argv.extend(verb.split_whitespace().map(String::from));
    let mut pos = vec![];
    for &(k, v) in pairs {
        if k == "pos" {
            pos.push(v.to_string());
            continue;
        }
        if k == "stdin" {
            plan.stdin = Some(format!("{v}\n").into_bytes().into());
            continue;
        }
        if k == "--phrase" && verb == "xpub-search address-of-seed" {
            plan.argv.push("--phrase-stdin".into());
            plan.stdin = Some(format!("{v}\n").into_bytes().into());
            continue;
        }
        if k == "--ms1" && verb.starts_with("xpub-search ") {
            plan.argv.push("--ms1-stdin".into());
            plan.stdin = Some(format!("{v}\n").into_bytes().into());
            continue;
        }
        plan.argv.push(k.into());
        if let Some((prefix, value)) = payload(k, v) {
            let fd = 20 + plan.fds.len() as i32;
            plan.fds
                .push((fd, format!("{value}\n").into_bytes().into()));
            plan.argv.push(format!("{prefix}@fd:{fd}"));
        } else if !v.is_empty() {
            plan.argv.push(v.into())
        }
    }
    if !pos.is_empty() {
        plan.argv.push("--".into());
        plan.argv.extend(pos)
    }
    plan.mask = vec![false; plan.argv.len()];
    plan
}

fn same_job(s: &Schema, verb: &str, fields: &[Pair], a: &channels::Assembled) -> bool {
    let mut expected = vec![s.cli_name.into()];
    expected.extend(verb.split_whitespace().map(String::from));
    let mut pos = vec![];
    let mut stdin = None;
    for &(k, v) in fields {
        if k == "pos" {
            pos.push(v.to_string());
            continue;
        }
        if k == "stdin" {
            stdin = Some(v);
            continue;
        }
        // Only these explicitly selected defaults may be omitted in this table.
        if matches!(
            (k, v),
            ("--separator", "space")
                | ("--language", "english")
                | ("--account", "0")
                | ("--min-lead", "30")
                | ("--select-descriptor", "all")
        ) && !a.argv.iter().any(|w| w == k)
        {
            continue;
        }
        expected.push(k.to_string());
        if !v.is_empty() {
            expected.push(v.to_string())
        }
    }
    if !pos.is_empty() {
        expected.push("--".into());
        expected.extend(pos)
    }
    logical(&expected) == logical(&a.argv) && a.stdin_text.as_ref().map(|t| t.as_str()) == stdin
}

fn json(b: &[u8]) -> Value {
    serde_json::from_slice(b).expect("fixture JSON")
}
fn string(v: &Value) -> &str {
    v.as_str().expect("fixture field")
}

fn fixture(bin: &str, verb: &str, pairs: &[Pair]) -> RunResult {
    let r = run_plan(&hand(bin, verb, pairs)).unwrap();
    assert!(r.exit_code == Some(0), "fixture {verb} {:?}", r.exit_code);
    r
}

fn files(p: &Path) -> BTreeMap<String, Vec<u8>> {
    fn collect(base: &Path, p: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        if p.is_dir() {
            for entry in fs::read_dir(p).unwrap() {
                collect(base, &entry.unwrap().path(), out)
            }
        } else {
            out.insert(
                p.strip_prefix(base).unwrap().display().to_string(),
                fs::read(p).unwrap(),
            );
        }
    }
    let mut result = BTreeMap::new();
    collect(p, p, &mut result);
    result
}
struct Suite<'a> {
    s: &'a Schema,
    bin: String,
    failed: Vec<String>,
    dir: TempDir,
}
impl<'a> Suite<'a> {
    fn new(s: &'a Schema) -> Self {
        Self {
            s,
            bin: binary(s).expect("set the released binary path"),
            failed: Vec::new(),
            dir: tempfile::tempdir().unwrap(),
        }
    }
    fn file(&self, name: &str, bytes: &[u8]) -> String {
        let p = self.dir.path().join(name);
        fs::write(&p, bytes).unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&p, fs::Permissions::from_mode(0o600)).unwrap();
        p.display().to_string()
    }
    fn check(&mut self, id: &str, verb: &str, pairs: &[Pair], code: i32) {
        let sub = self
            .s
            .subcommands
            .iter()
            .find(|s| s.name == verb.replace(' ', "-"))
            .unwrap();
        let state = form(sub, pairs);
        let assembled = channels::assemble(self.s, sub, &state);
        let typed = same_job(self.s, verb, pairs, &assembled);
        // A phrase delivered via --from is not yet measured on verify-bundle.
        // The valid reference job must stay possible and the GUI must fail closed.
        let gated = matches!(id, "verify-pass" | "verify-range");
        let mut plan = match channels::plan_for_run(self.s, sub, &state) {
            Ok(p) => {
                assert!(!gated, "{id}: re-evaluate the newly available channel");
                p
            }
            Err(r) => {
                if gated {
                    assert_eq!(r.code, "no-table-entry");
                    let r = run_plan(&hand(&self.bin, verb, pairs)).unwrap();
                    eprintln!("GATED {id} hand={:?} no-table-entry", r.exit_code);
                    assert_eq!(r.exit_code, Some(if id == "verify-range" { 0 } else { 1 }));
                    return;
                }
                eprintln!("BLOCK {id} {}", r.code);
                self.failed.push(id.into());
                return;
            }
        };
        if conditional::run_block_text(self.s.cli_name, sub.name, &state)
            .or_else(|| conditional::keys_not_sent(sub, &state, &plan.argv))
            .is_some()
        {
            eprintln!("BLOCK {id} form");
            self.failed.push(id.into());
            return;
        }
        assert!(plan.argv[0] == self.s.cli_name);
        plan.argv[0] = self.bin.clone();
        let mut reference = hand(&self.bin, verb, pairs);
        // Both sides get a disposable home, including the inapplicable calibration case.
        for p in [&mut reference, &mut plan] {
            p.env
                .push(("HOME".into(), self.dir.path().display().to_string().into()));
        }
        for p in [&reference, &plan] {
            assert!(!p.argv.iter().any(|v| v == "--allow-argv-secret"
                || v == "main"
                || v == "mainnet"
                || v.contains(SEED)
                || v.contains(SECOND)));
            for &(k, v) in pairs {
                if let Some((_, value)) = payload(k, v) {
                    if value.len() > 4 {
                        assert!(
                            !p.argv.iter().any(|a| a.contains(value)),
                            "{id} private token"
                        );
                    }
                }
            }
        }
        let paths: Vec<_> = pairs
            .iter()
            .filter(|(k, v)| {
                matches!(
                    *k,
                    "--out" | "--json-out" | "--manifest" | "--preview" | "--phrase-out-dir"
                ) && *v != "-"
            })
            .map(|(_, v)| Path::new(v))
            .collect();
        let run = |p: &RunPlan, gui: bool| {
            for path in &paths {
                assert!(path.starts_with(self.dir.path()) && !path.exists())
            }
            if id == "phrase-file" {
                fs::create_dir(paths[0]).unwrap()
            }
            // me refuses a preview directory that does not exist, once it has its helper.
            if id == "preview" {
                fs::create_dir(paths[0]).unwrap()
            }
            let r = if gui {
                mnemonic_gui::runner::run_plan_decoded(p, Path::new(&self.bin))
            } else {
                run_plan(p)
            }
            .expect("start pinned binary");
            let mut outputs = BTreeMap::new();
            for &path in &paths {
                if path.exists() {
                    outputs.insert(path, files(path));
                    if path.is_dir() {
                        fs::remove_dir_all(path).unwrap()
                    } else {
                        fs::remove_file(path).unwrap()
                    }
                }
            }
            (r, outputs)
        };
        let (want, wfiles) = run(&reference, false);
        let (got, gfiles) = run(&plan, true);
        let badge = mnemonic_gui::exit_badge::classify_run(
            &got.argv,
            got.exit_code,
            got.signal,
            &got.exit_scheme,
            &got.stderr,
        );
        if got.exit_code != Some(0) {
            assert!(
                badge.kind != mnemonic_gui::exit_badge::BadgeKind::Plain,
                "{id} concealed failure"
            )
        }
        let ok = got.exit_code == Some(code) && want.exit_code == Some(code);
        if id == "preview" && gfiles.values().all(|x| x.is_empty()) {
            assert!(String::from_utf8_lossy(&got.stderr).contains("preview skipped"));
            eprintln!("SKIP image rendering: preview sidecar unavailable");
        }
        let equivalent = if !ok {
            false
        } else if id == "shares" {
            got.stderr == want.stderr
                && shares_match(&self.bin, "ms-shares", &got.stdout)
                && shares_match(&self.bin, "ms-shares", &want.stdout)
        } else if id == "grouped" {
            got.stderr == want.stderr
                && [&gfiles, &wfiles]
                    .iter()
                    .all(|f| shares_match(&self.bin, "slip39", &f[paths[0]][""]))
        } else if verb == "seal" && code == 0 {
            let l = &gfiles[paths[0]][""];
            let r = &wfiles[paths[0]][""];
            l != r
                && got.stdout == want.stdout
                && !got.stderr.is_empty()
                && !want.stderr.is_empty()
                && seal_layout(l) == seal_layout(r)
        } else {
            got.stdout == want.stdout
                && untimed(&got.stderr) == untimed(&want.stderr)
                && wfiles == gfiles
                && (code == 0 || !got.stderr.is_empty() || !got.stdout.is_empty())
        };
        let good = typed && equivalent;
        if good && code == 0 {
            form_parity_common::accepted(self.s, sub);
        }
        eprintln!(
            "CASE {id} {} {verb:?} form={:?} hand={:?} tokens={typed} out={} err={} files={} {} {}",
            self.s.cli_name,
            got.exit_code,
            want.exit_code,
            got.stdout == want.stdout,
            untimed(&got.stderr) == untimed(&want.stderr),
            wfiles == gfiles,
            if good { "ok" } else { "BAD" },
            pairs.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(",")
        );
        if !good {
            self.failed.push(id.into())
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "cases {}", self.failed.join(","))
    }
}

/// A search prints times it measured, and two runs need not measure the same:
/// `scan complete in 12ms`, `estimated 0.1 s`. Only such a number is left out;
/// every other byte is still compared.
fn untimed(stderr: &[u8]) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(stderr) else {
        return stderr.to_vec();
    };
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        let mut rest = line;
        for (before, units) in [
            ("  scan complete in ", &["ms\n", "s\n"][..]),
            ("estimated ", &[" s to derive;", " s on "][..]),
        ] {
            while let Some(at) = rest.find(before) {
                let (head, tail) = rest.split_at(at + before.len());
                out.push_str(head);
                let digits = tail
                    .find(|c: char| !c.is_ascii_digit() && c != '.')
                    .unwrap_or(tail.len());
                let (number, after) = tail.split_at(digits);
                if number.parse::<f64>().is_err() || !units.iter().any(|u| after.starts_with(u)) {
                    out.push_str(number);
                }
                rest = after;
            }
        }
        out.push_str(rest);
    }
    out.into_bytes()
}

#[test]
fn only_measured_times_may_differ() {
    let done = untimed(b"warning: x\n  scan complete in 12ms\n");
    assert_eq!(done, untimed(b"warning: x\n  scan complete in 48ms\n"));
    for other in [
        &b"warning: y\n  scan complete in 12ms\n"[..],
        b"warning: x\n  scan complete in 12 cards\n",
        b"warning: x\n  scan complete in no time\n",
        b"warning: x\n  scan complete in 12ms",
        b"warning: x\n",
    ] {
        assert_ne!(done, untimed(other));
    }
    let estimate = |derive: &str, memory: &str, scan: &str| {
        untimed(
            format!(
                "estimate: 161 candidate(s), estimated {derive} s to derive; memory estimated \
                 {memory} MB\nscan estimate: 161 candidate(s); estimated {scan} s on 24 thread(s)\n"
            )
            .as_bytes(),
        )
    };
    assert_eq!(estimate("0.0", "1", "0.0"), estimate("0.2", "1", "0.1"));
    assert_ne!(estimate("0.0", "1", "0.0"), estimate("0.0", "2", "0.0"));
    assert_ne!(
        untimed(b"161 candidate(s), estimated 0.0 s to derive;"),
        untimed(b"162 candidate(s), estimated 0.0 s to derive;")
    );
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn wallet_papers() {
    let mut t = Suite::new(&schema::mr::SCHEMA);
    let card = ("pos", MR_CARD);
    let other = ("--card", MR_CARD);
    let h = ("--height", "270000");
    let time = ("--time", "1790000000");
    let tip = ("--accept-tip", "");
    let shape = ("--shape", "0");
    let slot = ("--slot", "0");
    let epoch = ("--epoch", "0");
    let lead = ("--min-lead", "31");
    let k0 = ("--keys", MR_PLATES[0]);
    let k1 = ("--keys", MR_PLATES[1]);
    let sc0 = ("--seat-check", MR_CHECKS[0]);
    let sc1 = ("--seat-check", MR_CHECKS[1]);
    let keys = t.file(
        "keys",
        format!("{}\n{}\n", MR_PLATES[0], MR_PLATES[1]).as_bytes(),
    );
    let file = ("--keys-file", keys.as_str());
    t.check("read", "decode", &[NET, card], YES);
    t.check("units", "units", &[NET, card, shape], YES);
    t.check("preset", "units", &[NET, ("--scheme", "owner-heir")], YES);
    t.check(
        "time",
        "current",
        &[
            NET,
            card,
            h,
            time,
            tip,
            ("--lead", "60d"),
            shape,
            slot,
            lead,
            ("--beyond-horizon", ""),
        ],
        YES,
    );
    t.check(
        "page",
        "procedure",
        &[NET, ("pos", "the-offline-computer")],
        YES,
    );
    t.check(
        "seats",
        "verify",
        &[
            NET,
            card,
            k0,
            k1,
            sc0,
            sc1,
            ("--set-id", "b06b19baa520b11e"),
            ("--digest", "dc724f72e062929b"),
        ],
        YES,
    );
    t.check(
        "member",
        "member",
        &[
            NET,
            card,
            epoch,
            shape,
            slot,
            h,
            time,
            tip,
            lead,
            k0,
            k1,
            sc0,
            sc1,
            ("--as", "md1"),
        ],
        YES,
    );
    t.check(
        "receive",
        "address",
        &[
            NET,
            card,
            epoch,
            slot,
            ("--index", "7"),
            h,
            time,
            tip,
            k0,
            k1,
            sc0,
            sc1,
        ],
        YES,
    );
    t.check(
        "change",
        "address",
        &[
            NET,
            card,
            shape,
            epoch,
            slot,
            ("--index", "9"),
            h,
            time,
            tip,
            file,
            lead,
            sc0,
            sc1,
            ("--change", ""),
        ],
        YES,
    );
    t.check(
        "watch",
        "export",
        &[NET, card, k0, k1, h, time, sc0, sc1],
        YES,
    );
    t.check(
        "loss",
        "lost-or-stolen",
        &[
            NET,
            card,
            ("pos", "@0"),
            h,
            time,
            ("--held", "@1"),
            ("--grown", "none"),
        ],
        YES,
    );
    t.check("fix", "repair", &[NET, card], YES);
    for v in [
        "decode",
        "verify",
        "member",
        "address",
        "current",
        "export",
        "lost-or-stolen",
    ] {
        let mut a = vec![NET, card, other];
        if matches!(
            v,
            "member" | "address" | "current" | "export" | "lost-or-stolen"
        ) {
            a.extend([h, time]);
        }
        if matches!(v, "member" | "address") {
            a.extend([epoch, slot, k0, k1, tip]);
        }
        if v == "address" {
            a.push(("--index", "3"))
        }
        if v == "current" {
            a.push(("--lead", "60d"))
        }
        t.check(
            &format!("duplicate-{v}"),
            v,
            &a,
            if matches!(v, "decode" | "verify" | "current") {
                YES
            } else {
                2
            },
        );
    }
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn fields_must_matter() {
    let s = &schema::mnemonic::SCHEMA;
    let bin = binary(s).expect("set MNEMONIC_BIN");
    let sub = s
        .subcommands
        .iter()
        .find(|c| c.name == "addresses")
        .unwrap();
    let mut f = [
        NET,
        FROM,
        ("--address-type", "p2wpkh"),
        ("--account", "2"),
        ("--count", "3"),
        ("--chain", "change"),
        JSON,
    ];
    let reference = fixture(&bin, "addresses", &f);
    let original = f;
    f[3].1 = "3";
    f[4].1 = "2";
    let dropped = [
        original[0],
        original[1],
        original[2],
        original[3],
        original[4],
        original[6],
    ];
    for bad in [&f[..], &dropped[..]] {
        let state = form(sub, bad);
        assert!(!same_job(
            s,
            "addresses",
            &original,
            &channels::assemble(s, sub, &state)
        ));
        let mut plan = channels::plan_for_run(s, sub, &state).unwrap();
        plan.argv[0] = bin.clone();
        let r = run_plan(&plan).unwrap();
        assert!(r.exit_code == Some(0) && r.stdout != reference.stdout)
    }
}

const B84: Pair = ("--scheme", "bip84");
const TYPE: Pair = ("--address-type", "p2wpkh");
const PUB: &str = "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
fn bundle(bin: &str) -> Value {
    json(
        &fixture(
            bin,
            "bundle",
            &[NET, B84, SLOT, ("--no-engraving-card", ""), JSON],
        )
        .stdout,
    )
}
fn xpub(bin: &str, phrase: &str) -> String {
    let r = fixture(
        bin,
        "convert",
        &[
            NET,
            B84,
            ("--from", &format!("phrase={phrase}")),
            ("--to", "xpub"),
            JSON,
        ],
    );
    string(&json(&r.stdout)["to"][0]["value"]).to_string()
}
fn addr(bin: &str) -> String {
    let r = fixture(bin, "addresses", &[NET, FROM, TYPE, ("--count", "1"), JSON]);
    string(&json(&r.stdout)["addresses"][0]["address"]).to_string()
}
fn cards(value: &Value) -> String {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(string)
        .collect::<Vec<_>>()
        .join(" ")
}
#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn basics() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let addr = addr(&t.bin);
    let x = xpub(&t.bin, SEED);
    let from = format!("xpub={x}");
    let out = t.dir.path().join("result");
    let dst = out.to_str().unwrap();
    let pot = ("--json-out", dst);
    t.check(
        "addr",
        "addresses",
        &[
            NET,
            FROM,
            TYPE,
            ("--account", "2"),
            ("--count", "3"),
            ("--chain", "change"),
            PASS,
            EXACT,
            EN,
            JSON,
            NR,
        ],
        YES,
    );
    t.check(
        "range",
        "addresses",
        &[
            NET,
            ("--from", &from),
            TYPE,
            ("--range", "2,4"),
            ("--chain", "both"),
        ],
        YES,
    );
    t.check("decode", "decode-address", &[("pos", &addr), JSON, NR], YES);
    t.check(
        "convert",
        "convert",
        &[
            NET,
            FROM,
            ("--to", "xpub"),
            ("--to", "fingerprint"),
            B84,
            ("--account", "2"),
            EN,
            EXACT,
            PASS,
            NR,
            JSON,
        ],
        YES,
    );
    t.check(
        "to-address",
        "convert",
        &[
            NET,
            FROM,
            ("--to", "address"),
            ("--path", "m/84h/1h/0h/0/0"),
            ("--script-type", "p2wpkh"),
            JSON,
        ],
        YES,
    );
    t.check(
        "to-card",
        "convert",
        &[
            NET,
            FROM,
            ("--to", "ms1"),
            ("--separator", "space"),
            ("--group-size", "4"),
            NR,
        ],
        YES,
    );
    t.check(
        "derive",
        "derive-child",
        &[
            NET,
            FROM,
            ("--application", "hex"),
            ("--length", "32"),
            ("--index", "3"),
            EN,
            PASS,
            EXACT,
            NR,
        ],
        YES,
    );
    t.check(
        "dice",
        "derive-child",
        &[
            NET,
            FROM,
            ("--application", "dice"),
            ("--dice-sides", "6"),
            ("--length", "8"),
            ("--index", "9"),
        ],
        YES,
    );
    t.check(
        "final",
        "final-word",
        &[
            (
                "--from",
                &format!("phrase={}", SEED.rsplit_once(' ').unwrap().0),
            ),
            EN,
            pot,
            NR,
        ],
        YES,
    );
    t.check(
        "receiver",
        "silent-payment",
        &[
            NET,
            ("--secret", SEED),
            PASS,
            EXACT,
            ("--label", "1"),
            ("--label", "3"),
            ("--account", "4"),
            ("--change-address", ""),
            JSON,
            NR,
        ],
        YES,
    );
    t.check(
        "public",
        "nostr",
        &[NET, ("--pubkey", PUB), ("--all-script-types", ""), JSON, NR],
        YES,
    );
    t.check(
        "message",
        "verify-message",
        &[
            ("--address", &addr),
            ("--format", "bip322"),
            ("--message", "hello"),
            ("--signature", "AA=="),
            JSON,
            NR,
        ],
        1,
    );
    t.check(
        "nonce-record",
        "verify-nonce",
        &[
            FROM,
            PASS,
            EXACT,
            EN,
            ("--psbt", "70736274ff"),
            ("--input", "0"),
            ("--variant", "rfc6979"),
            ("--show-nonce", ""),
            ("--no-explain", ""),
            JSON,
            NR,
        ],
        32,
    );
    t.check(
        "nonce-pair",
        "verify-nonce",
        &[
            FROM,
            ("--unsigned-psbt", "70736274ff"),
            ("--signed-tx", "01000000"),
            ("--origin-path", "m/84h/1h/0h/0/0"),
        ],
        32,
    );
    t.check(
        "cipher",
        "electrum-decrypt",
        &[
            ("--ciphertext", "AA=="),
            ("--decrypt-password", "TREZOR"),
            pot,
            NR,
        ],
        2,
    );
    t.check("manual", "gen-man", &[("--out", dst), NR], YES);
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn backups() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let b = bundle(&t.bin);
    let mk = cards(&b["mk1"]);
    let ms = string(&b["ms1"][0]);
    let ms1 = ("--ms1", ms);
    let out = t.dir.path().join("data");
    let dst = out.to_str().unwrap();
    let pot = ("--json-out", dst);
    t.check(
        "bundle",
        "bundle",
        &[
            NET,
            B84,
            SLOT,
            ("--account", "2"),
            ("--self-check", ""),
            ("--no-engraving-card", ""),
            ("--md1-form", "template"),
            EN,
            PASS,
            EXACT,
            JSON,
            NR,
        ],
        YES,
    );
    let mut ordered = vec![NET, B84, SLOT, ms1, ("--account", "0"), JSON, NR];
    for (k, field) in [("--mk1", "mk1"), ("--md1", "md1")] {
        ordered.extend(b[field].as_array().unwrap().iter().map(|v| (k, string(v))))
    }
    t.check("verify", "verify-bundle", &ordered, YES);
    let mut parts = ordered[7..].to_vec();
    parts.extend([ms1, JSON, NR]);
    t.check(
        "cards",
        "inspect",
        &[parts.as_slice(), &[("--reveal-secret", "")]].concat(),
        YES,
    );
    t.check(
        "repair",
        "repair",
        &[
            parts.as_slice(),
            &[("--max-indel", "1"), ("--max-subst", "1")],
        ]
        .concat(),
        YES,
    );
    t.check(
        "words",
        "word-card",
        &[
            ("--from", &mk),
            ("--integrity-bits", "40"),
            ("--parity-pct", "20"),
            JSON,
            NR,
        ],
        YES,
    );
    t.check(
        "xor",
        "seed-xor split",
        &[
            FROM,
            ("--shares", "2"),
            ("--deterministic-from-master", ""),
            pot,
            EN,
            NR,
        ],
        YES,
    );
    let vector = |verb: &str, args: &[Pair]| {
        let mut p = args.to_vec();
        p.push(pot);
        fixture(&t.bin, verb, &p);
        let result = json(&fs::read(dst).unwrap());
        fs::remove_file(dst).unwrap();
        result
    };
    let xor = vector(
        "seed-xor split",
        &[FROM, ("--shares", "2"), ("--deterministic-from-master", "")],
    );
    let qr = vector("seedqr encode", &[FROM, ("--variant", "compact")]);
    let grouped = [
        FROM,
        ("--group", "3,2"),
        ("--group-threshold", "1"),
        ("--iteration-exponent", "1"),
        PASS,
        EXACT,
    ];
    let slip = vector("slip39 split", &grouped);
    let s = &slip["groups"][0]["shares"];
    let shares = json(
        &fixture(
            &t.bin,
            "ms-shares split",
            &[FROM, ("--threshold", "2"), ("--shares", "3"), JSON],
        )
        .stdout,
    );
    t.check(
        "xor-in",
        "seed-xor combine",
        &[
            ("--share", &format!("phrase={}", string(&xor["shares"][0]))),
            ("--share", &format!("phrase={}", string(&xor["shares"][1]))),
            ("--shares", "2"),
            EN,
            pot,
            NR,
        ],
        YES,
    );
    t.check(
        "qr",
        "seedqr encode",
        &[FROM, ("--variant", "compact"), pot, NR],
        YES,
    );
    t.check(
        "qr-in",
        "seedqr decode",
        &[
            ("--from", &format!("seedqr={}", string(&qr["digits"]))),
            ("--variant", "compact"),
            pot,
            NR,
        ],
        YES,
    );
    t.check(
        "digits",
        "seedqr decode",
        &[
            ("--digits", string(&qr["digits"])),
            ("--variant", "compact"),
        ],
        YES,
    );
    t.check(
        "grouped",
        "slip39 split",
        &[grouped.as_slice(), &[EN, pot, NR]].concat(),
        YES,
    );
    t.check(
        "grouped-in",
        "slip39 combine",
        &[
            ("--share", string(&s[1])),
            ("--share", string(&s[0])),
            ("--to", "phrase"),
            PASS,
            EXACT,
            EN,
            pot,
            NR,
        ],
        YES,
    );
    let layout = [
        ("--group-size", "4"),
        ("--separator", "space"),
        EN,
        NR,
        JSON,
    ];
    t.check(
        "shares",
        "ms-shares split",
        &[
            &[FROM, ("--threshold", "2"), ("--shares", "3")][..],
            &layout,
        ]
        .concat(),
        YES,
    );
    t.check(
        "shares-in",
        "ms-shares combine",
        &[
            &[
                ("--share", string(&shares["shares"][2])),
                ("--share", string(&shares["shares"][0])),
                ("--to", "ms1"),
            ][..],
            &layout,
        ]
        .concat(),
        YES,
    );
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn policies() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let x = xpub(&t.bin, SEED);
    let x2 = xpub(&t.bin, SECOND);
    let slot = format!("@0.xpub={x}");
    let key = format!("[73c5da0a/84h/1h/0h]{x}");
    let next = format!("[b8688df1/84h/1h/0h]{x2}");
    let desc = format!("wpkh({key}/<0;1>/*)");
    let single = "wpkh([73c5da0a/84h/1h/0h]@0/<0;1>/*)";
    let spec = t.file("template", single.as_bytes());
    let out = t.dir.path().join("export");
    let dst = out.to_str().unwrap();
    let export = [
        NET,
        B84,
        ("--slot", slot.as_str()),
        ("--slot", "@0.fingerprint=73c5da0a"),
        ("--slot", "@0.path=m/84'/1'/0'"),
    ];
    let core = fixture(&t.bin, "export-wallet", &export);
    let blob = t.file("core", &core.stdout);
    t.check(
        "core",
        "export-wallet",
        &[
            export.as_slice(),
            &[
                ("--timestamp", "1700000000"),
                ("--range", "3,8"),
                ("--bitcoin-core-version", "26"),
                ("--out", dst),
                NR,
            ],
        ]
        .concat(),
        YES,
    );
    t.check(
        "watch-list",
        "export-wallet",
        &[
            export.as_slice(),
            &[("--format", "bitcoin-core-addresses"), ("--count", "3")],
        ]
        .concat(),
        YES,
    );
    t.check(
        "import",
        "import-wallet",
        &[
            NET,
            ("--blob", &blob),
            ("--format", "bitcoin-core"),
            ("--select-descriptor", "0"),
            JSON,
            NR,
        ],
        YES,
    );
    t.check(
        "again",
        "restore",
        &[
            NET,
            FROM,
            B84,
            ("--account", "0"),
            ("--count", "2"),
            ("--expect-fingerprint", "73c5da0a"),
            ("--expect-xpub", &x),
            EN,
            NR,
            JSON,
        ],
        YES,
    );
    t.check(
        "again-pass",
        "restore",
        &[
            NET,
            FROM,
            B84,
            ("--format", "descriptor"),
            ("--account", "2"),
            PASS,
            EXACT,
            ("--out", dst),
        ],
        YES,
    );
    t.check(
        "tree",
        "build-descriptor",
        &[
            NET,
            ("--scheme", "simple-timelocked-inheritance"),
            ("--key", &key),
            ("--recovery-key", &next),
            ("--older", "144"),
            ("--format", "descriptor"),
            JSON,
            NR,
        ],
        YES,
    );
    let tree = [
        NET,
        ("--scheme", "simple-timelocked-inheritance"),
        ("--key", &key),
        ("--recovery-key", &next),
        ("--older", "144"),
        ("--emit-spec", ""),
    ];
    let spec_json = t.file("tree", &fixture(&t.bin, "build-descriptor", &tree).stdout);
    t.check(
        "tree-file",
        "build-descriptor",
        &[
            NET,
            ("--spec", &spec_json),
            ("--format", "bip388"),
            ("--allow", "repeated-keys"),
        ],
        YES,
    );
    t.check("tree-out", "build-descriptor", &tree, YES);
    t.check(
        "hash",
        "build-descriptor",
        &[
            NET,
            ("--scheme", "hashlock-gated"),
            ("--key", &key),
            ("--recovery-key", &next),
            ("--older", "144"),
            ("--hash", &"00".repeat(32)),
            JSON,
        ],
        YES,
    );
    let third = format!(
        "[28645006/84h/1h/0h]{}",
        xpub(
            &t.bin,
            "letter advice cage absurd amount doctor acoustic avoid letter advice cage above"
        )
    );
    let fourth = format!(
        "[3f635a63/84h/1h/0h]{}",
        xpub(&t.bin, "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong")
    );
    t.check(
        "decay",
        "build-descriptor",
        &[
            NET,
            ("--scheme", "decaying-multisig"),
            ("--key", &key),
            ("--key", &next),
            ("--threshold", "2"),
            ("--recovery-key", &third),
            ("--recovery-threshold", "1"),
            ("--older", "144"),
            ("--recovery-older", "288"),
            ("--final-key", &fourth),
            ("--after", "1560000"),
            JSON,
        ],
        2,
    );
    t.check(
        "spec-schema",
        "build-descriptor",
        &[NET, ("--spec-schema", "")],
        YES,
    );
    t.check(
        "cost",
        "compare-cost",
        &[
            ("--miniscript", "or_b(pk(A),s:pk(B))"),
            ("--feerate", "2.3"),
            ("--max-conditions", "16"),
            JSON,
            NR,
        ],
        YES,
    );
    t.check(
        "cost-desc",
        "compare-cost",
        &[("--descriptor", &format!("wsh(pk(02{PUB}))"))],
        YES,
    );
    t.check(
        "custom",
        "bundle",
        &[
            NET,
            ("--descriptor", single),
            SLOT,
            ("--untied", ""),
            ("--no-engraving-card", ""),
            JSON,
        ],
        YES,
    );
    t.check(
        "spec-file",
        "bundle",
        &[
            NET,
            ("--descriptor-file", &spec),
            SLOT,
            ("--privacy-preserving", ""),
            ("--group-size", "4"),
            ("--separator", "space"),
            ("--no-engraving-card", ""),
        ],
        YES,
    );
    t.check(
        "multi",
        "bundle",
        &[
            NET,
            ("--scheme", "wsh-sortedmulti"),
            ("--threshold", "2"),
            ("--multisig-path-family", "bip48"),
            ("--account", "2"),
            SLOT,
            ("--slot", &format!("@1.phrase={SECOND}")),
            ("--path-exact", ""),
            ("--md1-form", "template-with-fingerprints"),
            ("--no-engraving-card", ""),
            JSON,
        ],
        YES,
    );
    let imported = fixture(
        &t.bin,
        "import-wallet",
        &[NET, ("--format", "bitcoin-core"), ("--blob", &blob), JSON],
    );
    let envelope = t.file("envelope", &imported.stdout);
    t.check(
        "from-core",
        "export-wallet",
        &[
            NET,
            ("--from-import-json", &envelope),
            ("--from-import-json-index", "0"),
            ("--format", "descriptor"),
        ],
        YES,
    );
    t.check(
        "from-envelope",
        "bundle",
        &[
            NET,
            ("--import-json", &envelope),
            ("--import-json-index", "0"),
            JSON,
            ("--no-engraving-card", ""),
        ],
        YES,
    );
    t.check(
        "bsms",
        "export-wallet",
        &[
            export.as_slice(),
            &[
                ("--format", "bsms"),
                ("--bsms-form", "2-line"),
                ("--path-exact", ""),
            ],
        ]
        .concat(),
        YES,
    );
    let bsms = t.file(
        "bsms",
        &fixture(
            &t.bin,
            "export-wallet",
            &[export.as_slice(), &[("--format", "bsms")]].concat(),
        )
        .stdout,
    );
    t.check(
        "round1",
        "import-wallet",
        &[
            NET,
            ("--blob", &bsms),
            ("--format", "bsms"),
            ("--bsms-round1", &bsms),
            ("--bsms-verify-strict", ""),
            JSON,
        ],
        2,
    );
    t.check(
        "token",
        "import-wallet",
        &[
            NET,
            ("--blob", &bsms),
            ("--format", "bsms"),
            ("--bsms-encryption-token", &bsms),
            JSON,
        ],
        2,
    );
    let mut slots = vec![
        NET,
        ("--scheme", "tr-sortedmulti-a"),
        ("--threshold", "1"),
        ("--taproot-internal-key", "@0"),
        ("--multisig-path-family", "bip87"),
        ("--account", "1"),
        ("--format", "descriptor"),
    ];
    let other = format!("@1.xpub={x2}");
    slots.extend_from_slice(&export[2..]);
    slots.extend([
        ("--slot", other.as_str()),
        ("--slot", "@1.fingerprint=b8688df1"),
        ("--slot", "@1.path=m/84'/1'/0'"),
    ]);
    t.check("taproot", "export-wallet", &slots, YES);
    t.check(
        "policy",
        "export-wallet",
        &[
            NET,
            ("--descriptor", &desc),
            ("--format", "bip388"),
            ("--wallet-name", "Signet"),
            ("--allow", "repeated-keys"),
        ],
        YES,
    );
    t.finish()
}

// The target is the very same published vector. No unknown input or search corpus.
#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn known_paths() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let x = xpub(&t.bin, SEED);
    let address = addr(&t.bin);
    let desc = format!("wpkh([73c5da0a/84h/1h/0h]{x}/<0;1>/*)");
    let b = bundle(&t.bin);
    let ms = string(&b["ms1"][0]);
    let target = ("--target-xpub", x.as_str());
    let address = ("--target-address", address.as_str());
    let path = ("--add-path", "m/84'/1'/account'");
    let phrase = ("--phrase", SEED);
    let n = ("--number-of-accounts", "1");
    let gap = ("--gap-limit", "2");
    let external = ("--external-only", "");
    t.check(
        "known-account",
        "xpub-search path-of-xpub",
        &[NET, phrase, EN, target, n, path, NR, JSON],
        YES,
    );
    t.check(
        "known-policy",
        "xpub-search account-of-descriptor",
        &[NET, phrase, EN, ("--descriptor", &desc), n, path, NR, JSON],
        YES,
    );
    t.check(
        "known-address",
        "xpub-search address-of-xpub",
        &[NET, ("--xpub", &x), address, gap, external, TYPE, JSON, NR],
        YES,
    );
    let r = json(
        &fixture(
            &t.bin,
            "convert",
            &[NET, B84, FROM, PASS, ("--to", "xpub"), JSON],
        )
        .stdout,
    );
    t.check(
        "known-pass",
        "xpub-search passphrase-of-xpub",
        &[
            NET,
            phrase,
            EN,
            PASS,
            EXACT,
            ("--target-xpub", string(&r["to"][0]["value"])),
            n,
            path,
            NR,
            JSON,
        ],
        YES,
    );
    t.check(
        "known-seed",
        "xpub-search address-of-seed",
        &[NET, phrase, address, n, gap, external, EN, path, NR, JSON],
        YES,
    );
    for (tag, v, what) in [
        ("card-account", "path-of-xpub", target),
        (
            "card-policy",
            "account-of-descriptor",
            ("--descriptor", desc.as_str()),
        ),
        ("card-seed", "address-of-seed", address),
    ] {
        t.check(
            tag,
            &format!("xpub-search {v}"),
            &[
                NET,
                ("--ms1", ms),
                what,
                ("--min-account", "1"),
                ("--max-account", "1"),
                JSON,
            ],
            1,
        );
    }
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn images() {
    let mut t = Suite::new(&schema::me::SCHEMA);
    let m = binary(&schema::mnemonic::SCHEMA).expect("set MNEMONIC_BIN");
    let b = bundle(&m);
    let one = string(&b["mk1"][0]);
    let list = format!(
        "{}\n{}\n",
        cards(&b["mk1"]).replace(' ', "\n"),
        cards(&b["md1"]).replace(' ', "\n")
    );
    let records = t.file("records", list.as_bytes());
    let single = t.file("one", one.as_bytes());
    let out = t.dir.path().join("result");
    let dst = out.to_str().unwrap();
    let save = ("--out", dst);
    let input = ("--in", records.as_str());
    t.check("ndef", "ndef", &[("--in", &single), ("--base64", "")], YES);
    t.check("hex", "ndef", &[("stdin", one), ("--hex", "")], YES);
    t.check(
        "raw",
        "ndef",
        &[("--in", &single), save, ("--allow-world-readable", "")],
        YES,
    );
    t.check("list", "bundle", &[input, ("--manifest", dst)], YES);
    t.check(
        "preview",
        "bundle",
        &[input, ("--preview", dst), ("--png", "")],
        YES,
    );
    t.check(
        "seal",
        "seal",
        &[input, save, ("--iterations", "100000")],
        YES,
    );
    t.check(
        "clear",
        "sysw pack",
        &[
            input,
            save,
            ("--no-passphrase", ""),
            ("--no-now", ""),
            ("--region", ""),
            ("--allow-world-readable", ""),
        ],
        YES,
    );
    t.check("wipe", "sysw wipe", &[save, ("--fill", "zeros")], YES);
    let filled = t.file(
        "packed",
        &fixture(
            &t.bin,
            "sysw pack",
            &[input, ("--no-now", ""), ("--no-passphrase", "")],
        )
        .stdout,
    );
    t.check("show", "sysw show", &[("pos", &filled)], YES);
    let blank = t.file(
        "blank",
        &fixture(&t.bin, "sysw wipe", &[("--fill", "ones")]).stdout,
    );
    t.check("show-blank", "sysw show", &[("pos", &blank)], 2);
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn wallet_files_and_boundaries() {
    let mut t = Suite::new(&schema::mr::SCHEMA);
    let inputs = t.file("practice", format!("{SEED}\n{SECOND}\n").as_bytes());
    let empty = t.file("empty", b"\n");
    let pass = format!("1={empty}");
    let card = ("pos", MR_CARD);
    let when = [("--height", "270000"), ("--time", "1790000000")];
    let id = ("--kits-updated", "dc724f72e062929b");
    let k = [("--keys", MR_PLATES[0]), ("--keys", MR_PLATES[1])];
    let keys = t.file(
        "public",
        format!("{}\n{}\n", MR_PLATES[0], MR_PLATES[1]).as_bytes(),
    );
    let file = ("--keys-file", keys.as_str());
    let accept = ("--accept-unconfirmed-seeds", "");
    let index = ("--index", "11");
    let mut files = vec![
        NET,
        card,
        ("--seeds-file", inputs.as_str()),
        ("--seed-language", "1=english"),
        ("--seed-language", "2=english"),
    ];
    for v in ["verify", "address", "member", "export"] {
        let mut bad = files.clone();
        bad.extend([
            ("--passphrase-file", pass.as_str()),
            ("--passphrase-exact", ""),
        ]);
        if v != "verify" {
            bad.extend(when)
        }
        if matches!(v, "address" | "member") {
            bad.extend([("--epoch", "0"), ("--slot", "0"), ("--accept-tip", "")]);
        }
        if v == "address" {
            bad.push(index)
        }
        t.check(&format!("empty-{v}"), v, &bad, 2);
    }
    t.check("keys-verify", "verify", &[NET, card, file], YES);
    t.check("files-verify", "verify", &files, YES);
    t.check(
        "seat-lines",
        "verify",
        &[NET, ("--seat-lines", "invalid"), ("--seeds-file", &inputs)],
        2,
    );
    files.extend(when);
    t.check(
        "files-export",
        "export",
        &[
            &files[..5],
            &[("--epochs", "0..1"), ("--no-child-discovery", ""), accept],
        ]
        .concat(),
        YES,
    );
    let mut timed = vec![NET, card];
    timed.extend(when);
    t.check(
        "keys-export",
        "export",
        &[
            timed.as_slice(),
            &[file, ("--horizon", "2"), ("--next", "1")],
        ]
        .concat(),
        YES,
    );
    t.check(
        "extra-export",
        "export",
        &[
            &files[..5],
            &[
                ("--child", "1=B/12/0"),
                ("--try-seatings", "2"),
                ("--heir-file", &keys),
                ("--exhaustive", ""),
                ("--accept-seed-language", "1"),
                ("--history", ""),
            ],
        ]
        .concat(),
        2,
    );
    t.check(
        "past",
        "lost-or-stolen",
        &[
            NET,
            card,
            ("pos", "@0"),
            ("--destroyed", "ms1@0"),
            ("--held", "@1"),
            ("--root-letters", "B"),
            ("--sibling", MR_CARD),
            when[0],
            when[1],
        ],
        2,
    );
    for command in ["member", "address"] {
        let mut base = vec![("--epoch", "0"), ("--slot", "0"), ("--accept-tip", "")];
        if command == "address" {
            base.push(index)
        }
        let active = [files.as_slice(), &base, &[accept]].concat();
        t.check(&format!("files-{command}"), command, &active, YES);
        t.check(
            &format!("language-{command}"),
            command,
            &[active.as_slice(), &[("--accept-seed-language", "1")]].concat(),
            YES,
        );
        let selected = [
            timed.as_slice(),
            &base,
            &[
                ("--seat-check", MR_CHECKS[0]),
                ("--seat-check", MR_CHECKS[1]),
                file,
                ("--accept-tie-mismatch", ""),
                ("--min-deposit", "1500"),
            ],
        ]
        .concat();
        t.check(&format!("min-{command}"), command, &selected, YES);
        let limits = [
            id,
            ("--open-slot", ""),
            ("--accept-clamped", ""),
            ("--reorder-slot", ""),
            ("--lockup-slot", ""),
            ("--lockup-no-window", ""),
            ("--accept-deadline", ""),
            ("--beyond-horizon", ""),
        ];
        t.check(
            &format!("limits-{command}"),
            command,
            &[selected.as_slice(), &limits].concat(),
            YES,
        );
        t.check(
            &format!("lost-{command}"),
            command,
            &[timed.as_slice(), &base, &k, &[("--compromised", "")]].concat(),
            if command == "member" { 8 } else { 2 },
        );
    }
    t.check(
        "spend",
        "member",
        &[
            timed.as_slice(),
            &k,
            &[
                ("--epoch", "0"),
                ("--slot", "0"),
                ("--for-spend", ""),
                ("--next", "1"),
            ],
        ]
        .concat(),
        YES,
    );
    t.check(
        "language-verify",
        "verify",
        &[
            NET,
            card,
            ("--seeds-file", &inputs),
            ("--accept-seed-language", "1"),
        ],
        YES,
    );
    t.finish()
}

// Validate the public envelope and declared lengths. Random salt, IV and
// ciphertext should differ. This check makes no decryption or device claim.
fn seal_layout(bytes: &[u8]) -> Vec<u8> {
    let mut data = vec![];
    let (frames, rest) = bytes.as_chunks::<512>();
    assert!(!bytes.is_empty() && rest.is_empty());
    for frame in frames {
        assert!(frame.starts_with(b"UF2\n"));
        let n = u32::from_le_bytes(frame[16..20].try_into().unwrap()) as usize;
        assert!((1..=476).contains(&n));
        data.extend_from_slice(&frame[32..32 + n]);
    }
    assert!(data.starts_with(b"MNEMBLOB") && data.len() >= 52);
    let end = 52 + u32::from_be_bytes(data[44..48].try_into().unwrap()) as usize;
    let len = u32::from_be_bytes(data[48..52].try_into().unwrap()) as usize;
    assert!(len > 0 && end + len <= data.len());
    [&data[..16], &data[44..end]].concat()
}

fn shares_match(bin: &str, method: &str, output: &[u8]) -> bool {
    let r = json(output);
    let slip = method == "slip39";
    let group = if slip {
        assert!(
            r["iteration_exponent"] == 1
                && r["group_threshold"] == 1
                && r["groups"].as_array().unwrap().len() == 1
        );
        &r["groups"][0]
    } else {
        &r
    };
    let list = group["shares"].as_array().unwrap();
    assert!(
        list.len() == 3
            && group[if slip {
                "member_threshold"
            } else {
                "threshold"
            }] == 2
    );
    let vals: Vec<_> = list.iter().map(|v| string(v).replace(' ', "")).collect();
    let value = |i: usize| if slip { string(&list[i]) } else { &vals[i] };
    let mut args = vec![
        ("--share", value(2)),
        ("--share", value(0)),
        ("--to", "phrase"),
    ];
    if slip {
        args.extend([PASS, EXACT])
    }
    let answer = fixture(bin, &format!("{method} combine"), &args);
    answer.stdout.strip_suffix(b"\n") == Some(SEED.as_bytes())
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn card_sets() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let b = bundle(&t.bin);
    let mk = cards(&b["mk1"]);
    let single = ("--slot", &format!("@1.phrase={SECOND}")[..]);
    let scheme = ("--scheme", "wsh-sortedmulti");
    let family = ("--multisig-path-family", "bip48");
    let th = ("--threshold", "2");
    let no = ("--no-engraving-card", "");
    let multi = [
        NET,
        scheme,
        th,
        family,
        SLOT,
        single,
        ("--md1-form", "template-with-fingerprints"),
        no,
        JSON,
    ];
    let m = json(&fixture(&t.bin, "bundle", &multi).stdout);
    let md = cards(&m["md1"]);
    let cos = string(&m["multisig"]["cosigners"][1]["xpub"]);
    let fixed = format!("@1={cos}");
    let rebuilt = json(
        &fixture(
            &t.bin,
            "restore",
            &[
                NET,
                FROM,
                ("--md1", &md),
                ("--cosigner", &fixed),
                ("--count", "2"),
                JSON,
            ],
        )
        .stdout,
    );
    let a = string(&rebuilt["wallets"][0]["first_addresses"][1]);
    let mut pieces = vec![];
    for plate in m["mk1"].as_array().unwrap() {
        for row in plate.as_array().unwrap() {
            pieces.push(("--mk1", string(row)));
        }
    }
    let one = string(&m["mk1"][0][0]);
    let verify = ("--md1", md.as_str());
    let key = ("--cosigner", cos);
    let source = (
        "--bundle-json",
        &t.file("solo", &serde_json::to_vec(&b).unwrap())[..],
    );
    t.check(
        "verify-file",
        "verify-bundle",
        &[NET, B84, SLOT, source, JSON],
        YES,
    );
    let text = "wpkh([73c5da0a/84h/1h/0h]@0/<0;1>/*)";
    let path = t.file("policy", text.as_bytes());
    t.check(
        "verify-keys",
        "verify-bundle",
        &[
            &[
                NET,
                scheme,
                th,
                family,
                SLOT,
                single,
                verify,
                ("--account", "0"),
                JSON,
            ][..],
            &pieces,
        ]
        .concat(),
        64,
    );
    let mut set = vec![NET, SLOT, JSON];
    for (name, k) in [("--mk1", "mk1"), ("--md1", "md1")] {
        for v in b[k].as_array().unwrap() {
            set.push((name, string(v)));
        }
    }
    t.check(
        "verify-custom",
        "verify-bundle",
        &[
            set.as_slice(),
            &[("--descriptor", text), ("--privacy-preserving", "")],
        ]
        .concat(),
        3,
    );
    t.check(
        "verify-policy-file",
        "verify-bundle",
        &[set.as_slice(), &[("--descriptor-file", &path)]].concat(),
        2,
    );
    t.check(
        "verify-tie",
        "verify-bundle",
        &[
            set.as_slice(),
            &[
                B84,
                ("--origin", "m/84h/1h/0h"),
                ("--expect-wallet-id", "00000000"),
                ("--ms1", string(&b["ms1"][0])),
            ],
        ]
        .concat(),
        64,
    );
    t.check(
        "verify-pass",
        "verify-bundle",
        &[
            &[
                NET,
                verify,
                FROM,
                ("--cosigner", &fixed),
                EN,
                PASS,
                EXACT,
                JSON,
            ][..],
            &pieces,
        ]
        .concat(),
        2,
    );
    let pass_cards = json(
        &fixture(
            &t.bin,
            "bundle",
            &[NET, B84, SLOT, EN, PASS, EXACT, no, JSON],
        )
        .stdout,
    );
    let mut pass_verify = vec![
        NET,
        B84,
        SLOT,
        EN,
        PASS,
        EXACT,
        JSON,
        ("--ms1", string(&pass_cards["ms1"][0])),
    ];
    for (name, k) in [("--mk1", "mk1"), ("--md1", "md1")] {
        for v in pass_cards[k].as_array().unwrap() {
            pass_verify.push((name, string(v)));
        }
    }
    t.check("verify-phrase", "verify-bundle", &pass_verify, YES);
    let lookup = [
        NET,
        verify,
        FROM,
        key,
        ("--own-account-max", "1"),
        ("--search-cosigner-subset", ""),
        ("--search-address", a),
        ("--search-addr-min", "1"),
        ("--search-addr-max", "3"),
        ("--search-chain", "both"),
        ("--allow-search-time", "1"),
        JSON,
    ];
    let missing: Vec<_> = lookup
        .iter()
        .copied()
        .filter(|(k, _)| *k != "--from")
        .collect();
    t.check(
        "verify-without-seed",
        "verify-bundle",
        &[missing.as_slice(), &pieces].concat(),
        2,
    );
    t.check(
        "verify-range",
        "verify-bundle",
        &[lookup.as_slice(), &pieces].concat(),
        YES,
    );
    t.check(
        "restore-multi",
        "restore",
        &[
            NET,
            verify,
            FROM,
            ("--cosigner", &fixed),
            ("--accept-tie-mismatch", ""),
            JSON,
        ],
        YES,
    );
    t.check("restore-range", "restore", &lookup, YES);
    t.check(
        "restore-origin",
        "restore",
        &[
            NET,
            FROM,
            B84,
            ("--origin", "m/84h/1h/0h"),
            ("--expect-fingerprint", "00000000"),
            ("--allow-mismatch", ""),
            JSON,
        ],
        YES,
    );
    t.check(
        "restore-expected",
        "restore",
        &[
            NET,
            FROM,
            verify,
            key,
            ("--expect-wallet-id", string(&rebuilt["wallet_policy_id"])),
            JSON,
        ],
        YES,
    );
    {
        let mut mr = Suite::new(&schema::mr::SCHEMA);
        mr.check(
            "key-check",
            "verify",
            &[NET, ("pos", MR_CARD), ("--against", &md)],
            1,
        );
        t.failed.extend(mr.failed);
    }
    let listed = t.file("partial", one.as_bytes());
    let output = t.dir.path().join("result");
    t.check(
        "mt-file",
        "repair",
        &[
            ("--mt1", ""),
            ("--in", &listed),
            ("--out", output.to_str().unwrap()),
            ("--elide-prefix", ""),
            ("--group-size", "4"),
            ("--separator", "space"),
            ("--allow-world-readable", ""),
        ],
        2,
    );
    let w = json(&fixture(&t.bin, "word-card", &[("--from", &mk), JSON]).stdout);
    let mut decode = vec![("--decode", ""), JSON];
    decode.extend(
        w["cards"][0]["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| ("pos", string(v))),
    );
    t.check("decode-words", "word-card", &decode, YES);
    t.check(
        "plate",
        "word-card",
        &[
            ("--decode", ""),
            ("--decode-plate", &cards(&w["cards"][0]["words"])),
            JSON,
        ],
        2,
    );
    t.check(
        "raid",
        "word-card",
        &[
            ("--from", &mk),
            ("--parity-words", "2"),
            ("--raid", "1"),
            JSON,
        ],
        64,
    );
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn distinct_sources() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let b = bundle(&t.bin);
    let x = xpub(&t.bin, SEED);
    let signet = addr(&t.bin);
    let path = t.file("message", b"hello");
    let sample = t.file("source", SEED.as_bytes());
    let pass = t.file("public-example", b"TREZOR\n");
    let unusable = t.file("invalid", b"not-a-wallet");
    let digest = "00".repeat(16);
    let entropy = format!("entropy={digest}");
    let out = t.dir.path().join("phrases");
    let one = format!("{:064}", 1);
    let known = t.file("published-scalar", one.as_bytes());
    t.check(
        "nostr-recipe",
        "nostr",
        &[
            NET,
            ("--pubkey", PUB),
            ("--script-type", "p2tr"),
            ("--import", "readonly"),
            ("--timestamp", "1700000000"),
            JSON,
        ],
        YES,
    );
    t.check("nostr-in", "nostr", &[NET, ("--secret", &one), JSON], YES);
    t.check(
        "nostr-file",
        "nostr",
        &[NET, ("--secret-file", &known), JSON],
        YES,
    );
    t.check(
        "recipient-file",
        "silent-payment",
        &[NET, ("--secret-file", &sample), JSON],
        YES,
    );
    t.check(
        "message-file",
        "verify-message",
        &[
            ("--address", &signet),
            ("--message-file", &path),
            ("--signature", "AA=="),
        ],
        1,
    );
    t.check(
        "message-input",
        "verify-message",
        &[
            ("--address", &signet),
            ("--message-stdin", ""),
            ("--signature", "AA=="),
        ],
        1,
    );
    t.check(
        "decrypt-file",
        "electrum-decrypt",
        &[("--ciphertext", "AA=="), ("--decrypt-password-file", &pass)],
        2,
    );
    t.check(
        "import-pass",
        "import-wallet",
        &[
            NET,
            ("--format", "electrum"),
            ("--blob", &unusable),
            ("--decrypt-password", "TREZOR"),
        ],
        2,
    );
    t.check(
        "import-file",
        "import-wallet",
        &[
            NET,
            ("--format", "electrum"),
            ("--blob", &unusable),
            ("--decrypt-password-file", &pass),
        ],
        2,
    );
    t.check(
        "path-choice",
        "convert",
        &[
            NET,
            FROM,
            ("--to", "xpub"),
            ("--path", "m/84'/1'/2'"),
            ("--path-exact", ""),
            ("--fingerprint", "73c5da0a"),
            ("--xpub-prefix", "zpub"),
            JSON,
        ],
        YES,
    );
    t.check(
        "electrum",
        "convert",
        &[
            NET,
            ("--from", &entropy),
            ("--to", "electrum-phrase"),
            ("--electrum-version", "segwit"),
            ("--electrum-language", "english"),
            JSON,
        ],
        YES,
    );
    t.check(
        "protected",
        "convert",
        &[
            NET,
            FROM,
            ("--to", "bip38"),
            ("--bip38-passphrase", "TREZOR"),
            ("--path", "m/84'/1'/0'/0/0"),
            JSON,
        ],
        2,
    );
    t.check(
        "phrase-file",
        "convert",
        &[
            NET,
            ("--from", &entropy),
            ("--to", "phrase"),
            ("--name-with-passphrase-fp", ""),
            PASS,
            ("--phrase-out-dir", out.to_str().unwrap()),
        ],
        YES,
    );
    let desc = format!("wpkh([73c5da0a/84h/1h/0h]{x}/<0;1>/*)");
    let spec = t.file("policy", desc.as_bytes());
    let source = t.file("descriptor", format!("{desc}\n").as_bytes());
    let overlay = [
        NET,
        ("--blob", source.as_str()),
        ("--format", "descriptor"),
        JSON,
    ];
    t.check(
        "overlay",
        "import-wallet",
        &[overlay.as_slice(), &[("--ms1", string(&b["ms1"][0]))]].concat(),
        YES,
    );
    t.check(
        "slot-in",
        "import-wallet",
        &[overlay.as_slice(), &[SLOT]].concat(),
        YES,
    );
    let key = ("--target-xpub", x.as_str());
    let target = ("--target-address", signet.as_str());
    let phrase = ("--phrase", SEED);
    let ms = ("--ms1", string(&b["ms1"][0]));
    let bounds = [NET, ("--max-account", "1"), ("--min-account", "1"), JSON];
    let literal = format!("literal={desc}");
    let r = json(
        &fixture(
            &t.bin,
            "convert",
            &[NET, B84, FROM, PASS, ("--to", "xpub"), JSON],
        )
        .stdout,
    );
    let expected = ("--target-xpub", string(&r["to"][0]["value"]));
    let n = ("--number-of-accounts", "1");
    t.check(
        "card-pass",
        "xpub-search passphrase-of-xpub",
        &[
            NET,
            ms,
            expected,
            ("--passphrase-candidates-file", &pass),
            n,
            JSON,
        ],
        YES,
    );
    t.check(
        "bounded-pass",
        "xpub-search passphrase-of-xpub",
        &[bounds.as_slice(), &[phrase, key, PASS, EXACT]].concat(),
        1,
    );
    t.check(
        "pass-path",
        "xpub-search path-of-xpub",
        &[NET, phrase, expected, PASS, EXACT, n, JSON],
        YES,
    );
    t.check(
        "literal",
        "xpub-search account-of-descriptor",
        &[
            NET,
            phrase,
            ("--descriptor-from", &literal),
            PASS,
            EXACT,
            n,
            JSON,
        ],
        1,
    );
    t.check(
        "file-seed",
        "xpub-search address-of-seed",
        &[
            NET,
            phrase,
            target,
            ("--descriptor-file", &spec),
            n,
            ("--gap-limit", "1"),
            PASS,
            EXACT,
            JSON,
        ],
        2,
    );
    t.check(
        "keyed-seed",
        "xpub-search address-of-seed",
        &[
            NET,
            phrase,
            target,
            ("--descriptor", &desc),
            n,
            ("--gap-limit", "1"),
            JSON,
        ],
        YES,
    );
    let second = format!("phrase={SECOND}");
    let cos = format!("@1={x}");
    let mk = format!("md1={}", string(&b["md1"][0]));
    t.check(
        "seed-pair",
        "xpub-search address-of-seed",
        &[
            NET,
            target,
            FROM,
            ("--from", &second),
            ("--cosigner", &cos),
            ("--descriptor-from", &mk),
            ("--independent-paths", ""),
            ("--refugium-seats", ""),
            n,
            ("--gap-limit", "1"),
            JSON,
        ],
        2,
    );
    t.check(
        "stdin-xpub",
        "xpub-search address-of-xpub",
        &[
            NET,
            ("--xpub-stdin", ""),
            target,
            ("--gap-limit", "1"),
            TYPE,
        ],
        2,
    );
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn media_modes() {
    let mut t = Suite::new(&schema::me::SCHEMA);
    let m = binary(&schema::mnemonic::SCHEMA).expect("set MNEMONIC_BIN");
    let b = bundle(&m);
    let one = string(&b["mk1"][0]);
    let bad = t.file("short", b"00");
    let dst = t.dir.path().join("image");
    let save = ("--out", dst.to_str().unwrap());
    let input = ("stdin", one);
    let plain = json(
        &fixture(
            &m,
            "bundle",
            &[
                NET,
                B84,
                SLOT,
                ("--md1-form", "template"),
                ("--no-engraving-card", ""),
                JSON,
            ],
        )
        .stdout,
    );
    let data = cards(&plain["mk1"]).replace(' ', "\n");
    t.check(
        "also-clear",
        "seal",
        &[
            ("stdin", &data),
            ("--plaintext", string(&plain["md1"][0])),
            ("--seal-secret", ""),
            save,
        ],
        YES,
    );
    t.check(
        "pack-mode",
        "sysw pack",
        &[
            input,
            ("--expect", "transaction"),
            ("--iterations", "120000"),
            ("--passphrase-words", "4"),
            ("--passphrase-exact", ""),
            ("--now", ""),
            ("--allow-weak", ""),
            save,
        ],
        1,
    );
    t.check(
        "pack-type",
        "sysw pack",
        &[
            input,
            ("--as", "md1"),
            ("--no-now", ""),
            ("--parent", &bad),
            ("--pack-preimage", ""),
            ("--phrase-looks-like-digest-ok", ""),
            save,
        ],
        2,
    );
    t.finish()
}

// One local signer, a made-up outpoint and a public Signet vector. Check
// ordinary signature interoperability only. No node or signing device.
#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn signed_examples() {
    use bitcoin::{
        absolute::LockTime,
        bip32::{DerivationPath, Xpriv},
        hashes::Hash,
        secp256k1::Secp256k1,
        transaction::Version,
        Amount, CompressedPublicKey, Network, OutPoint, Psbt, ScriptBuf, Transaction, TxIn, TxOut,
        Txid,
    };
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let secp = Secp256k1::new();
    let seed = bip39::Mnemonic::parse(SEED).unwrap().to_seed("");
    let master = Xpriv::new_master(Network::Signet, &seed).unwrap();
    let path: DerivationPath = "m/84'/1'/0'/0/0".parse().unwrap();
    let child = master.derive_priv(&secp, &path).unwrap();
    let pk = CompressedPublicKey(child.private_key.public_key(&secp));
    let script = ScriptBuf::new_p2wpkh(&pk.wpubkey_hash());
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint::new(Txid::from_byte_array([7; 32]), 0),
            ..Default::default()
        }],
        output: vec![TxOut {
            value: Amount::from_sat(49000),
            script_pubkey: script.clone(),
        }],
    };
    let mut psbt = Psbt::from_unsigned_tx(tx).unwrap();
    psbt.inputs[0].witness_utxo = Some(TxOut {
        value: Amount::from_sat(50000),
        script_pubkey: script,
    });
    psbt.inputs[0]
        .bip32_derivation
        .insert(pk.0, (master.fingerprint(&secp), path));
    let unsigned = t.file("unsigned.psbt", &psbt.serialize());
    assert!(psbt.sign(&master, &secp).is_ok());
    let signed = t.file("signed.psbt", &psbt.serialize());
    t.check(
        "signed-input",
        "verify-nonce",
        &[
            FROM,
            ("--psbt", &signed),
            ("--unsigned-psbt", &unsigned),
            ("--input", "0"),
            ("--variant", "rfc6979"),
            JSON,
            NR,
        ],
        YES,
    );
    let sig = psbt.inputs[0].partial_sigs.values().next().unwrap();
    let mut tx = psbt.unsigned_tx.clone();
    tx.input[0].witness = bitcoin::Witness::p2wpkh(sig, &pk.0);
    let raw = t.file(
        "signed.tx",
        bitcoin::consensus::encode::serialize_hex(&tx).as_bytes(),
    );
    t.check(
        "signed-pair",
        "verify-nonce",
        &[
            FROM,
            ("--unsigned-psbt", &unsigned),
            ("--signed-tx", &raw),
            ("--origin-path", "@0=m/84'/1'/0'/0/0"),
            ("--show-nonce", ""),
            ("--no-explain", ""),
            JSON,
        ],
        YES,
    );
    let address =
        bitcoin::Address::p2pkh(bitcoin::PublicKey::new(pk.0), Network::Signet).to_string();
    let message = bitcoin::secp256k1::Message::from_digest(
        bitcoin::sign_message::signed_msg_hash("hello").to_byte_array(),
    );
    let signature = secp.sign_ecdsa_recoverable(&message, &child.private_key);
    let encoded = bitcoin::sign_message::MessageSignature::new(signature, true).to_base64();
    t.check(
        "signed-text",
        "verify-message",
        &[
            ("--address", &address),
            ("--message", "hello"),
            ("--format", "legacy"),
            ("--signature", &encoded),
            JSON,
        ],
        YES,
    );
    t.finish()
}

#[test]
fn planner_owned_switches_are_never_manual_inputs() {
    use mnemonic_gui::form::invocation::is_gui_managed_flag;
    let mut checked = 0;
    for s in [
        &schema::mnemonic::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::me::SCHEMA,
    ] {
        for sub in s.subcommands {
            for f in sub.flags {
                let protected = matches!(
                    f.name,
                    "--allow-argv-secret"
                        | "--allow-coin-type-mismatch"
                        | "--accept-coin-type-mismatch"
                );
                assert_eq!(is_gui_managed_flag(f.name), protected);
                let disabled = matches!(
                    f.name,
                    "--passphrase-stdin"
                        | "--phrase-stdin"
                        | "--ms1-stdin"
                        | "--secret-stdin"
                        | "--bip38-passphrase-stdin"
                        | "--decrypt-password-stdin"
                );
                let hidden =
                    s.cli_name == "me" && matches!(f.name, "--echo" | "--stdout" | "--path-stdin");
                if !(protected || disabled || hidden) {
                    continue;
                }
                let st = form(sub, &[(f.name, "")]);
                let a = channels::assemble(s, sub, &st);
                assert!(
                    !a.argv.iter().any(|k| k == f.name),
                    "{} {} {}",
                    s.cli_name,
                    sub.name,
                    f.name
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 76);
}

// Verify the difference between one card with multiple chunks and several cards.
// The current adapter only presents one row for either input. Keep the missing
// capability visible without declaring a rejected single-row job successful.
#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn repeated_plate_inputs() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let one = bundle(&t.bin);
    let two = json(
        &fixture(
            &t.bin,
            "bundle",
            &[
                NET,
                B84,
                ("--slot", &format!("@0.phrase={SECOND}")),
                ("--no-engraving-card", ""),
                JSON,
            ],
        )
        .stdout,
    );
    let (a, b) = (cards(&one["mk1"]), cards(&two["mk1"]));
    let output = fixture(
        &t.bin,
        "word-card",
        &[("--from", &a), ("--from", &b), ("--raid", "1"), JSON],
    );
    let r = json(&output.stdout);
    assert_eq!(r["cards"].as_array().unwrap().len(), 3);
    let sub =
        t.s.subcommands
            .iter()
            .find(|c| c.name == "word-card")
            .unwrap();
    for f in ["--from", "--decode-plate"] {
        if sub.flags.iter().find(|v| v.name == f).unwrap().repeating {
            assert_eq!(form(sub, &[(f, &a), (f, &b)]).values.len(), 2);
        } else {
            eprintln!("MISSING word-card {f} needs repeated rows")
        }
    }
    t.check(
        "joined",
        "word-card",
        &[("--from", &format!("{a} {b}")), ("--raid", "1"), JSON],
        64,
    );
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn additional_field_sources() {
    // Released toolkit's cli_electrum_decrypt.rs. The only plaintext is hello world.
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let cipher = (
        "--ciphertext",
        "ABEiM0RVZneImaq7zN3u/zY0181f7qAY/NWiVQFLdHE=",
    );
    let proof = t.file("published", b"test-password\n");
    t.check(
        "hello",
        "electrum-decrypt",
        &[cipher, ("--decrypt-password", "test-password"), NR],
        YES,
    );
    t.check(
        "calibrate",
        "restore",
        &[NET, B84, FROM, ("--recalibrate-threads", ""), JSON],
        64,
    );
    t.check(
        "hello-file",
        "electrum-decrypt",
        &[cipher, ("--decrypt-password-file", &proof)],
        YES,
    );
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn combined_options() {
    let mut t = Suite::new(&schema::mnemonic::SCHEMA);
    let mut keys = Vec::new();
    let phrases = [
        SEED,
        SECOND,
        "letter advice cage absurd amount doctor acoustic avoid letter advice cage above",
        "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
        "hamster diagram private dutch cause delay private meat slide toddler razor book happy fancy gospel tennis maple dilemma loan word shrug inflict delay length",
    ];
    for phrase in phrases {
        let answer = json(
            &fixture(
                &t.bin,
                "convert",
                &[
                    NET,
                    B84,
                    ("--from", &format!("phrase={phrase}")),
                    ("--to", "xpub"),
                    ("--to", "fingerprint"),
                    JSON,
                ],
            )
            .stdout,
        );
        keys.push(format!(
            "[{}/84h/1h/0h]{}",
            string(&answer["to"][1]["value"]),
            string(&answer["to"][0]["value"])
        ));
    }
    t.check(
        "three-tiers",
        "build-descriptor",
        &[
            NET,
            ("--scheme", "decaying-multisig"),
            ("--key", &keys[0]),
            ("--key", &keys[1]),
            ("--threshold", "2"),
            ("--recovery-key", &keys[2]),
            ("--recovery-key", &keys[4]),
            ("--recovery-threshold", "1"),
            ("--older", "144"),
            ("--recovery-older", "288"),
            ("--final-key", &keys[3]),
            ("--after", "1560000"),
            JSON,
        ],
        YES,
    );
    let spec = "wpkh([73c5da0a/84h/1h/0h]@0/<0;1>/*)";
    let policy = t.file("custom", spec.as_bytes());
    let b = json(
        &fixture(
            &t.bin,
            "bundle",
            &[
                NET,
                ("--descriptor", spec),
                SLOT,
                ("--no-engraving-card", ""),
                JSON,
            ],
        )
        .stdout,
    );
    let mut given = vec![NET, SLOT, JSON, ("--ms1", string(&b["ms1"][0]))];
    for (name, k) in [("--mk1", "mk1"), ("--md1", "md1")] {
        for v in b[k].as_array().unwrap() {
            given.push((name, string(v)));
        }
    }
    t.check(
        "policy-check",
        "verify-bundle",
        &[given.as_slice(), &[("--descriptor", spec)]].concat(),
        YES,
    );
    t.check(
        "policy-path",
        "verify-bundle",
        &[given.as_slice(), &[("--descriptor-file", &policy)]].concat(),
        YES,
    );
    let f = t.dir.path().join("vector.json");
    t.check(
        "json-file",
        "electrum-decrypt",
        &[
            (
                "--ciphertext",
                "ABEiM0RVZneImaq7zN3u/zY0181f7qAY/NWiVQFLdHE=",
            ),
            ("--decrypt-password", "test-password"),
            ("--json-out", f.to_str().unwrap()),
            NR,
        ],
        YES,
    );
    let template = json(
        &fixture(
            &t.bin,
            "bundle",
            &[
                NET,
                B84,
                SLOT,
                ("--no-engraving-card", ""),
                ("--md1-form", "template"),
                JSON,
            ],
        )
        .stdout,
    );
    let ms = ("--ms1", string(&template["ms1"][0]));
    let r = json(
        &fixture(
            &t.bin,
            "convert",
            &[NET, B84, FROM, ("--account", "1"), ("--to", "xpub"), JSON],
        )
        .stdout,
    );
    let x = string(&r["to"][0]["value"]);
    let literal = format!("literal=wpkh([73c5da0a/84h/1h/1h]{x}/<0;1>/*)");
    t.check(
        "upper-account",
        "xpub-search path-of-xpub",
        &[
            NET,
            ms,
            ("--target-xpub", x),
            ("--min-account", "1"),
            ("--max-account", "1"),
            JSON,
        ],
        YES,
    );
    t.check(
        "upper-policy",
        "xpub-search account-of-descriptor",
        &[
            NET,
            ms,
            ("--descriptor-from", &literal),
            ("--min-account", "1"),
            ("--max-account", "1"),
            JSON,
        ],
        YES,
    );
    let v = json(
        &fixture(
            &t.bin,
            "addresses",
            &[NET, FROM, TYPE, ("--account", "1"), ("--count", "1"), JSON],
        )
        .stdout,
    );
    let address = string(&v["addresses"][0]["address"]);
    t.check(
        "upper-seed",
        "xpub-search address-of-seed",
        &[
            NET,
            ms,
            ("--target-address", address),
            ("--min-account", "1"),
            ("--max-account", "1"),
            ("--gap-limit", "1"),
            JSON,
        ],
        YES,
    );
    let mk = cards(&b["mk1"]);
    t.check(
        "word-parity",
        "word-card",
        &[("--from", &mk), ("--parity-words", "2"), JSON],
        YES,
    );
    t.finish()
}

#[test]
#[ignore = "requires released MNEMONIC_BIN, MR_BIN and ME_BIN"]
fn public_container() {
    let mut t = Suite::new(&schema::me::SCHEMA);
    let bin = binary(&schema::mnemonic::SCHEMA).expect("set MNEMONIC_BIN");
    let descriptor = format!("wpkh([73c5da0a/84h/1h/0h]{}/<0;1>/*)", xpub(&bin, SEED));
    let file = t.file("descriptor", descriptor.as_bytes());
    let target = t.dir.path().join("public");
    t.check(
        "descriptor-image",
        "sysw pack",
        &[
            ("--in", &file),
            ("--out", target.to_str().unwrap()),
            ("--no-now", ""),
            ("--no-passphrase", ""),
            ("--as", "descriptor"),
            ("--expect", "descriptor"),
            ("--region", ""),
        ],
        YES,
    );
    t.finish()
}

/// Derive the required set from every form, independently of the case tables.
#[test]
#[ignore = "inventory for ci/check-forms.py"]
fn required_forms() {
    let Some(dir) = std::env::var_os("GUI_FORM_COVERAGE") else {
        return;
    };
    let mut names = String::new();
    for s in [
        &schema::mnemonic::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::me::SCHEMA,
        &schema::md::SCHEMA,
        &schema::mk::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mt::SCHEMA,
    ] {
        assert!(!s.subcommands.is_empty());
        for sub in s.subcommands {
            names.push_str(&format!("{}-{}\n", s.cli_name, sub.name));
        }
    }
    std::fs::write(std::path::PathBuf::from(dir).join("required"), names).unwrap();
}
