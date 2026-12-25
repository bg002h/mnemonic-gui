//! Secret output of the new tabs (SPEC_gui_mr_mt_me_tabs §4.2): the output
//! pane masks bearer stdout (a reveal eye shows it), forces a generated
//! passphrase on stderr visible and masked, and warns before Copy writes
//! bearer text to the clipboard. The pane's text is never persisted: it
//! lives in `RunResult` (dropped by `MnemonicGuiApp::clear_result`), not in
//! `PersistedState`.

use crate::app::CliTab;
use crate::schema::SecretOutput;

/// What the pane does for one run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputSecrecy {
    pub mask_stdout: bool,
    pub mask_stderr: bool,
    /// stderr shows even with "show stderr" off (the passphrase is shown once).
    pub force_stderr: bool,
}

/// The warning shown before Copy writes masked output to the clipboard.
pub const COPY_BEARER_WARNING: &str = "This text is a bearer instrument: anyone who reads it can \
use it. Copy writes it to the clipboard, where other programs can read it, and the GUI cannot \
clear it. Copy only if you mean to.";

/// The note on a form whose stderr carries the generated passphrase.
pub const WRITE_IT_DOWN_NOTE: &str = "Tick reveal to see the passphrase, then write it down now \
and keep it apart from the machine.";

/// The same for the new phrase of `ms hashlock --random-phrase`, which must
/// never serve as a passphrase.
pub const WRITE_PHRASE_DOWN_NOTE: &str = "Tick reveal to see the new phrase, then write it down now. \
It is shown only this once. Keep it apart from the machine.";

/// Conceal length, word boundaries and line breaks too.
pub fn mask_text(s: &str) -> String {
    if s.is_empty() {
        String::new()
    } else {
        "••••••••••••".into()
    }
}

/// Classify a run from its argv (`argv[0]` = the binary, then the verb's
/// tokens) through the mirror's `secret_output` attribute.
pub fn classify(argv: &[String]) -> OutputSecrecy {
    let Some(tab) = argv.first().and_then(|b| CliTab::from_bin_name(b)) else {
        return OutputSecrecy::default();
    };
    let sch = crate::form::render_emit::schema_for(tab);
    let rest = &argv[1..];
    let Some(sub) = sch.subcommands.iter().find(|s| {
        let toks = crate::form::invocation::subcommand_tokens(s.name);
        rest.len() >= toks.len() && rest.iter().zip(toks.iter()).all(|(a, b)| a == b)
    }) else {
        return OutputSecrecy::default();
    };
    match sub.secret_output {
        SecretOutput::None => OutputSecrecy::default(),
        SecretOutput::Stdout => OutputSecrecy {
            mask_stdout: true,
            ..Default::default()
        },
        SecretOutput::StdoutWith(flags) => OutputSecrecy {
            mask_stdout: rest.iter().any(|a| flags.contains(&a.as_str())),
            ..Default::default()
        },
        SecretOutput::StdoutWhenValue(flag, values) => OutputSecrecy {
            mask_stdout: flag_has_value(rest, flag, values),
            ..Default::default()
        },
        SecretOutput::StdoutAndStderr => OutputSecrecy {
            mask_stdout: true,
            mask_stderr: true,
            ..Default::default()
        },
        SecretOutput::StdoutAndStderrOnce(flag) => OutputSecrecy {
            mask_stdout: true,
            mask_stderr: true,
            force_stderr: rest.iter().any(|a| a == flag),
        },
        SecretOutput::StderrPassphrase => OutputSecrecy {
            mask_stderr: true,
            force_stderr: true,
            ..Default::default()
        },
    }
}

/// True when `--flag VALUE` or `--flag=VALUE` appears with a value in `values`
/// (the flag may repeat).
fn flag_has_value(rest: &[String], flag: &str, values: &[&str]) -> bool {
    rest.iter().enumerate().any(|(i, a)| {
        if a == flag {
            rest.get(i + 1).is_some_and(|v| values.contains(&v.as_str()))
        } else {
            a.strip_prefix(flag)
                .and_then(|r| r.strip_prefix('='))
                .is_some_and(|v| values.contains(&v))
        }
    })
}
