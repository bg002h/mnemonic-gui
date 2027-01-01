//! Public policy sources, path estimates and an independent address check.
use super::{
    keys::{CONSEQUENCE, HOT},
    public::*,
    reading::{
        checks::{field, key_groups, parts, Address},
        WRONG_DESK,
    },
    CliTab,
};
use crate::secrets;
use egui::Ui;
use serde_json::Value;
use std::collections::BTreeSet;

const COIN_MSG: &str = "Coin type and network disagree.";
const COIN_HELP:&str="Go on when an origin path's coin type (0h or 1h) disagrees with its key or the network; the output is for the run's network, every path is kept as written, and a warning is printed each time";
const EXP_HELP: &str = "Admit key-less paths and unsorted-where-sorted-was-legal, with a warning";
const SOURCE: &str = "Choose one policy source.";
const DESCRIPTOR: &str = "Descriptor";
const TREE: &str = "Policy tree";
const PATH: &str = "Spend path";
const PRESET: &str = "Preset";
const SPEC: &str = "Specification";
const MINI: &str = "Miniscript";

#[derive(Clone, Copy, PartialEq)]
enum Exception {
    Coin,
    Experimental,
    Sigless,
}
impl Exception {
    fn name(self) -> &'static str {
        match self {
            Self::Coin => "Accept coin type mismatch",
            Self::Experimental => "Experimental",
            Self::Sigless => "Sigless branch",
        }
    }
    fn help(self) -> &'static str {
        match self {
            Self::Coin => COIN_HELP,
            Self::Experimental => EXP_HELP,
            Self::Sigless => "An anyone-can-spend path",
        }
    }
}

#[derive(Default, Clone, PartialEq)]
struct Source {
    kind: &'static str,
    value: String,
    network: Option<&'static str>,
    wrapper: Option<&'static str>,
    md_only: bool,
    rate: String,
}
impl Source {
    fn fields(&mut self, ui: &mut Ui, paths: bool) -> bool {
        let kinds: &[&'static str] = if paths {
            &[DESCRIPTOR, MINI]
        } else {
            &[DESCRIPTOR, TREE, PATH, PRESET, SPEC]
        };
        ui.horizontal_wrapped(|ui| {
            for &label in kinds {
                if ui.selectable_label(self.kind == label, label).clicked() && self.kind != label {
                    *self = Self {
                        kind: label,
                        ..Default::default()
                    }
                }
            }
        });
        if self.kind.is_empty() {
            ui.label(SOURCE);
            return false;
        }
        if self.kind == PATH {
            ui.label("Enter one spend path per line in the order you want.");
        }
        let mut stop = field(ui, self.kind, &mut self.value, true);
        if matches!(self.kind, DESCRIPTOR | SPEC) {
            network(ui, &mut self.network)
        }
        if self.kind == MINI || paths && self.kind == DESCRIPTOR {
            ui.label("Fee rate in sat/vB. Leave blank on a descriptor to check origins only.");
            stop |= field(ui, "Fee rate", &mut self.rate, false);
        }
        if matches!(self.kind, PATH | PRESET | TREE) {
            ui.label("Wrapper");
            ui.horizontal_wrapped(|ui| {
                let options: &[(&str, &str)] = if self.kind == TREE {
                    &[("Segwit v0", "segwitv0"), ("Tap", "tap")]
                } else {
                    &[
                        ("Wsh", "wsh"),
                        ("Tr", "tr"),
                        ("Sh-wsh", "sh-wsh"),
                        ("Sh", "sh"),
                    ]
                };
                for &(label, value) in options {
                    ui.selectable_value(&mut self.wrapper, Some(value), label);
                }
            });
            if self.kind != TREE {
                ui.checkbox(&mut self.md_only, "Md only");
            }
        }
        stop
    }
    fn needs(&self) -> Option<Exception> {
        match self.kind {
            DESCRIPTOR => {
                let net = self.network?;
                self.value
                    .split('[')
                    .skip(1)
                    .filter_map(|s| s.split_once(']'))
                    .any(|(origin, _)| {
                        let coin = origin.split('/').nth(2);
                        matches!(coin, Some("0'" | "0h" | "0H")) && net != "mainnet"
                            || matches!(coin, Some("1'" | "1h" | "1H")) && net == "mainnet"
                    })
                    .then_some(Exception::Coin)
            }
            PATH if self
                .value
                .lines()
                .any(|l| l.trim_start().starts_with("keyless,") || l.contains(",unsorted")) =>
            {
                Some(Exception::Experimental)
            }
            SPEC => serde_json::from_str::<Value>(&self.value)
                .ok()
                .and_then(|v| can_skip_key(&v["root"]).then_some(Exception::Sigless)),
            _ => None,
        }
    }
    fn plan(&self, p: &Programs, paths: bool, approval: Option<Exception>) -> Check<Plan> {
        let text = self.value.trim();
        if text.is_empty() {
            return Err(SOURCE.into());
        }
        let mut calls = vec![];
        let mut details = vec![format!("{} · {}", self.kind, text)];
        if let Some(net) = self.network {
            details.push(format!("Network · {}", display_net(net)));
        } else {
            details.push("Network · Not specified by this record".into())
        }
        let needed = self.needs();
        if needed != approval {
            return Err("Review the exception first.".into());
        }
        if let Some(ex) = approval {
            details.push(format!("Exception · {}", ex.name()))
        }
        match self.kind {
            DESCRIPTOR => {
                let net = self.network.ok_or("Choose a network.")?;
                if !secrets::is_public_descriptor(text, true, false) || text.contains(['\r', '\n'])
                {
                    return Err("Check the public descriptor.".into());
                }
                let mut keys = BTreeSet::new();
                for token in text.split(|c: char| !c.is_ascii_alphanumeric()) {
                    if token.parse::<bitcoin::bip32::Xpub>().is_ok() && !keys.insert(token) {
                        return Err("Repeated key. Check each threshold and key slot.".into());
                    }
                }
                let mut call = Call::new(
                    p,
                    CliTab::Md,
                    "decompose",
                    &["--network", net, "--in", "-", "--emit", "all"],
                )?;
                if approval == Some(Exception::Coin) {
                    call.args.push("--accept-coin-type-mismatch".into());
                }
                calls.push(call.with_lines(vec![text.into()])?);
                details.push(
                    "Keep key order and all origins. Check the template, keys and fingerprints."
                        .into(),
                );
            }
            TREE => {
                if !secrets::is_public_descriptor(text, true, true) || text.starts_with('-') {
                    return Err("Check the policy tree.".into());
                }
                let wrapper = self.wrapper.ok_or("Choose a wrapper.")?;
                details.push(format!("Context · {wrapper}"));
                calls.push(Call::new(
                    p,
                    CliTab::Md,
                    "compile",
                    &["--context", wrapper, "--json", text],
                )?);
            }
            PATH | PRESET => {
                let wrapper = self.wrapper.ok_or("Choose a wrapper.")?;
                let mut c = Call::new(p, CliTab::Md, "compose", &["--wrapper", wrapper, "--json"])?;
                if self.kind == PRESET && text.lines().count() != 1 {
                    return Err(SOURCE.into());
                }
                for row in text.lines().map(str::trim) {
                    if !safe_spend(row) {
                        return Err("Check the spend path, lock and hash.".into());
                    }
                    let flag = if self.kind == PATH {
                        "--spend-path"
                    } else {
                        "--scheme"
                    };
                    c.args.extend([flag.into(), row.into()])
                }
                if approval == Some(Exception::Experimental) {
                    c.args.push("--experimental".into())
                }
                if self.md_only {
                    c.args.push("--md-only".into())
                }
                details.push(format!(
                    "Wrapper {wrapper} · Md only {} · Preserve path order",
                    if self.md_only { "on" } else { "off" }
                ));
                calls.push(c);
            }
            SPEC => {
                let obj: Value =
                    serde_json::from_str(text).map_err(|_| "Check the public specification.")?;
                if obj.get("root").is_none() || !safe_spec(&obj) {
                    return Err("Check the public specification.".into());
                }
                let net = self.network.ok_or("Choose a network.")?;
                let mut c = Call::new(
                    p,
                    CliTab::Mnemonic,
                    "build-descriptor",
                    &[
                        "--network",
                        net,
                        "--spec",
                        "-",
                        "--format",
                        "descriptor",
                        "--json",
                        "--no-auto-repair",
                    ],
                )?;
                if approval == Some(Exception::Sigless) {
                    c.args.extend(["--allow".into(), "sigless-branch".into()])
                }
                calls.push(c.with_lines(vec![obj.to_string()])?);
            }
            MINI if paths => {
                if !secrets::is_public_descriptor(text, true, true) {
                    return Err("Check the public Miniscript.".into());
                }
            }
            _ => return Err(SOURCE.into()),
        }
        if paths && (self.kind == MINI || !self.rate.is_empty()) {
            let rate = self
                .rate
                .parse::<f64>()
                .ok()
                .filter(|r| r.is_finite() && *r > 0.)
                .ok_or("Choose a positive fee rate.")?;
            let flag = if self.kind == MINI {
                "--miniscript"
            } else {
                "--descriptor"
            };
            details.push(format!(
                "Fee rate {rate} sat/vB · Compare WSH and TR per spending path."
            ));
            calls.push(Call::new(
                p,
                CliTab::Mnemonic,
                "compare-cost",
                &[flag, text, "--feerate", &rate.to_string(), "--json"],
            )?);
        }
        Ok(Plan {
            operation: if paths { "comparison" } else { "policy" },
            calls,
            details,
        })
    }
    fn result(&self, replies: &[Reply], paths: bool) -> Check<Vec<String>> {
        let mut lines = vec![self.value.clone()];
        let first = replies.first().ok_or(UNKNOWN)?;
        match self.kind {
            DESCRIPTOR => {
                let text = std::str::from_utf8(&first.output).map_err(|_| UNKNOWN)?;
                let mut pieces = text
                    .lines()
                    .filter(|l| !l.is_empty() && !l.starts_with('#'));
                let template = pieces
                    .next()
                    .filter(|s| secrets::is_public_descriptor(s, true, false))
                    .ok_or(UNKNOWN)?;
                lines.push(format!("Template · {template}"));
                let mut count = 0;
                let value = plain_origins(&self.value);
                for t in pieces.filter(|s| !s.starts_with("--fingerprint ")) {
                    if !secrets::proven_public(t) || !value.contains(&plain_origins(t)) {
                        return Err(UNKNOWN.into());
                    }
                    count += 1;
                    lines.push(format!("Key {count} · {t}"));
                }
                if count == 0 {
                    return Err(UNKNOWN.into());
                }
                if paths && self.rate.is_empty() {
                    lines.push("Fee rate unspecified · Costs and upper bounds unchecked.".into())
                }
            }
            TREE | PATH | PRESET | SPEC => {
                let value = first.json()?;
                let template = if self.kind == SPEC {
                    &value["bip388"]["description_template"]
                } else {
                    &value["template"]
                };
                let template = template
                    .as_str()
                    .filter(|s| secrets::is_public_descriptor(s, true, false))
                    .ok_or(UNKNOWN)?;
                lines.push(format!("Template · {template}"));
                if template.contains("sortedmulti") {
                    lines.push("Canonical key sorting applies at derivation.".into())
                }
                if self.kind == TREE {
                    lines.push(
                        "The compiler chose this arrangement. Compare each path with the source."
                            .into(),
                    )
                }
                if self.kind == PATH || self.kind == PRESET {
                    lines.push("Origin-free template. Check the actual origins before use. Coordinator compatibility unchecked.".into());
                }
            }
            MINI => {}
            _ => return Err(UNKNOWN.into()),
        }
        if paths && !self.rate.is_empty() {
            let v = replies.last().ok_or(UNKNOWN)?.json()?;
            let rate = v["feerate_sat_per_vb"].as_f64().ok_or(UNKNOWN)?;
            if Some(rate) != self.rate.parse::<f64>().ok()
                || v["subcommand"] != "compare-cost"
                || v["input"]["value"] != self.value.trim()
            {
                return Err(UNKNOWN.into());
            }
            lines.push(format!("Fee rate {rate} sat/vB · Per-path estimates, rounded separately. Final transaction cost unchecked."));
            if let Some(key) = v.get("keypath_spend").filter(|k| !k.is_null()) {
                let n = |k: &str| key[k].as_u64().ok_or(UNKNOWN);
                lines.push(format!(
                    "Key path · Key 1 alone · {} vB · {} sats",
                    n("vbytes")?,
                    n("sats")?
                ));
                lines.push("The paths below are the script paths. They count their own keys from key[0], without Key 1.".into());
            }
            let rows = v["conditions"]
                .as_array()
                .filter(|r| !r.is_empty())
                .ok_or(UNKNOWN)?;
            for (i, row) in rows.iter().enumerate() {
                let label = row["label"]
                    .as_str()
                    .filter(|l| {
                        l.len() < 512
                            && !l.chars().any(char::is_control)
                            && !secrets::text_holds_private_key(l)
                    })
                    .ok_or(UNKNOWN)?;
                let n = |k: &str| row[k].as_u64().ok_or(UNKNOWN);
                lines.push(format!(
                    "Path {} · {label} · WSH {} vB · {} sats · TR {} vB · {} sats",
                    i + 1,
                    n("wsh_vbytes")?,
                    n("wsh_sats")?,
                    n("tr_vbytes")?,
                    n("tr_sats")?
                ));
            }
        }
        for text in [NO_KEY, FAR] {
            if replies.iter().any(|reply| reply.remarks.contains(&text)) {
                lines.push(text.into())
            }
        }
        let marked = |reply: &Reply| reply.warning || !reply.remarks.is_empty();
        if replies.iter().any(marked) {
            lines.push("Program warning · Check each origin, spending condition and coordinator before use. No export available.".into())
        }
        Ok(lines)
    }
}
/// The same text with every origin in lower case and with ' for h (BIP 380).
fn plain_origins(s: &str) -> String {
    let mut pieces = s.split('[');
    let mut out = pieces.next().unwrap_or("").to_owned();
    for piece in pieces {
        let (origin, rest) = piece.split_once(']').unwrap_or(("", piece));
        out.push('[');
        out.push_str(&origin.to_ascii_lowercase().replace('h', "'"));
        out.push(']');
        out.push_str(rest);
    }
    out
}
fn display_net(s: &str) -> &str {
    match s {
        "mainnet" => "Mainnet",
        "signet" => "Signet",
        "regtest" => "Regtest",
        "testnet" => "Testnet",
        _ => "Not specified by this record",
    }
}
fn safe_spend(row: &str) -> bool {
    !row.is_empty()
        && !row.starts_with('-')
        && row.split(',').all(|token| {
            if let Some((name, value)) = token.split_once('=') {
                match name {
                    "sha256" | "hash256" => secrets::is_hex_of(value, &[64]),
                    "ripemd160" | "hash160" => secrets::is_hex_of(value, &[40]),
                    _ => {
                        name.len() <= 24
                            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                            && value.len() <= 11
                            && value.trim_end_matches(['u', 't']).parse::<u32>().is_ok()
                    }
                }
            } else {
                token.len() <= 31 && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            }
        })
}
fn safe_spec(v: &Value) -> bool {
    match v {
        Value::Object(o) => o.iter().all(|(k, v)| {
            k.len() < 32 && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && safe_spec(v)
        }),
        Value::Array(a) => a.iter().all(safe_spec),
        Value::Number(n) => n.as_u64().is_some_and(|n| n <= u32::MAX.into()),
        Value::String(s) => {
            secrets::proven_public(s)
                || matches!(
                    s.as_str(),
                    "wsh"
                        | "sh-wsh"
                        | "tr"
                        | "sh"
                        | "v"
                        | "s"
                        | "c"
                        | "d"
                        | "j"
                        | "a"
                        | "n"
                        | "l"
                        | "u"
                        | "t"
                )
        }
        _ => false,
    }
}
fn can_skip_key(v: &Value) -> bool {
    let Some(o) = v.as_object() else { return false };
    o.iter().any(|(k, n)| match k.as_str() {
        "older" | "after" | "sha256" | "hash256" | "hash160" | "ripemd160" => true,
        "wrap" => can_skip_key(&n["sub"]),
        key if key.starts_with("or_") => n.as_array().is_some_and(|a| a.iter().any(can_skip_key)),
        key if key.starts_with("and_") => n.as_array().is_some_and(|a| a.iter().all(can_skip_key)),
        _ => false,
    })
}

#[derive(Default)]
pub(super) struct Policy {
    source: Source,
    address: Address,
    ask: Option<Exception>,
    approved: Option<Exception>,
    pub run: Run,
    closed: bool,
    result: Vec<String>,
    hot: Option<bool>,
    undo: Option<(usize, usize)>,
}
impl Policy {
    fn shared(&mut self, ui: &mut Ui, p: &Programs) -> bool {
        let before = self.address.clone();
        if self.address.fields(ui) {
            return true;
        }
        if self.address != before {
            self.hot = None;
            self.undo = None;
            self.run.error = None;
        }
        let groups = key_groups(&parts(&self.address.keys));
        let mut swap = None;
        if let Ok(mut groups) = groups {
            for i in 0..groups.len() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("Key {}", i + 1));
                        if ui
                            .add_enabled(i > 0, egui::Button::new("Move up"))
                            .clicked()
                        {
                            swap = Some((i, i - 1))
                        }
                        if ui
                            .add_enabled(i + 1 < groups.len(), egui::Button::new("Move down"))
                            .clicked()
                        {
                            swap = Some((i, i + 1))
                        }
                    })
                });
            }
            if let Some((a, b)) = self
                .undo
                .filter(|&(a, b)| a < groups.len() && b < groups.len())
            {
                if ui.button("Undo order").clicked() {
                    swap = Some((a, b));
                    self.undo = None;
                }
            }
            if let Some((a, b)) = swap {
                groups.swap(a, b);
                self.address.keys = groups.concat().join("\n");
                self.hot = None;
                self.run.error = None;
                self.undo = Some((a, b));
            }
        }
        ui.label(HOT);
        ui.selectable_value(&mut self.hot, Some(false), "No");
        ui.selectable_value(&mut self.hot, Some(true), "Yes or not sure");
        if ui.button("Check shared wallet").clicked() {
            let plan = if self.hot != Some(false) {
                Err("Check the hot device before requesting an address.".into())
            } else if self.address.keys.trim().is_empty() || self.address.policy.trim().is_empty() {
                Err("Add key cards and a policy. Open seats remain unchecked.".into())
            } else {
                self.address.plan(p).map(|mut plan| {
                    plan.operation = "check";
                    plan.details.push(
                        "Hot device loss · No · Compare the whole address. Possession unchecked."
                            .into(),
                    );
                    plan
                })
            };
            self.run.review(plan)
        }
        false
    }
    fn consequence(&self, e: Exception) -> &'static str {
        let keyless = self
            .source
            .value
            .lines()
            .any(|l| l.trim_start().starts_with("keyless,"));
        match e {
            Exception::Coin => CONSEQUENCE,
            Exception::Experimental if !keyless => {
                "This removes a policy check. Money on the affected path can be stuck or cost more to spend."
            }
            _ => NO_KEY,
        }
    }
    fn prompt(&mut self, ui: &mut Ui, e: Exception) {
        if matches!(e, Exception::Coin) {
            ui.label(COIN_MSG);
            ui.label(display_net(self.source.network.unwrap_or("")));
        }
        ui.strong(format!("{} changes this check", e.name()));
        ui.label(&self.source.value);
        ui.label(self.consequence(e));
        ui.label(e.help());
        if ui.button(format!("Apply {} once", e.name())).clicked() {
            self.approved = Some(e);
            self.ask = None
        }
        if ui.button("Go back").clicked() {
            self.ask = None;
            self.approved = None;
        }
    }
    pub fn show(&mut self, ui: &mut Ui, p: &Programs, id: &str) -> bool {
        let paths = id == "policy/3";
        let check = id == "policy/4";
        if self.closed {
            ui.label(WRONG_DESK);
            return false;
        }
        if self.run.reviewing() {
            if let Some(replies) = self.run.show(ui) {
                let outcome = if check {
                    self.address.result(&replies[0])
                } else {
                    self.source.result(&replies, paths)
                };
                match outcome {
                    Ok(mut lines) => {
                        if let Some(e) = self.approved {
                            lines.push(format!("Exception used · {}", e.name()));
                            lines.push(self.consequence(e).into());
                        }
                        if check {
                            lines.push("Key possession · Unchecked. A descriptor alone gives no proof of possession.".into());
                        }
                        self.result = lines;
                    }
                    Err(e) => self.run.error = Some(e),
                }
            }
            if !self.run.reviewing() {
                self.approved = None;
                self.hot = None;
            }
            return false;
        }
        if !self.result.is_empty() {
            ui.heading(
                if self.result.iter().any(|v| {
                    v.starts_with("Exception used")
                        || v.starts_with("Program warning")
                        || v == UNTIED
                        || v == FAR
                }) {
                    "Completed with warnings"
                } else {
                    "Completed"
                },
            );
            ui.label("Program status 0");
            for line in &self.result {
                ui.label(line);
            }
            if ui.button("Edit").clicked() {
                self.result.clear();
            }
            return ui.button("Finish").clicked();
        }
        if let Some(e) = self.ask {
            self.prompt(ui, e);
            return false;
        }
        let stop = if check {
            self.shared(ui, p)
        } else {
            let before = self.source.clone();
            let stop = self.source.fields(ui, paths);
            if before != self.source {
                self.approved = None;
                self.run.error = None
            }
            if !stop
                && ui
                    .button(if paths {
                        "Compare paths"
                    } else {
                        "Build policy"
                    })
                    .clicked()
            {
                if let Some(ex) = self.source.needs().filter(|e| self.approved != Some(*e)) {
                    self.ask = Some(ex)
                } else {
                    self.run.review(self.source.plan(p, paths, self.approved))
                }
            }
            stop
        };
        if stop {
            *self = Self::default();
            self.closed = true
        } else {
            self.run.show(ui);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    #[test]
    #[ignore = "uses the pinned public compiler and toolkit"]
    fn compiler_preset_and_public_tree_are_distinct_operations() {
        let p = [(CliTab::Md, "MD_BIN"), (CliTab::Mnemonic, "MNEMONIC_BIN")]
            .into_iter()
            .map(|(tool, key)| {
                (
                    tool,
                    super::super::program::Program {
                        executable: Some(std::env::var_os(key).unwrap().into()),
                        ..Default::default()
                    },
                )
            })
            .collect();
        for (kind, value, wrapper, verb, expected) in [
            (
                TREE,
                "and(pk(@0),older(144))",
                Some("segwitv0"),
                "compile",
                "older(144)",
            ),
            (
                PRESET,
                "kofn-recovery,2of3,older=26280",
                Some("wsh"),
                "compose",
                "older(26280)",
            ),
            (
                SPEC,
                include_str!("../../tests/fixtures/tasks/public-tree.json"),
                None,
                "build-descriptor",
                "older(144)",
            ),
        ] {
            let mut source = Source {
                kind,
                value: value.into(),
                wrapper,
                network: (kind == SPEC).then_some("signet"),
                md_only: kind == PRESET,
                ..Default::default()
            };
            let plan = source
                .plan(&p, false, None)
                .unwrap_or_else(|e| panic!("{kind}: {e}"));
            assert_eq!(plan.calls[0].verb, verb);
            assert_eq!(plan.calls[0].lines.is_empty(), kind != SPEC);
            let result = source
                .result(&plan.execute(&AtomicBool::new(false)).unwrap(), false)
                .unwrap();
            assert!(result
                .iter()
                .any(|s| s.starts_with("Template") && s.contains(expected)));
            source.value.clear();
            assert!(source.plan(&p, false, None).is_err());
        }
    }
    #[test]
    fn one_approval_never_applies_to_another_check() {
        let p = Programs::new();
        let mut source = Source {
            kind: PATH,
            value: "keyless,sha256=00,older=144".into(),
            wrapper: Some("wsh"),
            ..Default::default()
        };
        assert!(source.needs() == Some(Exception::Experimental));
        assert!(!safe_spend(&source.value));
        assert!(source.plan(&p, false, Some(Exception::Coin)).is_err());
        source.kind = MINI;
        source.value = "pk(A)".into();
        source.rate = "2".into();
        assert!(source.needs().is_none());
        assert!(source
            .plan(&p, true, Some(Exception::Experimental))
            .is_err());
    }
    #[test]
    fn unsorted_keys_alone_do_not_imply_keyless_spending() {
        let mut policy = Policy::default();
        policy.source.value = "2of3,unsorted".into();
        assert_ne!(policy.consequence(Exception::Experimental), NO_KEY);
        policy
            .source
            .value
            .push_str("\nkeyless,sha256=00,older=144");
        assert_eq!(policy.consequence(Exception::Experimental), NO_KEY);
    }
}
