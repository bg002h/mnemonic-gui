//! Seat and period evidence on the public desk.
use super::*;
pub(in crate::tasks) const DEADLINE: &str =
    "This period is over or ends soon. Do not receive here. Choose a later period.";
const ONLY: &str = "For comparison only. Do not receive here.";
const ANCESTRY: &str = "Parentage unchecked. A seat match alone cannot prove it.";
const HOT:&str="Has the hot device of this set, or anything synced with it, been lost, stolen or out of your control?";
const BIND: &str = "Give each seat once with its complete public key and independent seat check.";
const PAST: &str = "Earlier periods are outside this range.";
const KITS: &str = "Did every holder confirm that their kit has the first card given here?";
const NO_KITS: &str =
    "Do not receive here until every kit has this card. Otherwise an heir may never find the money.";
pub(super) const ONE_CARD: &str =
    "This preview covers the first card only. Review each other card of the set with that card first.";
pub(super) const SKIPPED: &str = "Receive checks for open slots, the heir’s search range and updated kits are skipped. This comparison is not for receiving.";
#[derive(Default)]
pub(super) struct Evidence {
    keys: String,
    checks: String,
    set_id: String,
    digest: String,
    first: String,
    last: String,
    discover: Option<bool>,
    pub(super) spend: Option<bool>,
    pub(super) hot: Option<bool>,
    pub(super) kits: Option<bool>,
    change: Option<bool>,
    period: String,
    index: String,
    pub(super) reference: String,
    pub(super) role: Option<&'static str>,
    pub(super) deadline: bool,
    pub(super) offered: bool,
}
fn digits(s: &str, len: usize) -> Check<String> {
    let value: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if !crate::secrets::is_hex_of(&value, &[len]) {
        return Err(BIND.into());
    }
    Ok(value.to_ascii_lowercase())
}
fn seat(line: &str) -> Check<(u32, &str)> {
    let (s, value) = line.trim().split_once('=').ok_or(BIND)?;
    Ok((
        unsigned(s.trim_end().strip_prefix('@').ok_or(BIND)?)?,
        value.trim(),
    ))
}
impl Evidence {
    pub(super) fn purpose_only(spend: Option<bool>) -> Self {
        Self {
            spend,
            ..Default::default()
        }
    }
    fn bind(&self, call: &mut Call, set: &Set) -> Check<()> {
        let wanted = set.first_seats()?;
        let own = set.cards[0].set_id().to_hex();
        for (flag, text) in [("--keys", &self.keys), ("--seat-check", &self.checks)] {
            let mut seen = BTreeSet::new();
            for line in text.lines() {
                // The kit prints `--seat-check SET_ID:@0=sc:…`. Take that spelling too.
                let mut line = line.trim();
                let mut id = String::new();
                if flag == "--seat-check" {
                    line = line.strip_prefix(flag).unwrap_or(line).trim();
                    if let Some((prefix, rest)) =
                        line.split_once(':').filter(|(_, rest)| rest.contains('='))
                    {
                        let prefix = digits(prefix, 16).or_else(|_| digits(prefix, 8))?;
                        if !own.starts_with(&prefix) {
                            return Err("Set ID differs. Check the original card.".into());
                        }
                        id = format!("{prefix}:");
                        line = rest;
                    }
                }
                let (i, value) = seat(line)?;
                if !wanted.contains(&i) || !seen.insert(i) {
                    return Err(BIND.into());
                }
                let normalized = if flag == "--keys" {
                    card_parts(value, "mk1").map_err(|_| BIND)?.join(" ")
                } else {
                    let (kind, check) = value.split_once(':').ok_or(BIND)?;
                    if !kind.eq_ignore_ascii_case("sc") {
                        return Err(BIND.into());
                    }
                    format!("sc:{}", digits(check, 32)?)
                };
                call.args
                    .extend([flag.into(), format!("{id}@{i}={normalized}")]);
            }
            if seen != wanted {
                return Err(BIND.into());
            }
        }
        Ok(())
    }
    fn range(&self) -> Check<(u32, u32)> {
        let (a, b) = (unsigned(&self.first)?, unsigned(&self.last)?);
        if a > b {
            return Err("Check first and last period.".into());
        }
        Ok((a, b))
    }
}
impl Papers {
    pub(super) fn member_plan(&self, id: &str, p: &Programs) -> Check<(&'static str, Vec<Call>)> {
        let set = self.set()?;
        let e = &self.evidence;
        let bound = |verb, alone: bool| -> Check<Call> {
            let mut c = if alone {
                self.first_call(p, verb)?
            } else {
                self.card_call(p, verb)?
            };
            e.bind(&mut c, &set)?;
            Ok(c)
        };
        match id {
            "issue/4" => {
                let mut c = bound("verify", false)?;
                for (k, v) in [("--set-id", &e.set_id), ("--digest", &e.digest)] {
                    let value = digits(v, 16).map_err(|_| {
                        "Enter the set ID and card digest from independent records."
                    })?;
                    c.args.extend([k.into(), value]);
                }
                Ok(("seat check", vec![c]))
            }
            "inherit/4" => {
                // The keys are those of the first card, and `mr` takes one key per seat.
                let mut c = bound("export", true)?;
                let (a, b) = e.range()?;
                c.args.extend(["--epochs".into(), format!("{a}..{b}")]);
                if !e.discover.ok_or("Choose child discovery.")? {
                    c.args.push("--no-child-discovery".into())
                }
                Ok(("export preview", vec![c]))
            }
            "inherit/3" => {
                let spend = e.spend.ok_or("Choose the purpose first.")?;
                let hot = e.hot.ok_or(HOT)?;
                let change = e.change.ok_or("Choose a branch.")?;
                let addr = e
                    .reference
                    .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
                    .map_err(|_| "Check the independent address.")?;
                let net = self
                    .net
                    .ok_or(CHAIN)?
                    .parse::<mr_codec::Network>()
                    .map_err(|_| CHAIN)?;
                addr.require_network(net.to_bitcoin())
                    .map_err(|_| "Check the address network.")?;
                // An addendum or a successor: `mr` asks for its digest before it
                // gives an address to receive on.
                let later = set.cards[0].header.link.is_some();
                let digest = set.cards[0].digest().to_hex();
                if later && !spend && !e.kits.ok_or(KITS)? {
                    return Err(NO_KITS.into());
                }
                let mut member = bound("member", false)?;
                // `mr address` gives none for a retired card with its successor
                // beside it. Old money is there, so compare on the card itself.
                let mut address = bound("address", spend)?;
                if later && !spend {
                    address
                        .args
                        .extend(["--kits-updated".into(), digest.clone()]);
                    member.args.extend(["--kits-updated".into(), digest]);
                }
                for c in [&mut member, &mut address] {
                    self.observe(c)?;
                    for (flag, value) in [
                        ("--epoch", &e.period),
                        ("--shape", &self.shape),
                        ("--slot", &self.slot),
                    ] {
                        c.args.extend([flag.into(), unsigned(value)?.to_string()]);
                    }
                    if hot {
                        c.args.push("--compromised".into())
                    }
                }
                address
                    .args
                    .extend(["--index".into(), unsigned(&e.index)?.to_string()]);
                if change {
                    address.args.push("--change".into())
                }
                if spend {
                    member
                        .args
                        .extend(["--for-spend".into(), "--open-slot".into()]);
                    if later {
                        // mr address requires an affirmative kit declaration even
                        // for comparison. Use the spend-only member's public pair.
                        return Ok(("member comparison", vec![member]));
                    }
                    address
                        .args
                        .extend(["--open-slot".into(), "--beyond-horizon".into()]);
                    if e.deadline {
                        address.args.push("--accept-deadline".into());
                    }
                }
                Ok(("member comparison", vec![member, address]))
            }
            _ => Err(UNKNOWN.into()),
        }
    }
    pub(super) fn comparison_scope(&self) -> Check<String> {
        let e = &self.evidence;
        let branch = if e.change.ok_or(UNKNOWN)? {
            "change"
        } else {
            "receive"
        };
        Ok(format!("Compare from the spend-only member · Period {} · Shape {} · Slot {} · {branch} branch · Index {}",unsigned(&e.period)?,unsigned(&self.shape)?,unsigned(&self.slot)?,unsigned(&e.index)?))
    }

    fn comparison_address(&self, reply: &Reply) -> Check<String> {
        let e = &self.evidence;
        if e.spend != Some(true) || self.set()?.cards[0].header.link.is_none() {
            return Err(UNKNOWN.into());
        }
        let json = reply.json()?;
        let pair = json.as_array().filter(|a| a.len() == 2).ok_or(UNKNOWN)?;
        // Do not infer the branch from array order.
        let mut selected = None;
        for change in [false, true] {
            let item = pair
                .iter()
                .find(|v| v["internal"] == change && v["active"] == false)
                .ok_or(UNKNOWN)?;
            let desc = item["desc"].as_str().ok_or(UNKNOWN)?;
            if change == e.change.ok_or(UNKNOWN)? {
                selected = Some(desc);
            }
        }
        let i = u64::from(unsigned(&e.index)?);
        let network = self.net.ok_or(CHAIN)?.parse().map_err(|_| CHAIN)?;
        mr_codec::export::addresses(selected.ok_or(UNKNOWN)?, [i, i], network)
            .map_err(|_| UNKNOWN)?
            .pop()
            .ok_or_else(|| UNKNOWN.into())
    }

    pub(super) fn member_result(&self, id: &str, replies: &[Reply]) -> Check<Vec<String>> {
        let e = &self.evidence;
        let text =
            std::str::from_utf8(&replies.last().ok_or(UNKNOWN)?.output).map_err(|_| UNKNOWN)?;
        let mut lines = vec![];
        match id {
            "issue/4" => {
                for required in ["set id: matches", "card digest: matches"] {
                    if !text.lines().any(|l| l == required) {
                        return Err(UNKNOWN.into());
                    }
                }
                // With more cards the line goes on with what was not compared.
                let passed = text
                    .lines()
                    .find(|l| *l == "verify: passed" || l.starts_with("verify: passed, but "))
                    .ok_or(UNKNOWN)?;
                if passed != "verify: passed" {
                    lines.push(passed.into());
                }
                lines.extend(
                    text.lines()
                        .filter(|l| {
                            l.starts_with("seat @")
                                || l.starts_with("card ")
                                || l.starts_with("set id:")
                                || l.starts_with("card digest:")
                                || l.starts_with("this set may have addenda:")
                                || l.starts_with("warning:")
                                || l.starts_with("the key plates name this wallet:")
                        })
                        .map(String::from),
                );
                lines.push("Membership checked against the supplied public bindings.".into());
            }
            "inherit/4" => {
                let (a, b) = e.range()?;
                let ranged = format!("epochs {a} … {b} (--epochs)");
                let one = "epochs 0 … 0 (this card has no epoch axis)";
                let single = (a, b) == (0, 0) && text.lines().any(|s| s.starts_with(one));
                if !single && !text.lines().any(|s| s.starts_with(&ranged)) {
                    return Err(UNKNOWN.into());
                }
                if self.cards.lines().count() > 1 {
                    lines.push(ONE_CARD.into())
                }
                lines.push("Watch-only heir file preview. No file written. No scan performed. It cannot sign.".into());
                if a > 0 {
                    lines.push(PAST.into())
                }
                lines.push(if single {
                    "This card has one period only.".into()
                } else {
                    format!("Periods after {b} are outside this range.")
                });
                lines.push(
                    if e.discover == Some(true) {
                        "Discovery requested. Public keys alone cannot discover seed children."
                    } else {
                        "Child discovery excluded. Missing children remain unchecked."
                    }
                    .into(),
                );
                lines.extend(
                    text.lines()
                        .filter(|l| {
                            [
                                "epochs ",
                                "network: ",
                                "card ",
                                "bound: ",
                                "seatings: ",
                                "skipped: ",
                                "warning: ",
                                "if a scan below finds nothing",
                            ]
                            .iter()
                            .any(|s| l.starts_with(s))
                        })
                        .map(String::from),
                );
            }
            "inherit/3" => {
                let (member, actual) = if let [reply] = replies {
                    (self.comparison_scope()?, self.comparison_address(reply)?)
                } else {
                    if replies.len() != 2 || replies[0].output.is_empty() {
                        return Err(UNKNOWN.into());
                    }
                    let prefix = format!(
                        "member ({}, {}):",
                        unsigned(&e.period)?,
                        unsigned(&self.slot)?
                    );
                    let member = text
                        .lines()
                        .find(|l| l.starts_with(&prefix))
                        .ok_or(UNKNOWN)?;
                    let branch = if e.change == Some(true) {
                        "change"
                    } else {
                        "receive"
                    };
                    let label = format!(
                        "address ({branch}, index {}, shape {} ",
                        unsigned(&e.index)?,
                        unsigned(&self.shape)?
                    );
                    let actual = text
                        .lines()
                        .find(|l| l.starts_with(&label))
                        .and_then(|l| l.rsplit_once(": "))
                        .ok_or(UNKNOWN)?
                        .1;
                    (member.to_owned(), actual.to_owned())
                };
                let parsed = actual
                    .parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
                    .map_err(|_| UNKNOWN)?;
                if e.spend == Some(true) {
                    lines.push(ONLY.into());
                    lines.push(SKIPPED.into())
                }
                if e.deadline {
                    lines.push("Exception used · --accept-deadline".into())
                }
                lines.push(member);
                lines.push(format!(
                    "{} · Height {} · Median time {}",
                    self.net.ok_or(CHAIN)?,
                    self.height,
                    date(unsigned(&self.time)?)
                ));
                lines.extend(
                    text.lines()
                        .filter(|s| {
                            s.starts_with("deadline:")
                                || s.starts_with("minimum sensible deposit")
                                || s.starts_with("set id:")
                                || s.starts_with("card digest:")
                        })
                        .map(String::from),
                );
                lines.push(format!("Independent address · {}", e.reference));
                lines.push(format!("Calculated address · {actual}"));
                if e.reference.parse().ok().as_ref() == Some(&parsed) {
                    lines.push(
                        "Address matches this period, branch and index. Check it on the signer."
                            .into(),
                    )
                } else {
                    lines.push("Address differs. Stop before using it.".into())
                }
            }
            _ => return Err(UNKNOWN.into()),
        }
        lines.push(ANCESTRY.into());
        if let Some(role) = e.role {
            lines.push(format!("Role · {role} · Declared, not verified."))
        }
        if self.tip_exception {
            lines.push("Exception used · --accept-tip".into())
        }
        for line in replies.iter().flat_map(|r| &r.warnings) {
            if !lines.contains(line) {
                lines.push(line.clone());
            }
        }
        for message in replies.iter().flat_map(|r| &r.remarks) {
            let receive = *message == FIRST_DEPOSIT && e.spend == Some(true);
            if !receive
                && !message.is_empty()
                && *message != TIP
                && !lines.iter().any(|s| s == message)
            {
                lines.push(message.to_string())
            }
        }
        if replies.iter().any(|r| r.warning) {
            lines.push("Program warnings · Check kit completeness and deadlines. No spending authority established.".into())
        }
        Ok(lines)
    }

    pub(super) fn evidence_fields(&mut self, ui: &mut Ui, id: &str) -> &'static str {
        if id == "inherit/3" {
            self.observation(ui)
        }
        let e = &mut self.evidence;
        ui.label("Role");
        for role in ["Owner", "Heir", "Co-signer"] {
            ui.selectable_value(&mut e.role, Some(role), role);
        }
        ui.label("One complete public key per seat, such as @0=mk1… . Use the independent @0=sc:… readings in the same kit.");
        self.closed |= field(ui, "Keys", &mut e.keys, true);
        self.closed |= field(ui, "Seat checks", &mut e.checks, true);
        ui.label(ANCESTRY);
        match id {
            "issue/4" => {
                self.closed |= field(ui, "Set ID", &mut e.set_id, false);
                self.closed |= field(ui, "Card digest", &mut e.digest, false);
                "Check seats"
            }
            "inherit/4" => {
                ui.label("Watch-only preview. No file written. No signing or scanning.");
                self.closed |= field(ui, "First period", &mut e.first, false);
                self.closed |= field(ui, "Last period", &mut e.last, false);
                if unsigned(&e.first).is_ok_and(|a| a > 0) {
                    ui.label(PAST);
                }
                ui.selectable_value(&mut e.discover, Some(false), "No child discovery");
                ui.selectable_value(&mut e.discover, Some(true), "Request child discovery");
                ui.label("Child accounts need separate evidence. Public keys cannot derive seed children.");
                "Review heir export"
            }
            _ => {
                self.closed |= field(ui, "Shape", &mut self.shape, false);
                self.closed |= field(ui, "Slot", &mut self.slot, false);
                self.closed |= field(ui, "Period", &mut e.period, false);
                self.closed |= field(ui, "Index", &mut e.index, false);
                ui.selectable_value(&mut e.change, Some(false), "Receive branch");
                ui.selectable_value(&mut e.change, Some(true), "Change branch");
                self.closed |= field(ui, "Reference address", &mut e.reference, false);
                ui.label(HOT);
                ui.selectable_value(&mut e.hot, Some(false), "No");
                ui.selectable_value(&mut e.hot, Some(true), "Yes or not sure");
                if e.spend == Some(false) {
                    ui.label(KITS);
                    ui.selectable_value(&mut e.kits, Some(true), "Every kit has it");
                    ui.selectable_value(&mut e.kits, Some(false), "Not every kit, or not sure");
                }
                "Compare member and address"
            }
        }
    }
    pub(super) fn purpose(&mut self, ui: &mut Ui) -> bool {
        ui.label("Do you want to receive money here, or find money that is already here?");
        let e = &mut self.evidence;
        if ui
            .selectable_value(&mut e.spend, Some(false), "Receive money")
            .changed()
            | ui.selectable_value(&mut e.spend, Some(true), "Find money already here")
                .changed()
        {
            e.deadline = false;
            e.offered = false;
            e.hot = None;
            e.kits = None;
            self.run.error = None;
        }
        if e.spend == Some(true) {
            ui.label(ONLY);
        }
        e.spend.is_some()
    }
    pub(super) fn deadline_sheet(&mut self, ui: &mut Ui, p: &Programs) {
        let e = &self.evidence;
        ui.label("--accept-deadline changes this check");
        ui.label(format!(
            "Period {} · Slot {} · Height {} · Median time {}",
            e.period, self.slot, self.height, self.time
        ));
        ui.label(TIME_CHANGE);
        ui.label("Accept a deadline already past or closer than --min-lead");
        ui.label(ONLY);
        if ui.button("Apply --accept-deadline once").clicked() {
            self.evidence.deadline = true;
            self.evidence.offered = false;
            self.run.review(self.plan("inherit/3", p));
            if !self.run.reviewing() {
                self.evidence.deadline = false;
            }
        }
        if ui.button("Go back").clicked() {
            self.evidence.offered = false;
            self.run.error = None;
        }
    }
}

#[cfg(test)]
mod member_tests {
    use super::super::tests::{both, page, run};
    use super::*;
    const ADDRESS: &str = "tb1qceanvmqqwpdc8djdx7wp48qyteswdc42nydhmnqc4mcpy223a5xq8xcltq";
    fn kit() -> Papers {
        let mut a = page();
        a.complete = true;
        a.evidence = Evidence {
            keys: include_str!("../../../tests/fixtures/tasks/seats.txt").into(),
            checks: include_str!("../../../tests/fixtures/tasks/checks.txt").into(),
            set_id: "B06B19BAA520B11E".into(),
            digest: "DC724F72E062929B".into(),
            first: "1".into(),
            last: "2".into(),
            discover: Some(false),
            period: "0".into(),
            index: "7".into(),
            reference: ADDRESS.to_uppercase(),
            change: Some(false),
            spend: Some(false),
            ..Default::default()
        };
        a
    }
    #[test]
    #[ignore = "requires released MR_BIN"]
    fn public_membership_and_scope() {
        let mut a = kit();
        assert!(run(&mut a, "issue/4")
            .unwrap()
            .iter()
            .any(|s| s == ANCESTRY));
        let scope = run(&mut a, "inherit/4").unwrap();
        assert!(
            scope.iter().any(|s| s == PAST) && scope.iter().all(|s| !s.contains("bitcoin-cli"))
        );
        a.evidence.checks.clear();
        assert_eq!(run(&mut a, "issue/4").unwrap_err(), BIND);
        a = kit();
        assert_eq!(run(&mut a, "inherit/3").unwrap_err(), HOT);
        a.evidence.hot = Some(true);
        assert!(run(&mut a, "inherit/3").is_err());
        a.evidence.hot = Some(false);
        let result = run(&mut a, "inherit/3").unwrap();
        assert!(result.iter().any(|l| l.starts_with("Address matches")));
        a.evidence.change = Some(true);
        assert!(run(&mut a, "inherit/3")
            .unwrap()
            .iter()
            .any(|l| l.starts_with("Address differs.")));
        a.evidence.change = Some(false);
        a.height = "1260100".into();
        a.time = "2350000000".into();
        assert_eq!(run(&mut a, "inherit/3").unwrap_err(), DEADLINE);
        a.evidence.spend = Some(true);
        assert_eq!(run(&mut a, "inherit/3").unwrap_err(), DEADLINE);
        a.evidence.deadline = true;
        let past = run(&mut a, "inherit/3").unwrap();
        assert!(
            past.iter().any(|l| l == ONLY) && past.iter().any(|l| l.contains("--accept-deadline"))
        );
    }

    #[test]
    #[ignore = "requires released MR_BIN"]
    fn paper_review_all_items_reported() {
        let mut a = kit();
        a.mode = Some("loss");
        a.items = (0..2).map(|_| both(Holding::Missing)).collect();
        let result = run(&mut a, "inherit/1").unwrap();
        assert!(a.emergency && result[0].starts_with("EMERGENCY."));
        a.items = (0..2).map(|_| both(Holding::Destroyed)).collect();
        let result = run(&mut a, "inherit/1").unwrap();
        assert!(!a.emergency && !result.iter().any(|s| s.contains("spends as before")));
    }

    #[test]
    #[ignore = "requires released MR_BIN"]
    fn paper_review_display_spellings() {
        let mut a = kit();
        a.cards = a.cards.to_ascii_uppercase();
        a.cards.insert(12, ' ');
        a.evidence.keys = a
            .evidence
            .keys
            .to_ascii_uppercase()
            .replace("MK1P", "MK1P-");
        a.evidence.checks = a.evidence.checks.to_ascii_uppercase().replace('-', " ");
        a.evidence.set_id.insert(8, '-');
        a.evidence.digest.insert(4, ' ');
        assert!(run(&mut a, "issue/4")
            .unwrap()
            .iter()
            .any(|s| s == "card digest: matches"));
        a.evidence.checks = a.evidence.checks.replace("0033", "0011");
        assert!(run(&mut a, "issue/4")
            .unwrap_err()
            .contains("Seat check differs"));
    }

    #[test]
    #[ignore = "requires released MR_BIN"]
    fn paper_review_member_advice() {
        let mut a = kit();
        a.evidence.hot = Some(false);
        let lines = run(&mut a, "inherit/3").unwrap();
        assert!(lines.iter().any(|s| s.contains("Coldcard")));
        assert!(lines.iter().any(|s| s.contains("key @0 alone spends now")));
        a.evidence.hot = Some(true);
        assert!(run(&mut a, "inherit/3")
            .unwrap_err()
            .contains("compromised"));
    }
}
