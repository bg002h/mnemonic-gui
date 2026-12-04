//! Secret drift gate over the `mr`, `mt` and `me` mirrors (SPEC_gui_mr_mt_me_tabs
//! §7, §8): each CLI's `gui-schema` is compared with the hand-written mirror on
//! THREE axes, each failing closed: secret flags, secret positionals, and
//! `stdin_secret` verbs. A CLI that is missing, fails or prints no document
//! fails the gate; the only skip is `<CLI>_BIN` unset and the CLI not on PATH.

use std::collections::BTreeSet;
use std::process::Command;

use mnemonic_gui::schema::{self, Schema};

/// Secret positionals the CLIs declare and the GUI deliberately does NOT mirror
/// as form rows (spec §4.1: `seal [PAYLOAD]` and `sysw-pack [RECORDS]` are argv;
/// the secret field on stdin carries the payload instead). A NAMED allowlist,
/// never a silent skip: an entry the CLI no longer declares fails the gate.
const UNMIRRORED_SECRET_POSITIONALS: &[(&str, &str, &str)] = &[
    ("me", "seal", "payload"),
    ("me", "sysw-pack", "records"),
];

type Set = BTreeSet<(String, String)>;

#[derive(Debug, Default, PartialEq, Eq)]
struct Secrets {
    flags: Set,
    positionals: Set,
    stdin: BTreeSet<String>,
}

fn toolkit_side(cli: &str) -> Result<Option<Secrets>, String> {
    let var = format!("{}_BIN", cli.to_uppercase());
    let env_bin = std::env::var_os(&var);
    let unset = env_bin.is_none();
    let bin = env_bin.unwrap_or_else(|| cli.into());
    let out = match Command::new(&bin).arg("gui-schema").output() {
        Ok(o) => o,
        Err(e) if unset && e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{cli}: cannot run gui-schema: {e}")),
    };
    if !out.status.success() {
        return Err(format!("{cli}: gui-schema failed: {}", out.status));
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("{cli}: gui-schema is not JSON: {e}"))?;
    if v["cli"] != cli {
        return Err(format!("{cli}: gui-schema names cli {:?}", v["cli"]));
    }
    let subs = v["subcommands"]
        .as_array()
        .ok_or_else(|| format!("{cli}: no subcommands array"))?;
    let mut s = Secrets::default();
    for sub in subs {
        let name = sub["name"].as_str().ok_or("subcommand without a name")?.to_string();
        for f in sub["flags"].as_array().into_iter().flatten() {
            if f["secret"].as_bool() == Some(true) {
                s.flags.insert((name.clone(), f["name"].as_str().unwrap_or("?").to_string()));
            }
        }
        for p in sub["positionals"].as_array().into_iter().flatten() {
            if p["secret"].as_bool() == Some(true) {
                s.positionals
                    .insert((name.clone(), p["name"].as_str().unwrap_or("?").to_string()));
            }
        }
        if sub["stdin_secret"].as_bool() == Some(true) {
            s.stdin.insert(name.clone());
        }
    }
    Ok(Some(s))
}

fn gui_side(sch: &Schema) -> Secrets {
    let mut s = Secrets::default();
    for sub in sch.subcommands {
        for f in sub.flags.iter().filter(|f| f.secret) {
            s.flags.insert((sub.name.to_string(), f.name.to_string()));
        }
        for p in sub.positional_args.iter().filter(|p| p.secret) {
            s.positionals.insert((sub.name.to_string(), p.name.to_string()));
        }
        if sub.stdin_secret {
            s.stdin.insert(sub.name.to_string());
        }
    }
    s
}

/// Every drift line, per axis; empty = no drift.
fn drift(cli: &str, toolkit: &Secrets, gui: &Secrets, unmirrored: &[(&str, &str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    let mut want_pos = toolkit.positionals.clone();
    for (c, sub, pos) in unmirrored.iter().filter(|(c, _, _)| *c == cli) {
        let key = (sub.to_string(), pos.to_string());
        if !want_pos.remove(&key) {
            out.push(format!("{c}: allowlisted unmirrored secret positional {sub} <{pos}> is not declared by the CLI"));
        }
    }
    for (axis, a, b) in [
        ("secret flag", &toolkit.flags, &gui.flags),
        ("secret positional", &want_pos, &gui.positionals),
    ] {
        for x in a.difference(b) {
            out.push(format!("{cli}: {axis} {x:?} is in the CLI, not marked in the GUI"));
        }
        for x in b.difference(a) {
            out.push(format!("{cli}: {axis} {x:?} is marked in the GUI, not in the CLI"));
        }
    }
    for x in toolkit.stdin.difference(&gui.stdin) {
        out.push(format!("{cli}: stdin_secret verb {x} is in the CLI, not marked in the GUI"));
    }
    for x in gui.stdin.difference(&toolkit.stdin) {
        out.push(format!("{cli}: stdin_secret verb {x} is marked in the GUI, not in the CLI"));
    }
    out
}

fn gate(cli: &str, sch: &Schema) {
    match toolkit_side(cli) {
        Ok(Some(t)) => {
            let d = drift(cli, &t, &gui_side(sch), UNMIRRORED_SECRET_POSITIONALS);
            assert!(d.is_empty(), "secret drift:\n{}", d.join("\n"));
        }
        Ok(None) => eprintln!("secret_drift_tabs: SKIP {cli}: {}_BIN unset and `{cli}` not on PATH", cli.to_uppercase()),
        Err(e) => panic!("secret_drift_tabs: {e}"),
    }
}

#[test]
fn secret_drift_gate_mr_matches_gui_handcode() {
    gate("mr", &schema::mr::SCHEMA);
}

#[test]
fn secret_drift_gate_mt_matches_gui_handcode() {
    gate("mt", &schema::mt::SCHEMA);
}

#[test]
fn secret_drift_gate_me_matches_gui_handcode() {
    gate("me", &schema::me::SCHEMA);
}

/// Plant-check: each axis fails closed on a planted difference, and a stale
/// allowlist entry fails.
#[test]
fn secret_drift_gate_detects_a_planted_drift_on_each_axis() {
    let base = Secrets::default();
    let pair = |s: &str, f: &str| (s.to_string(), f.to_string());
    let mut t = Secrets::default();
    t.flags.insert(pair("v", "--x"));
    assert_eq!(drift("c", &t, &base, &[]).len(), 1);
    assert_eq!(drift("c", &base, &t, &[]).len(), 1);
    let mut t = Secrets::default();
    t.positionals.insert(pair("v", "p"));
    assert_eq!(drift("c", &t, &base, &[]).len(), 1);
    assert!(drift("c", &t, &base, &[("c", "v", "p")]).is_empty(), "named allowlist entry");
    assert_eq!(drift("c", &base, &base, &[("c", "v", "p")]).len(), 1, "stale allowlist entry");
    let mut t = Secrets::default();
    t.stdin.insert("v".into());
    assert_eq!(drift("c", &t, &base, &[]).len(), 1);
    assert_eq!(drift("c", &base, &t, &[]).len(), 1);
}

/// The allowlist names exactly the secret positionals the mirror leaves out.
#[test]
fn unmirrored_secret_positionals_are_absent_from_the_mirror() {
    for (cli, sub, pos) in UNMIRRORED_SECRET_POSITIONALS {
        let sch = match *cli {
            "me" => &schema::me::SCHEMA,
            _ => panic!("{cli}"),
        };
        let s = sch.subcommands.iter().find(|s| s.name == *sub).expect(sub);
        assert!(!s.positional_args.iter().any(|p| p.name == *pos), "{sub} <{pos}> is mirrored");
    }
}
