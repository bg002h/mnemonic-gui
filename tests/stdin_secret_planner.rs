//! The `stdin_secret` verbs' one multi-line secret field (SPEC_gui_mr_mt_me_tabs
//! §4.1, §7): it plans as a stdin-only source, strips ONE trailing newline,
//! refuses a second, is Linux-only, and a filled field leaves no `--in` in argv.

use mnemonic_gui::form::channels::plan;
use mnemonic_gui::form::conditional::STDIN_FIELD_KEY;
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::schema::{self, FormState, Schema, SubcommandSchema};

const VERBS: [(&Schema, &str); 7] = [
    (&schema::mt::SCHEMA, "encode"),
    (&schema::mt::SCHEMA, "decode"),
    (&schema::mt::SCHEMA, "verify"),
    (&schema::mt::SCHEMA, "inspect"),
    (&schema::me::SCHEMA, "ndef"),
    (&schema::me::SCHEMA, "seal"),
    (&schema::me::SCHEMA, "sysw-pack"),
];

fn sub<'a>(s: &'a Schema, name: &str) -> &'a SubcommandSchema {
    s.subcommands.iter().find(|x| x.name == name).expect(name)
}

fn state_with(text: &str) -> FormState {
    let mut st = FormState::default();
    st.secret_widgets
        .insert(STDIN_FIELD_KEY.to_string(), vec![SecretLineEdit::from_text(text)]);
    st
}

fn no_env(_: &str) -> Option<String> {
    None
}

#[test]
fn stdin_field_plans_to_stdin_on_linux_for_all_seven_verbs() {
    for (s, v) in VERBS {
        let p = plan(s, sub(s, v), &state_with("PAYLOAD-TEXT"), &no_env, "linux")
            .unwrap_or_else(|e| panic!("{} {v}: {e:?}", s.cli_name));
        assert_eq!(
            p.stdin.as_ref().map(|b| b.to_vec()),
            Some(b"PAYLOAD-TEXT\n".to_vec()),
            "{} {v}",
            s.cli_name
        );
        assert!(
            !p.argv.iter().any(|t| t.contains("PAYLOAD-TEXT")),
            "{} {v}: the secret must not reach argv: {:?}",
            s.cli_name,
            p.argv
        );
        assert!(!p.interim, "{} {v}", s.cli_name);
    }
}

#[test]
fn one_trailing_newline_is_stripped_and_a_second_refuses() {
    let (s, v) = (&schema::mt::SCHEMA, "decode");
    let p = plan(s, sub(s, v), &state_with("abc\n"), &no_env, "linux").unwrap();
    assert_eq!(p.stdin.as_ref().map(|b| b.to_vec()), Some(b"abc\n".to_vec()));
    let p = plan(s, sub(s, v), &state_with("abc\r\n"), &no_env, "linux").unwrap();
    assert_eq!(p.stdin.as_ref().map(|b| b.to_vec()), Some(b"abc\n".to_vec()));
    let e = plan(s, sub(s, v), &state_with("abc\n\n"), &no_env, "linux").unwrap_err();
    assert_eq!(e.code, "value-ends-in-newline");
}

#[test]
fn multi_line_text_is_carried_whole() {
    let (s, v) = (&schema::mt::SCHEMA, "decode");
    let p = plan(s, sub(s, v), &state_with("line1\nline2\n"), &no_env, "linux").unwrap();
    assert_eq!(p.stdin.as_ref().map(|b| b.to_vec()), Some(b"line1\nline2\n".to_vec()));
}

#[test]
fn off_linux_the_stdin_field_refuses_and_names_in() {
    for (s, v) in VERBS {
        for os in ["macos", "windows"] {
            let e = plan(s, sub(s, v), &state_with("X"), &no_env, os).unwrap_err();
            assert_eq!(e.code, "stdin-field-linux-only", "{} {v} {os}", s.cli_name);
            assert!(
                e.why.contains("Linux-only") && e.why.contains("--in"),
                "{}",
                e.why
            );
        }
    }
}

#[test]
fn a_filled_stdin_field_leaves_no_in_in_argv() {
    for (s, v) in VERBS {
        let sb = sub(s, v);
        let mut st = state_with("X");
        st.values.push((
            "--in".to_string(),
            mnemonic_gui::schema::FlagValue::Path("/tmp/persisted-path".into()),
        ));
        let p = plan(s, sb, &st, &no_env, "linux").unwrap();
        assert!(!p.argv.iter().any(|t| t == "--in"), "{} {v}: {:?}", s.cli_name, p.argv);
        assert!(
            !p.argv.iter().any(|t| t == "/tmp/persisted-path"),
            "{} {v}: {:?}",
            s.cli_name,
            p.argv
        );
    }
}

#[test]
fn an_empty_stdin_field_is_no_source() {
    let (s, v) = (&schema::mt::SCHEMA, "decode");
    let p = plan(s, sub(s, v), &FormState::default(), &no_env, "linux").unwrap();
    assert!(p.stdin.is_none());
}
