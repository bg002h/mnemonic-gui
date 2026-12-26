//! Review of the second GUI batch, 2026-12-26: no private key reaches the
//! command line of "Edit as tree…" from any field of any scheme, a tree
//! program that did not end well gives no verdict, and a wait that the chain
//! does not enforce is not called a wait.
#![cfg(target_os = "linux")]

mod hunt_common;

use std::os::unix::fs::PermissionsExt;

use egui_kittest::kittest::Queryable;
use hunt_common::{pick, text, window, with_form, Window, A};
use mnemonic_gui::form::tree_model::{from_spec_json, TreeState};
use mnemonic_gui::schema::{FlagValue, FormState};

/// The published test phrase's account key, `m/84h/1h/0h` on signet.
const PRIVATE: &str = "tprv8fSjiqEQ8YG7Ro7gw2ScwcvweYuuWi1ZzGUtrPz918HvDtBzL5s2voFTrN4y3yUwj5cYD54pLhxk6NKCzHUjcka3zbKjbTEcsuAnkzbjhkL";
/// The SHA-256 of nothing.
const DIGEST: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const RAW_SPEC: &str = include_str!("fixtures/descriptor_builder/kofn-recovery.json");

/// A `mnemonic` alone on `$PATH`: writes its arguments to `args`, prints
/// `answer`, then does `end`.
fn program(answer: &str, end: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("mnemonic");
    std::fs::write(d.path().join("answer"), format!("{answer}\n")).unwrap();
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo mnemonic 99.0.0; exit; fi\n\
         echo \"$@\" >> '{0}/args'\nwhile IFS= read -r l; do echo \"$l\"; done < '{0}/answer'\n{end}\n",
        d.path().display()
    );
    std::fs::write(&p, script).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("PATH", d.path());
    std::env::set_var("HOME", d.path());
    d
}

fn args(d: &tempfile::TempDir) -> String {
    std::fs::read_to_string(d.path().join("args")).unwrap_or_default()
}

fn press(h: &mut Window, label: &str) {
    h.query_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).simulate_click();
    h.run();
}

fn build_descriptor(st: FormState) -> Window {
    let form = with_form("mnemonic:build-descriptor", st);
    window("build-descriptor", form, [1400.0, 2400.0])
}

#[test]
fn no_shape_of_a_private_key_reaches_the_command_line_of_edit_as_tree() {
    let keys = [
        PRIVATE.to_string(),
        format!("[73c5da0a/84h/1h/0h]{PRIVATE}"),
        format!("[73c5da0a/84h/1h/0h]{PRIVATE}/<0;1>/*"),
        format!("  {PRIVATE}  "),
        format!("{} {}", &PRIVATE[..50], &PRIVATE[50..]),
        format!("key={PRIVATE}"),
        format!("\u{200b}{PRIVATE}"),
        PRIVATE.to_uppercase(),
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
            .to_string(),
        "cTpB4YiyKiBcPxnefsDpbnDxFDffjqJob8wGCEDXxgQ7zQoMXJdH".to_string(),
    ];
    let d = program("{}", "");
    let mut shown = Vec::new();
    for scheme in [
        "simple-timelocked-inheritance",
        "decaying-multisig",
        "kofn-recovery",
        "tiered-recovery",
        "hashlock-gated",
    ] {
        for field in ["none", "--key", "--recovery-key", "--final-key", "--hash"] {
            for key in &keys[..if field == "none" { 1 } else { keys.len() }] {
                let mut st = FormState::from_pairs(vec![
                    ("--scheme", pick(scheme)),
                    ("--network", pick("signet")),
                ]);
                for f in ["--key", "--recovery-key", "--final-key", "--hash"] {
                    let public = if f == "--hash" { DIGEST } else { A };
                    let v = if f == field { key.as_str() } else { public };
                    st.values.push((f.to_string(), text(v)));
                }
                let mut h = build_descriptor(st);
                if h.query_by_label("Edit as tree…").is_none() {
                    panic!("{scheme} is no scheme");
                }
                press(&mut h, "Edit as tree…");
                let line = args(&d);
                let _ = std::fs::remove_file(d.path().join("args"));
                if field == "none" {
                    assert!(line.contains(A), "{scheme}: public keys are sent: {line}");
                }
                let lower = line.to_lowercase();
                if ["tprv", "abandon", "ctpb4"].iter().any(|s| lower.contains(s)) {
                    let n = keys.iter().position(|k| k == key).unwrap();
                    shown.push(format!("{scheme} {field} shape {n}"));
                }
            }
        }
    }
    assert!(shown.is_empty(), "on the command line: {shown:#?}");
}

/// The tree form over a program that ends with `end` after its whole answer.
fn validated(end: &str) -> bool {
    let _d = program(r#"{"descriptor":"wsh(of-this-check)","cost":null,"diagnostics":[]}"#, end);
    let mut tree = TreeState::fresh();
    tree.import_root(from_spec_json(&serde_json::from_str(RAW_SPEC).unwrap()).unwrap());
    tree.enabled = true;
    let mut st = FormState::from_pairs(vec![("--network", pick("mainnet"))]);
    st.tree = Some(tree);
    let mut h = build_descriptor(st);
    press(&mut h, "Validate");
    h.query_by_label_contains("gate passed").is_some()
}

#[test]
fn a_program_that_did_not_end_well_gives_no_verdict() {
    assert!(validated("exit 0"));
    assert!(!validated("kill -9 $$"), "a killed program passed the tree");
    assert!(!validated("exit 8"), "a refusal passed the tree");
}

#[test]
fn a_program_that_was_killed_gives_no_tree() {
    for (end, taken) in [("exit 0", true), ("kill -9 $$", false), ("exit 32", false)] {
        let _d = program(RAW_SPEC, end);
        let mut h = build_descriptor(FormState::from_pairs(vec![
            ("--network", pick("mainnet")),
            ("--scheme", pick("simple-timelocked-inheritance")),
            ("--older", FlagValue::Number(144)),
        ]));
        press(&mut h, "Edit as tree…");
        let tree = h.state().form_state["mnemonic:build-descriptor"].tree.as_ref();
        assert_eq!(tree.is_some_and(|t| t.enabled), taken, "{end}");
    }
}

/// BIP-68: with bit 31 set the number is no lock at all; the other bits beside
/// 0 to 15 and 22 mean nothing. The program refuses all of them, and 0 blocks.
#[test]
fn a_number_that_is_no_wait_is_not_called_one() {
    use mnemonic_gui::form::tree_form::wait_note;
    let says = |n| wait_note("older", n, 0).unwrap();
    for n in [2_147_483_648, 2_147_483_649, 4_294_967_295] {
        assert_eq!(says(n), "no wait at all: the chain does not enforce a number of 2147483648 or more");
    }
    assert_eq!(says(65_535), "waits 65535 blocks (about 455.1 days at 10 minutes a block)");
    assert!(says(65_536).starts_with("waits 0 blocks"));
    assert_eq!(says(4_259_839), "waits 33553920 seconds (about 388.4 days)");
    let after = |n| wait_note("after", n, 500_000_001).unwrap();
    assert_eq!(after(499_999_999), "not before block height 499999999");
    assert_eq!(after(2_147_483_647), "not before 2038-01-19 (UTC)");
    assert!(after(500_000_000).ends_with(": already past"));
}

/// The real program, with `WAYLAND_DEBUG` set, against a socket that takes the
/// connection and answers nothing: libwayland must write no message. (The
/// variable has to be gone before the library reads it, so the order in `main`
/// is under test, not only the function.)
#[test]
fn the_real_program_writes_no_wayland_message() {
    let d = tempfile::tempdir().unwrap();
    let socket = d.path().join("wayland-test");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let (tell, connected) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        while let Ok((stream, _)) = listener.accept() {
            // Let it send its first messages, then close.
            std::thread::sleep(std::time::Duration::from_millis(300));
            drop(stream);
            let _ = tell.send(());
        }
    });
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_mnemonic-gui"))
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env("HOME", d.path())
        .env("XDG_RUNTIME_DIR", d.path())
        .env("WAYLAND_DISPLAY", &socket)
        .env("WAYLAND_DEBUG", "1")
        .output()
        .unwrap();
    assert!(connected.try_recv().is_ok(), "the program never connected");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(!said.contains("wl_display"), "{said}");
}
