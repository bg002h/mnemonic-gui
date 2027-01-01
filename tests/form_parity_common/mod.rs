//! Shared input for the released-program tests. A row describes what was
//! entered. The expected command must come from the test, never the schema.
use mnemonic_gui::{
    form::{
        conditional::STDIN_FIELD_KEY,
        secret_model::SecretLineEdit,
        slot_model::{SlotRow, SlotSubkey},
    },
    schema::{
        FlagKind as K, FlagValue as V, FormState, Schema, SubcommandSchema, TaggedOrIndexedValue,
        TimestampValue,
    },
    secrets::flag_is_secret,
};
use std::collections::BTreeMap;

pub type Pair<'a> = (&'a str, &'a str);

/// A test may be selected without locally installed siblings. Once a binary
/// is requested it must exist, run and identify itself at the mirrored pin.
pub fn binary(schema: &Schema) -> Option<String> {
    let name = format!("{}_BIN", schema.cli_name.to_ascii_uppercase());
    named_binary(schema, &name)
}
pub fn named_binary(schema: &Schema, name: &str) -> Option<String> {
    let path = match std::env::var(name) {
        Ok(p) => p,
        Err(std::env::VarError::NotPresent) => return None,
        Err(_) => panic!("invalid {name}"),
    };
    let output = std::process::Command::new(&path)
        .arg("--version")
        .output()
        .unwrap_or_else(|_| panic!("cannot start {name}"));
    let version = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success()
            && version
                .split_whitespace()
                .take(2)
                .eq(schema.pinned_version.split_whitespace().take(2)),
        "wrong program or version in {name}"
    );
    Some(path)
}

/// Populate the same storage as the form widgets, including repeated secret
/// rows. Never print entered values when a fixture or widget type has drifted.
pub fn form(sub: &SubcommandSchema, pairs: &[Pair<'_>]) -> FormState {
    let mut state = FormState::from_pairs::<_, String>([]);
    let mut secret = |key: String, value: &str| {
        state
            .secret_widgets
            .entry(key)
            .or_default()
            .push(SecretLineEdit::from_text(value));
    };
    for &(name, raw) in pairs {
        match name {
            "pos" | "secret-pos" => {
                let arg = sub.positional_args.first().expect("unexpected positional");
                if arg.secret {
                    secret(format!("positional:{}", arg.name), raw);
                } else {
                    state.positionals.push(raw.to_owned());
                }
                continue;
            }
            "stdin" => {
                assert!(sub.stdin_secret, "no input box for {}", sub.name);
                secret(STDIN_FIELD_KEY.into(), raw);
                continue;
            }
            "--slot" if sub.allows_slots => {
                let (key, value) = raw.split_once('=').expect("slot value");
                let (row, field) = key
                    .strip_prefix('@')
                    .and_then(|s| s.split_once('.'))
                    .expect("slot key");
                state.slots.rows.push(SlotRow {
                    index: row.parse().expect("slot index"),
                    subkey: *SlotSubkey::ALL
                        .iter()
                        .find(|k| k.as_str() == field)
                        .expect("slot field"),
                    value: value.into(),
                });
                continue;
            }
            _ => {}
        }
        let flag = sub
            .flags
            .iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("no {name} field for {}", sub.name));
        let value = match flag.kind {
            K::Text if flag_is_secret(flag) => {
                secret(name.into(), raw);
                continue;
            }
            K::Text => V::Text(raw.into()),
            K::Path { .. } => V::Path(raw.into()),
            K::Boolean => {
                assert!(raw.is_empty(), "toggle {name} takes no value");
                V::Boolean(true)
            }
            K::Number { .. } => V::Number(raw.parse().expect("numeric field")),
            K::Dropdown(options) => {
                assert!(options.contains(&raw), "invalid choice for {name}");
                V::Dropdown(raw.into())
            }
            K::Range => {
                let (lo, hi) = raw.split_once(',').expect("range");
                V::Range(
                    lo.parse().expect("range start"),
                    hi.parse().expect("range end"),
                )
            }
            K::NodeValueComposite(_) | K::SeatRow(_) => {
                let (node, value) = raw.split_once('=').unwrap_or((raw, ""));
                V::NodeValueComposite {
                    node: node.into(),
                    value: value.into(),
                }
            }
            K::Timestamp => V::Timestamp(TimestampValue::Unix(raw.parse().expect("timestamp"))),
            K::TaggedOrIndexed(_) => V::TaggedOrIndexed(match raw.strip_prefix('@') {
                Some(index) => TaggedOrIndexedValue::Indexed(index.parse().expect("index")),
                None => TaggedOrIndexedValue::Tag(raw.into()),
            }),
        };
        state.values.push((name.into(), value));
    }
    state
}

/// Compare independent options without depending on their presentation order.
/// Preserve the verb, each occurrence, value order and the option terminator.
pub fn logical(argv: &[String]) -> BTreeMap<&str, Vec<&str>> {
    let mut fields = BTreeMap::<_, Vec<_>>::new();
    let mut field = "";
    for token in argv {
        if field != "--" && token.starts_with("--") {
            field = token.as_str();
            fields.entry(field).or_default().push("");
        } else {
            fields.entry(field).or_default().push(token.as_str());
        }
    }
    fields
}

/// Nextest runs the comparisons in separate processes. A fresh directory for
/// this run collects only static schema names. Repeated successes are harmless.
pub fn accepted(schema: &Schema, sub: &SubcommandSchema) {
    if let Some(dir) = std::env::var_os("GUI_FORM_COVERAGE") {
        let name = format!("{}-{}", schema.cli_name, sub.name);
        std::fs::write(std::path::PathBuf::from(dir).join(name), []).unwrap();
    }
}
