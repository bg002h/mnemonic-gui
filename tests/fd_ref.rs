//! `@fd:N`: a secret on a descriptor of its own, where the CLI takes it
//! (`ChannelKind::FdRef`).
//!
//! The pinned `mnemonic` may not take `@fd:N` yet, so the cells are put into a
//! copy of the table here. What the pinned CLI does with a cell the committed
//! table holds is T2's and T3''s to test.
#![cfg(target_os = "linux")]

use mnemonic_gui::form::channels::copy::copy_commands_with;
use mnemonic_gui::form::channels::{
    channel_table, plan_with, policy, Channel, ChannelKind, ChannelTable,
};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::schema::{mnemonic::SCHEMA, FlagValue, FormState, SubcommandSchema};

const PHRASE: &str = "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong";
const PASSPHRASE: &str = " two words ";

/// The committed table, with `@fd:N` wherever `mnemonic` takes `@env:VAR`.
fn with_fd_ref() -> ChannelTable {
    let mut t = channel_table().clone();
    for (key, row) in t.iter_mut() {
        let env = row.channels.iter().any(|c| c.kind == ChannelKind::EnvRef);
        let has = row.channels.iter().any(|c| c.kind == ChannelKind::FdRef);
        if key.starts_with("mnemonic ") && env && !has {
            row.channels.push(Channel {
                kind: ChannelKind::FdRef,
                flag: None,
                terminator: Some("\r\n".into()),
            });
        }
    }
    t
}

/// The committed table without `@fd:N`.
fn without_fd_ref() -> ChannelTable {
    let mut t = channel_table().clone();
    for row in t.values_mut() {
        row.channels.retain(|c| c.kind != ChannelKind::FdRef);
    }
    t
}

fn restore() -> &'static SubcommandSchema {
    SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == "restore")
        .expect("restore is a form")
}

/// `mnemonic restore` with a phrase and a passphrase typed in.
fn phrase_and_passphrase() -> FormState {
    let mut state = FormState::from_pairs(vec![
        ("--from", FlagValue::Text(format!("phrase={PHRASE}"))),
        ("--network", FlagValue::Dropdown("mainnet".into())),
    ]);
    state.secret_widgets.insert(
        "--passphrase".into(),
        vec![SecretLineEdit::from_text(PASSPHRASE)],
    );
    state
}

#[test]
fn the_second_secret_takes_a_descriptor_and_not_the_environment() {
    let no_env = |_: &str| None;
    let state = phrase_and_passphrase();
    let p = plan_with(
        &SCHEMA,
        restore(),
        &state,
        &no_env,
        "linux",
        &with_fd_ref(),
        policy(),
    )
    .expect("plans");
    assert!(p.env.is_empty(), "nothing in the environment");
    let words = [PASSPHRASE.as_bytes(), b"\r\n"].concat();
    assert_eq!(
        p.stdin.as_deref(),
        Some(&words),
        "the passphrase is on stdin"
    );
    assert_eq!(p.fds.len(), 1);
    assert_eq!(p.fds[0].0, 3);
    assert_eq!(p.fds[0].1.as_slice(), [PHRASE.as_bytes(), b"\r\n"].concat());
    let at = p
        .argv
        .iter()
        .position(|t| t == "phrase=@fd:3")
        .expect("the phrase's token");
    assert_eq!(p.argv[at - 1], "--from");
    assert!(p.mask.iter().all(|m| !m));
    let lines: Vec<String> = p.bindings.iter().map(|b| b.line()).collect();
    assert!(
        lines.contains(&"--from phrase= ← socket fd via `@fd:3` + '\\r\\n' (typed)".to_string()),
        "{lines:?}"
    );
}

#[test]
fn copy_never_names_the_windows_own_descriptor() {
    let no_env = |_: &str| None;
    let state = phrase_and_passphrase();
    let copy =
        |t: &ChannelTable| copy_commands_with(&SCHEMA, restore(), &state, &no_env, t, policy());
    let with = copy(&with_fd_ref());
    assert_eq!(with, copy(&without_fd_ref()));
    let posix = with.0.text().expect("Copy is on");
    assert!(posix.contains("phrase=@env:MNEMONIC_GUI_S0"), "{posix}");
}

#[test]
fn a_public_field_cannot_name_a_descriptor() {
    let state = FormState::from_pairs(vec![("--from", FlagValue::Text("xpub=@fd:3".into()))]);
    let refused = |s: &FormState| {
        plan_with(
            &SCHEMA,
            restore(),
            s,
            &|_: &str| None,
            "linux",
            &with_fd_ref(),
            policy(),
        )
        .expect_err("refused")
    };
    let e = refused(&state);
    assert!(
        ["C1-reserved-name", "invalid-public-input"].contains(&e.code),
        "{e}"
    );
    let typed = FormState::from_pairs(vec![("--from", FlagValue::Text("phrase=@fd:3".into()))]);
    assert_eq!(refused(&typed).code, "value-looks-like-a-channel");
}
