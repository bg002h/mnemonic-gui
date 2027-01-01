use super::*;
use crate::tasks::public::*;
use egui::Ui;

pub(in crate::tasks) fn field(ui: &mut Ui, label: &str, dst: &mut String, multi: bool) -> bool {
    entry(ui, label, dst, multi, Kind::Key)
}
pub(in crate::tasks) fn concealed(ui: &mut Ui, label: &str, dst: &mut String) -> bool {
    entry(ui, label, dst, true, Kind::Transaction)
}
fn entry(ui: &mut Ui, label: &str, dst: &mut String, multi: bool, kind: Kind) -> bool {
    let caption = ui.label(label);
    let mut stop = None;
    let mut input = Checked {
        kind,
        dst,
        stop: &mut stop,
    };
    let edit = if multi {
        egui::TextEdit::multiline(&mut input).desired_rows(2)
    } else {
        egui::TextEdit::singleline(&mut input)
    };
    let response = edit
        .password(kind.words() || kind == Kind::Transaction)
        .desired_width(f32::INFINITY)
        .id_salt(label)
        .show(ui);
    response.response.clone().labelled_by(caption.id);
    let mut state = response.state;
    state.clear_undoer();
    state.store(ui.ctx(), response.response.id);
    // The field is empty now. Say why until something is entered or the page closes.
    let id = response.response.id.with("refused");
    let now = ui.ctx().cumulative_pass_nr();
    let refused = stop.filter(|s| *s != WRONG_DESK).or_else(|| {
        ui.data(|d| d.get_temp::<(u64, &'static str)>(id))
            .filter(|(seen, _)| seen + 1 >= now && stop.is_none() && dst.is_empty())
            .map(|(_, text)| text)
    });
    if let Some(text) = refused {
        ui.data_mut(|d| d.insert_temp(id, (now, text)));
        ui.label(text);
    }
    stop == Some(WRONG_DESK)
}
fn hex(v: &str, n: usize) -> bool {
    v.len() == n && v.bytes().all(|x| x.is_ascii_hexdigit())
}
pub(in crate::tasks) fn parts(s: &str) -> Vec<String> {
    let mut rows: Vec<String> = vec![];
    for line in s.lines() {
        for (i, token) in line.split_whitespace().enumerate() {
            let head = token.get(..3).unwrap_or("").to_ascii_lowercase();
            if i == 0 || matches!(head.as_str(), "mk1" | "md1" | "mt1" | "mr1") {
                rows.push(token.to_owned());
            } else if let Some(last) = rows.last_mut() {
                last.push_str(token);
            }
        }
    }
    rows.iter().map(|s| plain(Kind::Key, s)).collect()
}
pub(in crate::tasks) fn key_groups(rows: &[String]) -> Check<Vec<Vec<String>>> {
    let mut groups = vec![];
    let mut rest = rows;
    while let Some(first) = rest.first() {
        let count = part(Kind::Key, first).ok_or("Check the key cards.")?.count;
        if count == 0 || count > rest.len() {
            return Err("Missing part. Check the key cards.".into());
        }
        let (group, tail) = rest.split_at(count);
        clean(Kind::Key, group)?;
        groups.push(group.to_vec());
        rest = tail;
    }
    Ok(groups)
}
pub(in crate::tasks) fn seating_error(args: &[String], stderr: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(stderr).ok()?;
    if !text.contains("md: seating refused:") {
        return None;
    }
    let i = args.iter().position(|v| v == "--from-mk1")?;
    if let Some((_, unused)) = text.split_once("Cards left over") {
        let groups = key_groups(&args[i + 1..]).ok()?;
        let mut conflicts = vec![];
        for (n, g) in groups.iter().enumerate() {
            let Some(id) = part(Kind::Key, &g[0])?.set else {
                continue;
            };
            if unused
                .lines()
                .any(|line| line.trim_start().starts_with(&format!("{id:05x} ")))
            {
                conflicts.push(format!("Key {} conflicts with this policy.", n + 1))
            }
        }
        if !conflicts.is_empty() {
            return Some(conflicts.join(" "));
        }
    }
    text.contains("Unfilled slots")
        .then(|| "Open seat. Add missing key cards.".into())
}
fn clean(kind: Kind, rows: &[String]) -> Check<()> {
    if read(kind, rows)?.corrected {
        return Err(UNRESOLVED.into());
    }
    Ok(())
}

#[derive(Default, Clone, PartialEq)]
pub(in crate::tasks) struct Address {
    pub policy: String,
    pub keys: String,
    pub expected: String,
    pub index: String,
    pub network: Option<&'static str>,
    pub branch: Option<u32>,
}
impl Address {
    pub fn fields(&mut self, ui: &mut Ui) -> bool {
        let mut stop = field(ui, "Expected address", &mut self.expected, false);
        stop |= field(ui, "Policy", &mut self.policy, true);
        stop |= field(ui, "Keys", &mut self.keys, true);
        network(ui, &mut self.network);
        ui.horizontal_wrapped(|ui| {
            ui.label("Branch");
            ui.selectable_value(&mut self.branch, Some(0), "Receive");
            ui.selectable_value(&mut self.branch, Some(1), "Change");
        });
        stop | field(ui, "Index", &mut self.index, false)
    }
    pub fn plan(&self, p: &Programs) -> Check<Plan> {
        let net = self.network.ok_or("Choose a network.")?;
        let branch = self.branch.ok_or("Choose a branch.")?;
        let idx = self
            .index
            .parse::<u32>()
            .ok()
            .filter(|n| *n < 1 << 31)
            .ok_or("Check the index.")?;
        self.expected
            .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
            .map_err(|_| "Check the expected address.")?;
        let policy = parts(&self.policy);
        let keys = parts(&self.keys);
        let label = if branch == 0 { "receive" } else { "change" };
        let mut details = vec![
            format!(
                "Network {} · {} · index {idx} · count 1",
                match net {
                    "signet" => "Signet",
                    "regtest" => "Regtest",
                    "testnet" => "Testnet",
                    _ => "Mainnet",
                },
                if branch == 0 { "Receive" } else { "Change" }
            ),
            format!("Expected address {}", self.expected),
            "No exceptions · Key origins as recorded · Identity unchecked".into(),
        ];
        let call = if !policy.is_empty() {
            clean(Kind::Policy, &policy)?;
            details.extend(policy.clone());
            let mut c = Call::new(
                p,
                CliTab::Md,
                "address",
                &[
                    "--json",
                    "--network",
                    net,
                    "--chain",
                    &branch.to_string(),
                    "--index",
                    &idx.to_string(),
                    "--count",
                    "1",
                ],
            )?;
            c.args.extend(policy);
            if !keys.is_empty() {
                key_groups(&keys)?;
                details.extend(keys.clone());
                c.args.push("--from-mk1".into());
                c.args.extend(keys)
            }
            c
        } else {
            clean(Kind::Key, &keys)?;
            details.extend(keys.clone());
            details.push("Single key · address type from its origin".into());
            Call::new(
                p,
                CliTab::Mk,
                "address",
                &[
                    "--json",
                    "--network",
                    net,
                    "--chain",
                    label,
                    "--range",
                    &format!("{idx},{idx}"),
                    "-",
                ],
            )?
            .with_lines(keys)?
        };
        Ok(Plan {
            operation: "address",
            calls: vec![call],
            details,
        })
    }
    pub fn result(&self, r: &Reply) -> Check<Vec<String>> {
        let j = r.json()?;
        let a = j["addresses"]
            .as_array()
            .filter(|v| v.len() == 1)
            .ok_or(UNKNOWN)?
            .first()
            .ok_or(UNKNOWN)?;
        let addr = a["address"].as_str().ok_or(UNKNOWN)?;
        let parsed = addr
            .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
            .map_err(|_| UNKNOWN)?;
        let net = self.network.ok_or(UNKNOWN)?;
        if r.warning
            || j["corrected"] == true
            || j["network"] != net
            || a["chain"] != self.branch.ok_or(UNKNOWN)?
            || a["index"] != self.index.parse::<u32>().map_err(|_| UNKNOWN)?
            || !parsed.is_valid_for_network(match net {
                "mainnet" => bitcoin::Network::Bitcoin,
                "signet" => bitcoin::Network::Signet,
                "regtest" => bitcoin::Network::Regtest,
                "testnet" => bitcoin::Network::Testnet,
                _ => return Err(UNKNOWN.into()),
            })
        {
            return Err(UNKNOWN.into());
        }
        // Capitals, as in a QR code, spell the same bech32 address.
        let same = self.expected.parse().is_ok_and(|e| parsed == e);
        let verdict = if same {
            "Address · Matches"
        } else {
            "Address differs. Check branch and index."
        };
        let mut lines = vec![
            format!(
                "Network {net} · {} · index {}",
                if self.branch == Some(1) {
                    "Change"
                } else {
                    "Receive"
                },
                self.index
            ),
            "Expected address".into(),
            self.expected.clone(),
            "Derived address".into(),
            addr.to_owned(),
            if !same {
                "Address · Differs"
            } else {
                "Comparison"
            }
            .into(),
            verdict.into(),
            "No balance checked.".into(),
            "This does not say that the address is safe. If a device of this set was lost, stolen or out of your control, do not receive here."
                .into(),
        ];
        let shown = r.remarks.iter().filter(|s| !s.is_empty());
        lines.extend(shown.map(|s| s.to_string()));
        Ok(lines)
    }
}

#[derive(Default)]
pub(in crate::tasks) struct Checks {
    pub run: Run,
    kind: Option<Kind>,
    record: String,
    key: String,
    origin: String,
    policy: String,
    set: String,
    address: Address,
    result: Vec<String>,
    closed: bool,
}
impl Checks {
    pub fn take(&mut self, reader: &Reader) {
        if let Some(r) = reader.original.as_ref().filter(|_| reader.confirmed) {
            self.kind = reader.kind;
            self.record = r.parts.join("\n");
        }
    }
    fn identity(&self, p: &Programs) -> Check<Plan> {
        let k = self.kind.ok_or("Choose a record.")?;
        let rows = if k.words() {
            self.record.lines().map(str::to_owned).collect()
        } else {
            parts(&self.record)
        };
        clean(k, &rows)?;
        let rows: Vec<_> = rows.iter().map(|v| plain(k, v)).collect();
        let mut details = vec!["No exceptions · Identity unchecked until compared".into()];
        if k != Kind::Refugium {
            details.push("Network · Not specified by this record".into())
        }
        if !k.words() {
            details.extend(rows.clone())
        } else {
            details.push(format!("{} public plates, in entered order", rows.len()))
        }
        for (label, value) in [
            ("Expected key", &self.key),
            ("Expected origin", &self.origin),
            ("Expected policy", &self.policy),
            ("Expected set", &self.set),
        ] {
            if !value.is_empty() {
                details.push(format!("{label} {value}"))
            }
        }
        if !self.key.is_empty() && self.key.parse::<bitcoin::bip32::Xpub>().is_err() {
            return Err("Check the expected key.".into());
        }
        if !self.origin.is_empty() && !valid_origin(&self.origin) {
            return Err("Check the expected origin.".into());
        }
        if (!self.policy.is_empty() && !hex(&self.policy, 32))
            || (!self.set.is_empty() && !hex(&self.set, 16))
        {
            return Err("Check the expected identifier.".into());
        }
        let call =
            match k {
                Kind::Key => Call::new(p, CliTab::Mk, "decode", &["--in", "-", "--json"])?
                    .with_lines(rows)?,
                Kind::Policy => Call::new(p, CliTab::Md, "inspect", &["--in", "-", "--json"])?
                    .with_lines(rows)?,
                Kind::Transaction => Call::new(p, CliTab::Mt, "decode", &["--offline", "--json"])?
                    .with_lines(rows)?,
                Kind::Refugium => {
                    let net = self.address.network.ok_or("Choose a network.")?;
                    details.push(format!("Network {net}"));
                    let mut c = Call::new(p, CliTab::Mr, "decode", &["--network", net])?;
                    c.args.extend(rows);
                    c
                }
                Kind::KeyWords | Kind::PolicyWords => {
                    if rows.len() == 1 {
                        Call::new(
                            p,
                            CliTab::Mnemonic,
                            "word-card",
                            &["--decode", "-", "--json"],
                        )?
                        .with_lines(rows)?
                    } else {
                        let mut c =
                            Call::new(p, CliTab::Mnemonic, "word-card", &["--decode", "--json"])?;
                        for r in rows {
                            if r.split_whitespace().count() <= 24 {
                                return Err(WRONG_DESK.into());
                            }
                            c.args.extend(["--decode-plate".into(), r]);
                        }
                        c
                    }
                }
            };
        Ok(Plan {
            operation: "comparison",
            calls: vec![call],
            details,
        })
    }
    fn verdict(&self, r: &Reply) -> Check<Vec<String>> {
        if r.warning {
            return Err(UNKNOWN.into());
        }
        let mut checks = vec![];
        match self.kind.ok_or(UNKNOWN)? {
            Kind::Key => {
                let j = r.json()?;
                if j["corrected"] != false {
                    return Err(UNRESOLVED.into());
                }
                let key = j["xpub"].as_str().ok_or(UNKNOWN)?;
                key.parse::<bitcoin::bip32::Xpub>().map_err(|_| UNKNOWN)?;
                checks.push(("Key", key.to_owned(), self.key.as_str()));
                let path = j["origin_path"].as_str().unwrap_or("");
                let fp = j["origin_fingerprint"].as_str().unwrap_or("");
                let origin = format!("{fp}/{path}");
                if valid_origin(&origin) {
                    checks.push(("Origin", origin, self.origin.as_str()))
                } else if !self.origin.is_empty() {
                    return Err("Origin · Unavailable · Identity unchecked".into());
                }
            }
            Kind::Policy => {
                let j = r.json()?;
                let id = j["wallet_policy_id"]["hex"]
                    .as_str()
                    .filter(|s| hex(s, 32))
                    .ok_or(UNKNOWN)?;
                checks.push(("Policy", id.to_owned(), self.policy.as_str()))
            }
            Kind::Refugium => {
                let text = std::str::from_utf8(&r.output).map_err(|_| UNKNOWN)?;
                let id = text
                    .lines()
                    .find_map(|l| l.strip_prefix("set id: "))
                    .filter(|id| hex(id, 16))
                    .ok_or(UNKNOWN)?;
                checks.push(("Set", id.to_owned(), self.set.as_str()))
            }
            Kind::Transaction => {
                if r.output.is_empty() {
                    return Err(UNKNOWN.into());
                }
            }
            Kind::KeyWords | Kind::PolicyWords => {
                let j = r.json()?;
                if j["schema_version"] != "3"
                    || j["truncated"] == true
                    || j["wrong_words"].as_array().is_none_or(|a| {
                        a.iter()
                            .any(|v| v.as_array().is_none_or(|row| !row.is_empty()))
                    })
                {
                    return Err(UNKNOWN.into());
                }
            }
        }
        let mut result = vec!["Record · Readable".into()];
        if self.kind == Some(Kind::Transaction) {
            let count = r.json()?.as_u64().ok_or(UNKNOWN)?;
            result.push(format!("Offline transaction · {count} warnings · Inputs, signatures, network and payment unchecked. Transaction withheld."));
        }
        // BIP 380 writes a hardened step with h or '. Hex has no case.
        let spell = |label: &str, s: &str| match label {
            "Key" => s.to_owned(),
            _ => s.to_ascii_lowercase().replace('h', "'"),
        };
        let mut compared = false;
        let mut conflict = false;
        for (label, actual, expected) in checks {
            let status = if expected.is_empty() {
                "Unchecked"
            } else {
                compared = true;
                if spell(label, &actual) == spell(label, expected) {
                    "Matches"
                } else {
                    conflict = true;
                    "Differs"
                }
            };
            result.push(format!("{label} · {status}"));
            result.push(actual);
            if !expected.is_empty() {
                result.push(format!("Expected {label} · {expected}"))
            }
        }
        result.push(
            if conflict {
                "Identity · Differs"
            } else if !compared || self.kind == Some(Kind::Key) && self.key.is_empty() {
                "Readable · identity unconfirmed"
            } else {
                "Identity · Matches the compared fields only"
            }
            .into(),
        );
        let shown = r.remarks.iter().filter(|s| !s.is_empty());
        result.extend(shown.map(|s| s.to_string()));
        Ok(result)
    }
    fn finish(&mut self, v: Check<Vec<String>>) {
        match v {
            Ok(lines) => self.result = lines,
            Err(e) => self.run.error = Some(e),
        }
    }
    pub fn show(&mut self, ui: &mut Ui, p: &Programs, address: bool) -> bool {
        if self.closed {
            ui.label(WRONG_DESK);
            return false;
        }
        if self.run.reviewing() {
            if let Some(mut replies) = self.run.show(ui) {
                let r = replies.remove(0);
                self.finish(if address {
                    self.address.result(&r)
                } else {
                    self.verdict(&r)
                });
            }
            return false;
        }
        if !self.result.is_empty() {
            let marked = self.result.iter().any(|s| s == UNTIED || s == FAR);
            ui.heading(if marked || self.kind == Some(Kind::Transaction) {
                "Completed with warnings"
            } else {
                "Completed"
            });
            ui.label("Program status 0");
            for line in &self.result {
                ui.label(line);
            }
            if address && self.address.branch == Some(0) && ui.button("Try change").clicked() {
                self.result.clear();
                self.address.branch = Some(1);
                self.run.review(self.address.plan(p));
            }
            if ui.button("Edit").clicked() {
                self.result.clear()
            }
            return ui.button("Finish").clicked();
        }
        let mut stop = false;
        if address {
            stop = self.address.fields(ui);
            if !stop && ui.button("Compare address").clicked() {
                self.run.review(self.address.plan(p))
            }
        } else {
            for (k, label) in view::KINDS {
                if ui.selectable_label(self.kind == Some(k), label).clicked()
                    && self.kind != Some(k)
                {
                    *self = Self::default();
                    self.kind = Some(k)
                }
            }
            if let Some(kind) = self.kind {
                stop |= entry(ui, "Confirmed record", &mut self.record, true, kind);
                match kind {
                    Kind::Key => {
                        stop |= field(ui, "Expected key", &mut self.key, false);
                        ui.label("Origin format · fingerprint/path");
                        stop |= field(ui, "Expected origin", &mut self.origin, false);
                    }
                    Kind::Policy => {
                        stop |= field(ui, "Expected policy", &mut self.policy, false);
                    }
                    Kind::Refugium => {
                        network(ui, &mut self.address.network);
                        stop |= field(ui, "Expected set", &mut self.set, false);
                    }
                    _ => {
                        ui.label("Readability only. Identity remains unchecked.");
                    }
                }
                if !stop && ui.button("Compare records").clicked() {
                    let plan = self.identity(p);
                    if plan.as_ref().is_err_and(|e| e == WRONG_DESK) {
                        stop = true;
                    } else {
                        self.run.review(plan)
                    }
                }
            }
        }
        if stop {
            *self = Self::default();
            self.closed = true;
            ui.label(WRONG_DESK);
        } else {
            self.run.show(ui);
        }
        false
    }
}

pub(in crate::tasks) fn valid_origin(s: &str) -> bool {
    s.split_once('/').is_some_and(|(fp, path)| {
        hex(fp, 8)
            && !path.is_empty()
            && format!("m/{path}")
                .parse::<bitcoin::bip32::DerivationPath>()
                .is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    const MK: &str = include_str!("../../../tests/fixtures/tasks/mk.txt");
    const MD: &str = include_str!("../../../tests/fixtures/tasks/md.txt");
    const ADDR: &str = "tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl";
    fn programs() -> Programs {
        [
            (CliTab::Mk, "MK_BIN"),
            (CliTab::Md, "MD_BIN"),
            (CliTab::Mr, "MR_BIN"),
            (CliTab::Mnemonic, "MNEMONIC_BIN"),
            (CliTab::Mt, "MT_BIN"),
        ]
        .into_iter()
        .map(|(tool, key)| {
            (
                tool,
                crate::tasks::program::Program {
                    executable: Some(std::env::var_os(key).unwrap().into()),
                    ..Default::default()
                },
            )
        })
        .collect()
    }
    #[test]
    #[ignore = "requires the pinned public programs"]
    fn released_identity_and_origin_are_separate() {
        let p = programs();
        let mut c = Checks {
            kind: Some(Kind::Key),
            record: MK.into(),
            ..Default::default()
        };
        let plan = c.identity(&p).unwrap();
        assert!(plan.execute(&AtomicBool::new(true)).is_err());
        let r = plan.execute(&AtomicBool::new(false)).unwrap().remove(0);
        assert!(c
            .verdict(&r)
            .unwrap()
            .contains(&"Readable · identity unconfirmed".into()));
        c.key = r.json().unwrap()["xpub"].as_str().unwrap().to_owned();
        c.origin = "73c5da0a/84'/1'/1'".into();
        let v = c.verdict(&r).unwrap();
        assert!(v.contains(&"Key · Matches".into()) && v.contains(&"Identity · Differs".into()));
        c.origin = "73c5da0a/84'/1'/0'".into();
        assert!(c.verdict(&r).unwrap().contains(&"Origin · Matches".into()));
        for (kind, record) in [
            (Kind::Policy, MD),
            (
                Kind::Refugium,
                include_str!("../../../tests/fixtures/tasks/mr.txt"),
            ),
            (
                Kind::Transaction,
                include_str!("../../../tests/fixtures/tasks/mt.txt"),
            ),
            (
                Kind::KeyWords,
                include_str!("../../../tests/fixtures/tasks/solo.txt"),
            ),
            (
                Kind::KeyWords,
                include_str!("../../../tests/fixtures/tasks/stripes.txt"),
            ),
            (
                Kind::PolicyWords,
                include_str!("../../../tests/fixtures/tasks/policy-words.txt"),
            ),
        ] {
            let mut c = Checks {
                kind: Some(kind),
                record: record.into(),
                ..Default::default()
            };
            c.address.network = Some("signet");
            let r = c
                .identity(&p)
                .unwrap()
                .execute(&AtomicBool::new(false))
                .unwrap()
                .remove(0);
            assert!(c
                .verdict(&r)
                .unwrap_or_else(|e| panic!("{kind:?} {e}"))
                .contains(&"Readable · identity unconfirmed".into()))
        }
    }
    #[test]
    #[ignore = "requires the pinned public programs"]
    fn released_receive_then_change_never_reuses_a_result() {
        let p = programs();
        for (policy, keys) in [(MD, ""), ("", MK)] {
            let mut a = Address {
                policy: policy.into(),
                keys: keys.into(),
                expected: ADDR.into(),
                index: "0".into(),
                network: None,
                branch: Some(0),
            };
            assert!(a.plan(&p).is_err());
            a.network = Some("signet");
            let r = a
                .plan(&p)
                .unwrap()
                .execute(&AtomicBool::new(false))
                .unwrap()
                .remove(0);
            assert!(a.result(&r).unwrap().contains(&"Address · Matches".into()));
            a.branch = Some(1);
            assert!(a.result(&r).is_err());
            let r = a
                .plan(&p)
                .unwrap()
                .execute(&AtomicBool::new(false))
                .unwrap()
                .remove(0);
            let lines = a.result(&r).unwrap();
            assert!(lines.contains(&"Address differs. Check branch and index.".into()));
            assert!(lines.contains(&"tb1q9u62588spffmq4dzjxsr5l297znf3z6j5p2688".into()));
        }
    }
}
