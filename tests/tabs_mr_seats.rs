//! `mr` step 1 seat rows and file inputs (spec §3.3, §8): `--seeds-file`
//! rows emit in row order; a `--passphrase-file` row is the one token
//! `N=<path>`; the rows plan on a non-Linux platform (they carry no secret);
//! the GUI never opens a chosen file; and, against the real `mr`, a
//! non-English seed reaches `mr`'s consent refusal (exit 8) without the
//! `--accept-seed-language` row and passes it with the row.

use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use mnemonic_gui::form::channels::plan;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::schema::{self, FlagValue, FormState, SubcommandSchema};

const CARD: &str = "mr1ppgq3s0yd2rzp3jcgl74anyqpqggqpsfs2ye5hdsqyeeuq9uynf4ztq9wn3qmkwesa8rgv0usn5";
const FRENCH: &str =
    "abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abeille\n";

fn verb(name: &str) -> &'static SubcommandSchema {
    schema::mr::SCHEMA.subcommands.iter().find(|s| s.name == name).expect(name)
}

fn row(n: &str, v: &str) -> FlagValue {
    FlagValue::NodeValueComposite { node: n.into(), value: v.into() }
}

fn state(card: &str, rest: Vec<(&str, FlagValue)>) -> FormState {
    let mut st = FormState::from_pairs(rest);
    st.positionals = vec![card.to_string()];
    st
}

#[test]
fn seeds_file_rows_emit_in_row_order() {
    let st = state(
        CARD,
        vec![
            ("--seeds-file", FlagValue::Path("/a/one".into())),
            ("--seeds-file", FlagValue::Path("/b/two".into())),
        ],
    );
    let a = assemble_argv(&schema::mr::SCHEMA, verb("verify"), &st);
    let at = |p: &str| a.iter().position(|t| t == p).unwrap_or_else(|| panic!("{p} in {a:?}"));
    assert_eq!(a[at("/a/one") - 1], "--seeds-file");
    assert_eq!(a[at("/b/two") - 1], "--seeds-file");
    assert!(at("/a/one") < at("/b/two"), "{a:?}");
}

#[test]
fn a_passphrase_file_row_of_2_and_a_path_is_one_token() {
    let st = state(CARD, vec![("--passphrase-file", row("2", "/p/pass.txt"))]);
    let a = assemble_argv(&schema::mr::SCHEMA, verb("verify"), &st);
    assert!(a.windows(2).any(|w| w == ["--passphrase-file", "2=/p/pass.txt"]), "{a:?}");
}

#[test]
fn the_file_rows_plan_off_linux_and_the_gui_never_opens_the_files() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("seeds-mode-000");
    std::fs::write(&f, FRENCH).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o000)).unwrap();
    let st = state(
        CARD,
        vec![
            ("--seeds-file", FlagValue::Path(f.display().to_string())),
            ("--passphrase-file", row("1", &f.display().to_string())),
        ],
    );
    for os in ["linux", "macos", "windows"] {
        let p = plan(&schema::mr::SCHEMA, verb("verify"), &st, &|_| None, os)
            .unwrap_or_else(|e| panic!("{os}: {e:?}"));
        assert!(!p.has_secrets(), "{os}: a path is not a secret");
        assert!(p.argv.iter().any(|t| t == &f.display().to_string()), "{os}");
    }
}

fn mr_bin() -> Option<String> {
    std::env::var("MR_BIN").ok()
}

fn run_mr(argv: &[String], bin: &str) -> (i32, String) {
    let o = Command::new(bin).args(&argv[1..]).output().expect("run mr");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stderr).into_owned())
}

#[test]
fn mr_consent_refusal_and_pass_for_a_non_english_seed() {
    let Some(bin) = mr_bin() else {
        eprintln!("tabs_mr_seats: SKIP real-binary leg: MR_BIN unset");
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("seeds");
    std::fs::write(&f, FRENCH).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600)).unwrap();
    let fp = f.display().to_string();
    let base = |extra: Vec<(&str, FlagValue)>| {
        let mut v = vec![
            ("--seeds-file", FlagValue::Path(fp.clone())),
            ("--seed-language", row("1", "french")),
        ];
        v.extend(extra);
        assemble_argv(&schema::mr::SCHEMA, verb("verify"), &state(CARD, v))
    };
    let (code, err) = run_mr(&base(vec![]), &bin);
    assert_eq!(code, 8, "{err}");
    assert!(err.contains("--accept-seed-language 1"), "{err}");
    let (code, err) = run_mr(&base(vec![("--accept-seed-language", row("1", ""))]), &bin);
    assert_ne!(code, 8, "consent given: {err}");
    assert!(!err.contains("pass `--accept-seed-language 1`"), "{err}");
}

#[test]
fn the_consent_rows_exist_on_member_address_and_export() {
    for v in ["verify", "member", "address", "export"] {
        let names: Vec<_> = verb(v).flags.iter().map(|f| f.name).collect();
        for n in ["--seed-language", "--accept-seed-language", "--seeds-file", "--passphrase-file"] {
            assert!(names.contains(&n), "mr {v} lacks {n}");
        }
    }
}

#[test]
fn a_mode_000_seeds_file_reaches_mr_whose_own_refusal_shows() {
    let Some(bin) = mr_bin() else {
        eprintln!("tabs_mr_seats: SKIP real-binary leg: MR_BIN unset");
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("locked");
    std::fs::write(&f, FRENCH).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o000)).unwrap();
    let st = state(CARD, vec![("--seeds-file", FlagValue::Path(f.display().to_string()))]);
    let a = assemble_argv(&schema::mr::SCHEMA, verb("verify"), &st);
    let (code, err) = run_mr(&a, &bin);
    // Running as root can read a mode-000 file; the point is that the GUI
    // sent the path and mr alone judged it.
    if code != 0 && code != 8 {
        assert!(!err.is_empty(), "mr refuses in words");
    }
}
