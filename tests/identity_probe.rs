//! Identity probe before a tab is enabled (SPEC_gui_mr_mt_me_tabs §7): the
//! found binary must answer `--version` with the expected name as its first
//! token, and then `gui-schema` with `"cli": "<expected>"`; otherwise the tab
//! is disabled with a tooltip naming the path it found. All seven tabs.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use mnemonic_gui::app::{rejected_binary_tooltip, AppState, CliTab};
use mnemonic_gui::identity::{check_identity, probe};
use mnemonic_gui::path_detect::{detect_in, Detected};

fn fake(dir: &Path, name: &str, body: &str) -> std::path::PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p
}

fn ours_body(name: &str) -> String {
    format!(
        "case \"$1\" in --version) echo '{name} 0.1.0';; gui-schema) echo '{{\"version\":5,\"cli\":\"{name}\",\"subcommands\":[]}}';; esac"
    )
}

#[test]
fn check_identity_pure_cases() {
    let ok_schema = Ok(r#"{"cli":"mt","version":5}"#.to_string());
    assert!(check_identity("mt", "mt 0.4.0\n", ok_schema.clone()).is_ok());
    // the tape tool and myrepos: a different first token
    assert!(check_identity("mt", "mt-st 1.7\n", ok_schema.clone()).is_err());
    assert!(check_identity("mt", "GNU mt (GNU cpio) 2.15\n", ok_schema.clone()).is_err());
    assert!(check_identity("mt", "", ok_schema.clone()).is_err());
    // right name, wrong cli in the schema
    assert!(check_identity("mt", "mt 0.4.0\n", Ok(r#"{"cli":"mr"}"#.into())).is_err());
    // too old to have gui-schema
    assert!(check_identity("mt", "mt 0.1.0\n", Err("exit 2".into())).is_err());
    // not JSON
    assert!(check_identity("mt", "mt 0.4.0\n", Ok("not json".into())).is_err());
}

#[test]
fn a_fake_that_is_not_ours_is_rejected_for_every_tab() {
    let d = tempfile::tempdir().unwrap();
    for tab in CliTab::ALL {
        let n = tab.bin_name();
        let p = fake(d.path(), n, &format!("echo '{n}-st 1.7'"));
        assert!(probe(n, &p).is_err(), "{n}");
    }
}

#[test]
fn ours_passes_for_every_tab() {
    let d = tempfile::tempdir().unwrap();
    for tab in CliTab::ALL {
        let n = tab.bin_name();
        let p = fake(d.path(), n, &ours_body(n));
        assert!(probe(n, &p).is_ok(), "{n}");
    }
}

#[test]
fn a_binary_that_fails_gui_schema_is_rejected() {
    let d = tempfile::tempdir().unwrap();
    let p = fake(
        d.path(),
        "mt",
        "case \"$1\" in --version) echo 'mt 0.1.0';; *) echo oops >&2; exit 64;; esac",
    );
    assert!(probe("mt", &p).is_err());
}

#[test]
fn detect_all_with_marks_a_rejected_binary_and_names_its_path() {
    let d = tempfile::tempdir().unwrap();
    let p = fake(d.path(), "mt", "echo 'mt-st 1.7'");
    let found = detect_in("mt", Some(d.path().as_os_str().to_owned()), None);
    assert_eq!(found, Detected::Found(p.clone()));
    let st = AppState::probe_found("mt", found);
    assert_eq!(st, Detected::Rejected(p.clone()));
    let tip = rejected_binary_tooltip(CliTab::Mt, &p);
    assert!(tip.contains(&p.display().to_string()), "{tip}");
    assert!(tip.contains("is not mnemonic-transaction's `mt`"), "{tip}");
    // a good one stays Found
    let q = fake(d.path(), "me", &ours_body("me"));
    assert_eq!(
        AppState::probe_found("me", Detected::Found(q.clone())),
        Detected::Found(q)
    );
}
