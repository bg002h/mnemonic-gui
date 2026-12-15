//! `design/SPEC_gui_secret_from_file.md` §7 tests 19 and 20, against the
//! PINNED binaries (`MNEMONIC_BIN`, `MS_BIN`; CI's schema-mirror job sets
//! them). Only the two binary comparisons need these variables. The complete
//! sibling mapping and Open dialogs are checked even without installed CLIs.
//!
//! A loaded value goes through the real reader and rules
//! (`read_secret_file` + `validate_loaded`) and is moved into the field the
//! way the load control moves it (`SecretLineEdit::replace_with`, or the
//! composite's `String`). The run is the GUI's own: the Linux plan, spawned by
//! the GUI's runner. Public vectors only; failure messages carry exit codes
//! and case names, never stdout.

use std::path::{Path, PathBuf};

use mnemonic_gui::form::channels;
use mnemonic_gui::form::secret_file_read::{
    read_secret_file, sibling_file_flag, sibling_file_flag_for_key, validate_loaded,
    ValidatedSecret, SIBLING_FILE_FLAGS,
};
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::schema::{self, FlagValue, FormState, Schema};

const PHRASE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const MS_A: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
/// The toolkit's cross-implementation electrum-decrypt vector
/// (`tests/cli_electrum_decrypt.rs`: password `test-password`).
const TV_CIPHERTEXT: &str = "ABEiM0RVZneImaq7zN3u/zY0181f7qAY/NWiVQFLdHE=";
const TV_PASSWORD: &str = "test-password";
/// The secp256k1 scalar 1 (its public key is the generator): public.
const NOSTR_KEY: &str = "0000000000000000000000000000000000000000000000000000000000000001";

fn bin(var: &str) -> Option<String> {
    match std::env::var(var) {
        Ok(p) if !p.trim().is_empty() => Some(p),
        _ => None,
    }
}

fn schema_of(cli: &str) -> &'static Schema {
    match cli {
        "mnemonic" => &schema::mnemonic::SCHEMA,
        "ms" => &schema::ms::SCHEMA,
        other => panic!("no schema {other}"),
    }
}

/// What a GUI run gives: its exit and stdout, or the plan's refusal code.
type Outcome = Result<(Option<i32>, Vec<u8>), &'static str>;

fn gui_run(bin: &str, cli: &str, sub_name: &str, st: &FormState) -> Outcome {
    let schema = schema_of(cli);
    let sub = schema
        .subcommands
        .iter()
        .find(|s| s.name == sub_name)
        .unwrap();
    let mut plan = channels::plan(schema, sub, st, &|_: &str| None, "linux").map_err(|r| r.code)?;
    plan.argv[0] = bin.to_string();
    let r = mnemonic_gui::runner::run_plan(&plan).expect("runner");
    Ok((r.exit_code, r.stdout.clone()))
}

fn same(what: &str, a: &Outcome, b: &Outcome) {
    match (a, b) {
        (Ok((ea, oa)), Ok((eb, ob))) => {
            assert_eq!(ea, eb, "{what}: exit differs");
            assert!(oa == ob, "{what}: stdout differs (exit {ea:?})");
        }
        (Err(ra), Err(rb)) => assert_eq!(ra, rb, "{what}: refusals differ"),
        (Err(r), Ok((e, _))) | (Ok((e, _)), Err(r)) => {
            panic!("{what}: one side refused ({r}), the other ran (exit {e:?})")
        }
    }
}

fn differ(what: &str, a: &Outcome, b: &Outcome) {
    let equal = match (a, b) {
        (Ok(x), Ok(y)) => x == y,
        (Err(x), Err(y)) => x == y,
        _ => false,
    };
    assert!(
        !equal,
        "{what}: expected a difference, the two agree (a CLI's file rule moved?)"
    );
}

fn file(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, bytes).expect("write");
    p
}

fn loaded(p: &Path) -> ValidatedSecret {
    validate_loaded(read_secret_file(p).expect("reads")).expect("passes the rules")
}

fn line_loaded(p: &Path) -> SecretLineEdit {
    let mut w = SecretLineEdit::new();
    w.replace_with(loaded(p).into_bytes());
    w
}

fn with_secret(mut st: FormState, key: &str, w: SecretLineEdit) -> FormState {
    st.secret_widgets.insert(key.into(), vec![w]);
    st
}

const ENDINGS: &[(&str, &str)] = &[("lf", "\n"), ("crlf", "\r\n"), ("none", "")];

#[test]
fn loaded_equals_typed_against_the_binary() {
    let (Some(mnemonic), Some(ms)) = (bin("MNEMONIC_BIN"), bin("MS_BIN")) else {
        eprintln!("SKIP secret_file_realcli: MNEMONIC_BIN or MS_BIN is unset");
        return;
    };
    let dir = tempfile::tempdir().expect("temp dir");
    for (tag, end) in ENDINGS {
        // ms decode <ms1> (positional).
        let p = file(
            dir.path(),
            &format!("ms1-{tag}"),
            format!("{MS_A}{end}").as_bytes(),
        );
        let key = "positional:ms1";
        let a = gui_run(
            &ms,
            "ms",
            "decode",
            &with_secret(FormState::default(), key, line_loaded(&p)),
        );
        let b = gui_run(
            &ms,
            "ms",
            "decode",
            &with_secret(FormState::default(), key, SecretLineEdit::from_text(MS_A)),
        );
        assert!(
            matches!(a, Ok((Some(0), _))),
            "ms decode {tag}: did not run clean"
        );
        same(&format!("ms decode {tag}"), &a, &b);

        // ms encode --phrase.
        let p = file(
            dir.path(),
            &format!("phrase-{tag}"),
            format!("{PHRASE}{end}").as_bytes(),
        );
        let a = gui_run(
            &ms,
            "ms",
            "encode",
            &with_secret(FormState::default(), "--phrase", line_loaded(&p)),
        );
        let b = gui_run(
            &ms,
            "ms",
            "encode",
            &with_secret(
                FormState::default(),
                "--phrase",
                SecretLineEdit::from_text(PHRASE),
            ),
        );
        assert!(
            matches!(a, Ok((Some(0), _))),
            "ms encode {tag}: did not run clean"
        );
        same(&format!("ms encode {tag}"), &a, &b);

        // mnemonic convert --from phrase=<loaded> (a composite value).
        let convert = |value: String| {
            FormState::from_pairs(vec![
                (
                    "--from",
                    FlagValue::NodeValueComposite {
                        node: "phrase".into(),
                        value,
                    },
                ),
                ("--to", FlagValue::Dropdown("entropy".into())),
            ])
        };
        let a = gui_run(
            &mnemonic,
            "mnemonic",
            "convert",
            &convert(loaded(&p).into_string()),
        );
        let b = gui_run(
            &mnemonic,
            "mnemonic",
            "convert",
            &convert(PHRASE.to_string()),
        );
        assert!(
            matches!(a, Ok((Some(0), _))),
            "convert {tag}: did not run clean"
        );
        same(&format!("convert {tag}"), &a, &b);

        // mnemonic restore --passphrase (edge spaces are kept, as typed).
        let pw = " TREZOR pass ";
        let pp = file(
            dir.path(),
            &format!("pass-{tag}"),
            format!("{pw}{end}").as_bytes(),
        );
        let restore = |w: SecretLineEdit| {
            with_secret(
                FormState::from_pairs(vec![(
                    "--from",
                    FlagValue::Text(format!("phrase={PHRASE}")),
                )]),
                "--passphrase",
                w,
            )
        };
        let a = gui_run(&mnemonic, "mnemonic", "restore", &restore(line_loaded(&pp)));
        let b = gui_run(
            &mnemonic,
            "mnemonic",
            "restore",
            &restore(SecretLineEdit::from_text(pw)),
        );
        assert!(
            matches!(a, Ok((Some(0), _))),
            "restore {tag}: did not run clean"
        );
        same(&format!("restore {tag}"), &a, &b);
    }
}

/// SPEC_gui_secret_from_file §2.1, independent of the production table.
/// Check the two lookups that drive the widget and the channel planner.
/// Pin the input mapping, not the number of forms in a historical release.
#[test]
fn sibling_file_flags_cover_the_open_paths_in_the_spec() {
    let expected = [
        ("mnemonic", "nostr", "--secret", "--secret-file"),
        ("mnemonic", "silent-payment", "--secret", "--secret-file"),
        (
            "mnemonic",
            "electrum-decrypt",
            "--decrypt-password",
            "--decrypt-password-file",
        ),
        (
            "mnemonic",
            "import-wallet",
            "--decrypt-password",
            "--decrypt-password-file",
        ),
        ("ms", "decode", "positional:ms1", "--in"),
        ("ms", "derive", "positional:ms1", "--in"),
        ("ms", "inspect", "positional:ms1", "--in"),
        ("ms", "verify", "positional:ms1", "--in"),
        ("ms", "repair", "--ms1", "--in"),
        ("ms", "hashlock", "positional:ms1", "--in"),
        ("ms", "encode", "--phrase", "--in"),
        ("ms", "split", "--phrase", "--in"),
        ("ms", "combine", "positional:shares", "--in"),
    ];
    assert_eq!(SIBLING_FILE_FLAGS.len(), expected.len());
    for (cli, sub, field, file) in expected {
        let key = match field.strip_prefix("positional:") {
            Some(name) => format!("{cli} {sub} <{name}>"),
            None => format!("{cli} {sub} {field}"),
        };
        assert_eq!(sibling_file_flag(cli, sub, field), Some(file), "{key}");
        assert_eq!(sibling_file_flag_for_key(&key), Some(file), "{key}");
    }
    // ms derive --in reads ms1. It cannot stand in for --phrase.
    assert_eq!(sibling_file_flag("ms", "derive", "--phrase"), None);
    assert_eq!(sibling_file_flag_for_key("ms derive --phrase"), None);

    // Every table row names a real secret field and a real Path flag.
    for (cli, sub_name, field, file_flag) in SIBLING_FILE_FLAGS {
        let s = schema_of(cli)
            .subcommands
            .iter()
            .find(|s| s.name == *sub_name)
            .unwrap_or_else(|| panic!("{cli} {sub_name}: no such form"));
        match field.strip_prefix("positional:") {
            Some(pos) => assert!(
                s.positional_args.iter().any(|p| p.name == pos && p.secret),
                "{cli} {sub_name} {field}: no secret positional"
            ),
            None => assert!(
                s.flags
                    .iter()
                    .any(|f| f.name == *field && mnemonic_gui::secrets::flag_is_secret(f)),
                "{cli} {sub_name} {field}: no secret flag"
            ),
        }
        assert!(
            s.flags.iter().any(|f| f.name == *file_flag
                && matches!(
                    f.kind,
                    schema::FlagKind::Path {
                        dialog: schema::PathDialog::Open,
                        ..
                    }
                )),
            "{cli} {sub_name} {file_flag}: no input (Open) Path flag"
        );
    }
}

#[test]
fn sibling_file_flags_against_the_binary() {
    let (Some(mnemonic), Some(ms)) = (bin("MNEMONIC_BIN"), bin("MS_BIN")) else {
        eprintln!("SKIP secret_file_realcli: MNEMONIC_BIN or MS_BIN is unset");
        return;
    };
    let dir = tempfile::tempdir().expect("temp dir");
    let path_of = |p: &Path| p.to_string_lossy().to_string();

    // #1 nostr --secret vs --secret-file.
    let nostr_file =
        |p: &Path| FormState::from_pairs(vec![("--secret-file", FlagValue::Path(path_of(p)))]);
    let lf = file(dir.path(), "nostr-lf", format!("{NOSTR_KEY}\n").as_bytes());
    let a = gui_run(
        &mnemonic,
        "mnemonic",
        "nostr",
        &with_secret(FormState::default(), "--secret", line_loaded(&lf)),
    );
    let b = gui_run(&mnemonic, "mnemonic", "nostr", &nostr_file(&lf));
    assert!(matches!(a, Ok((Some(0), _))), "nostr lf: did not run clean");
    same("nostr lf", &a, &b);
    // `--secret-file` trims edge whitespace; a load keeps the trailing space,
    // as a typed value does. Measured at the pinned toolkit: nostr trims the
    // `--secret` value on every channel too, so the two still AGREE. Pinned
    // as equal (spec §7 test 20 expected a difference here; corrected).
    let sp = file(
        dir.path(),
        "nostr-space",
        format!("{NOSTR_KEY} \n").as_bytes(),
    );
    let a = gui_run(
        &mnemonic,
        "mnemonic",
        "nostr",
        &with_secret(FormState::default(), "--secret", line_loaded(&sp)),
    );
    let b = gui_run(&mnemonic, "mnemonic", "nostr", &nostr_file(&sp));
    assert!(
        matches!(a, Ok((Some(0), _))),
        "nostr space: did not run clean"
    );
    same("nostr trailing space", &a, &b);

    // #2 silent-payment --secret vs --secret-file (spec §2.1: not measured
    // before this test). Measured: the file flag trims edge whitespace, CRLF
    // included, and the CLI trims `--secret` too, so all three agree.
    for (tag, body) in [("lf", "\n"), ("crlf", "\r\n"), ("space", " \n")] {
        let p = file(
            dir.path(),
            &format!("sp-{tag}"),
            format!("{NOSTR_KEY}{body}").as_bytes(),
        );
        let a = gui_run(
            &mnemonic,
            "mnemonic",
            "silent-payment",
            &with_secret(FormState::default(), "--secret", line_loaded(&p)),
        );
        let b = gui_run(
            &mnemonic,
            "mnemonic",
            "silent-payment",
            &FormState::from_pairs(vec![("--secret-file", FlagValue::Path(path_of(&p)))]),
        );
        assert!(
            matches!(a, Ok((Some(0), _))),
            "silent-payment {tag}: did not run clean"
        );
        same(&format!("silent-payment {tag}"), &a, &b);
    }

    // #5 ms decode <ms1> vs --in.
    let lf = file(dir.path(), "ms1-lf", format!("{MS_A}\n").as_bytes());
    let a = gui_run(
        &ms,
        "ms",
        "decode",
        &with_secret(FormState::default(), "positional:ms1", line_loaded(&lf)),
    );
    let b = gui_run(
        &ms,
        "ms",
        "decode",
        &FormState::from_pairs(vec![("--in", FlagValue::Path(path_of(&lf)))]),
    );
    assert!(
        matches!(a, Ok((Some(0), _))),
        "ms decode lf: did not run clean"
    );
    same("ms decode --in lf", &a, &b);

    // #3 electrum-decrypt --decrypt-password vs --decrypt-password-file.
    let ct = || FlagValue::Text(TV_CIPHERTEXT.into());
    let pw_file = |p: &Path| {
        FormState::from_pairs(vec![
            ("--ciphertext", ct()),
            ("--decrypt-password-file", FlagValue::Path(path_of(p))),
        ])
    };
    let pw_loaded = |p: &Path| {
        with_secret(
            FormState::from_pairs(vec![("--ciphertext", ct())]),
            "--decrypt-password",
            line_loaded(p),
        )
    };
    let lf = file(dir.path(), "pw-lf", format!("{TV_PASSWORD}\n").as_bytes());
    let a = gui_run(&mnemonic, "mnemonic", "electrum-decrypt", &pw_loaded(&lf));
    let b = gui_run(&mnemonic, "mnemonic", "electrum-decrypt", &pw_file(&lf));
    assert!(
        matches!(a, Ok((Some(0), _))),
        "electrum-decrypt lf: did not run clean"
    );
    same("electrum-decrypt lf", &a, &b);
    // Expected difference: the file flag strips only `\n`, so a CRLF file
    // leaves `test-password\r` (a wrong password); a load strips `\r\n`.
    let crlf = file(
        dir.path(),
        "pw-crlf",
        format!("{TV_PASSWORD}\r\n").as_bytes(),
    );
    let a = gui_run(&mnemonic, "mnemonic", "electrum-decrypt", &pw_loaded(&crlf));
    let b = gui_run(&mnemonic, "mnemonic", "electrum-decrypt", &pw_file(&crlf));
    assert!(
        matches!(a, Ok((Some(0), _))),
        "electrum-decrypt crlf: the load did not run clean"
    );
    differ("electrum-decrypt crlf", &a, &b);
}
