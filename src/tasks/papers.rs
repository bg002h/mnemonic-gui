//! Public kit records. No seed, clock, node or filesystem discovery.
use super::{
    public::*,
    reading::{checks::field, public_part, WRONG_DESK},
    CliTab,
};
use egui::Ui;
use std::collections::BTreeSet;
mod member;
pub(super) use member::DEADLINE;
use mr_codec::{card::Card, chain::Chain};
const CHAIN: &str = "A later card may be missing. Resolve the chain first.";
const STALE_TIP: &str = "These observations may be stale. Get new figures.";
pub(super) const TIP: &str = "The height and median time disagree. Check both observations.";
const LOSS: &str = "Move nothing yet. Read the result first.";
const HOT_DEVICE: &str = "Hot device, its own seed plate, or anything synced with it";
const OTHER_ITEMS: &str = "This page asks about seed plates, signers and the hot device only. It does not assess a lost or stolen root plate. Every seed made from that root is then at risk.";
const TIME_CHANGE: &str =
    "This changes which period or slot you rely on. Review the old and new bounds.";

// Procedure pages use the bare type name and item names like ms1@0.
// Leave longer alphanumeric tokens intact for the private-record check.
pub(super) fn private_output(text: &str) -> bool {
    let mut screened = String::with_capacity(text.len());
    for token in text.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
        if token.trim_end_matches(|c: char| !c.is_ascii_alphanumeric()) == "ms1" {
            screened.push(' ')
        } else {
            screened.push_str(token)
        }
    }
    crate::secrets::text_holds_private_key(&screened) || crate::secrets::task_private_words(text)
}
fn unsigned(s: &str) -> Check<u32> {
    if !s.is_empty() && s.bytes().all(|x| x.is_ascii_digit()) {
        if let Ok(n) = s.parse() {
            return Ok(n);
        }
    }
    Err("Enter a whole number in each required field.".into())
}
// UTC calendar days since the Unix epoch. No substitution of the computer's clock.
fn date(seconds: u32) -> String {
    let mut d = seconds / 86400;
    for year in 1970..=2106 {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        for (m, n) in [
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ]
        .into_iter()
        .enumerate()
        {
            if d < n {
                return format!("{year}-{:02}-{:02} UTC", m + 1, d + 1);
            }
            d -= n;
        }
    }
    unreachable!()
}
// Use the same display spelling at the codec boundary and in the reviewed call.
fn card_parts(text: &str, prefix: &str) -> Check<Vec<String>> {
    let parts = super::reading::checks::parts(text);
    if parts.is_empty()
        || !parts
            .iter()
            .all(|v| v.starts_with(prefix) && public_part(v))
    {
        return Err(CHAIN.into());
    }
    Ok(parts)
}
struct Set {
    cards: Vec<Card>,
    chain: Chain,
}
impl Set {
    fn read(net: &str, text: &str) -> Check<Self> {
        let network = net.parse().map_err(|_| CHAIN)?;
        let mut cards = vec![];
        for line in text.lines() {
            let parts = card_parts(line, "mr1")?;
            if cards.len() >= 32 {
                return Err(CHAIN.into());
            }
            cards.push(mr_codec::chunked::decode_strings(&parts, network).map_err(|_| CHAIN)?);
        }
        if cards.is_empty() {
            return Err(CHAIN.into());
        }
        let chain = Chain::read(&cards).map_err(|_| CHAIN)?;
        if chain.live_bases().len() != 1
            || !chain.warnings().is_empty()
            || (0..cards.len()).any(|i| {
                chain.dup_of(i).is_some()
                    || cards[i].header.link.is_some() && chain.link_of(i).is_none()
            })
        {
            return Err(CHAIN.into());
        }
        Ok(Self { cards, chain })
    }
    fn summary(&self) -> Vec<String> {
        let mut lines = vec![
            "Before and after · Links on the cards determine the order. No file dates used.".into(),
        ];
        for (i, c) in self.cards.iter().enumerate() {
            let state = if self.chain.is_retired(i) {
                "Retired card · Check which seats carry over"
            } else {
                "Surviving seats on this card"
            };
            lines.push(format!(
                "Card {} · {state} · {}",
                i + 1,
                c.set_id().to_hex()
            ));
            if let Some(report) = mr_codec::chain::report(&self.cards, i) {
                lines.extend(report.lines);
            }
            for (seat, path) in c.card_seats().paths.iter().enumerate() {
                let steps: String = path
                    .components
                    .iter()
                    .map(|s| format!("/{}{}", s.value, if s.hardened { "'" } else { "" }))
                    .collect();
                lines.push(format!("@{seat} · m{steps}"))
            }
        }
        for (a, b) in self.chain.links() {
            lines.push(format!("Card {} links to card {}", a + 1, b + 1))
        }
        lines
    }
    /// The live card that names every seat of the live set: the latest addendum,
    /// or the base when there is none. `mr` takes items by this card's seats.
    fn newest(&self) -> Check<usize> {
        (0..self.cards.len())
            .filter(|&i| !self.chain.is_retired(i))
            .find(|&i| self.cards[i].seat_letters.len() == usize::from(self.chain.next_seat()))
            .ok_or_else(|| CHAIN.into())
    }
    /// The hot seat of the live set. `mr` takes its losses as `hot` only.
    fn hot(&self) -> Option<usize> {
        (0..self.cards.len())
            .filter(|&i| !self.chain.is_retired(i))
            .find_map(|i| mr_codec::chain::hot_seat(&self.cards[i]))
            .map(usize::from)
    }
    /// The seats that the shapes of the first card use.
    fn first_seats(&self) -> Check<BTreeSet<u32>> {
        let mut seats = BTreeSet::new();
        for k in 0..=self.cards[0].header.more_shapes.len() {
            let shape = self.cards[0].shape(k).map_err(|_| CHAIN)?;
            seats.extend(shape.seats().into_iter().map(u32::from));
        }
        Ok(seats)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holding {
    Destroyed,
    Missing,
    Held,
    Elsewhere,
    Never,
}
/// Both things that can spend for one seat. Each needs its own answer.
/// The hot seat has one answer, kept in `signer`.
#[derive(Default)]
struct Item {
    plate: Option<Holding>,
    signer: Option<Holding>,
}
#[derive(Default)]
pub(super) struct Papers {
    pub run: Run,
    evidence: member::Evidence,
    net: Option<&'static str>,
    cards: String,
    complete: bool,
    mode: Option<&'static str>,
    scheme: Option<&'static str>,
    policy: String,
    height: String,
    time: String,
    fresh: Option<bool>,
    shape: String,
    slot: String,
    lead: String,
    items: Vec<Item>,
    none_grown: bool,
    result: Vec<String>,
    emergency: bool,
    closed: bool,
    tip_exception: bool,
    tip_offered: bool,
}
impl Papers {
    fn set(&self) -> Check<Set> {
        if !self.complete {
            return Err(CHAIN.into());
        }
        Set::read(self.net.ok_or("Choose a network.")?, &self.cards)
    }
    fn base(&self, p: &Programs, verb: &'static str) -> Check<Call> {
        Call::new(
            p,
            CliTab::Mr,
            verb,
            &["--network", self.net.ok_or("Choose a network.")?],
        )
    }
    fn card_call(&self, p: &Programs, verb: &'static str) -> Check<Call> {
        let mut call = self.base(p, verb)?;
        let mut rows = self.cards.lines();
        call.args
            .extend(card_parts(rows.next().ok_or(CHAIN)?, "mr1")?);
        for row in rows {
            call.args
                .extend(["--card".into(), card_parts(row, "mr1")?.join(" ")]);
        }
        Ok(call)
    }
    fn first_call(&self, p: &Programs, verb: &'static str) -> Check<Call> {
        let mut call = self.base(p, verb)?;
        call.args
            .extend(card_parts(self.cards.lines().next().ok_or(CHAIN)?, "mr1")?);
        Ok(call)
    }
    fn observe(&self, c: &mut Call) -> Check<()> {
        if self.fresh != Some(true) {
            return Err(STALE_TIP.into());
        }
        c.args.extend([
            "--height".into(),
            unsigned(&self.height)?.to_string(),
            "--time".into(),
            unsigned(&self.time)?.to_string(),
        ]);
        if self.tip_exception {
            c.args.push("--accept-tip".into())
        }
        Ok(())
    }
    fn loss(&self, p: &Programs, set: &Set) -> Check<Call> {
        // Name the seats on the live card that has them all, whatever the order given.
        let first = set.newest()?;
        if self.items.len() != usize::from(set.chain.next_seat()) {
            return Err("Answer for every item.".into());
        }
        let mut c = self.base(p, "lost-or-stolen")?;
        c.args.extend(card_parts(
            self.cards.lines().nth(first).ok_or(CHAIN)?,
            "mr1",
        )?);
        let mut held = vec![];
        let mut destroyed = vec![];
        let mut missing = false;
        let hot = set.hot();
        for (i, item) in self.items.iter().enumerate() {
            if hot == Some(i) {
                match item.signer.ok_or("Answer for every item.")? {
                    Holding::Missing => {
                        missing = true;
                        c.args.push("hot".into())
                    }
                    Holding::Destroyed | Holding::Never => destroyed.push("hot".into()),
                    Holding::Held => held.push(format!("@{i}")),
                    Holding::Elsewhere => (),
                }
                continue;
            }
            let plate = item.plate.ok_or("Answer for every item.")?;
            let signer = item.signer.ok_or("Answer for every item.")?;
            // The seed is gone when no plate and no signer of it is left.
            let gone = [plate, signer]
                .iter()
                .all(|s| matches!(s, Holding::Destroyed | Holding::Never));
            for (kind, state) in [("ms1", plate), ("signer", signer)] {
                let name = format!("{kind}@{i}");
                match state {
                    Holding::Missing => {
                        missing = true;
                        c.args.push(name)
                    }
                    Holding::Destroyed => destroyed.push(name),
                    Holding::Never if gone => destroyed.push(name),
                    _ => (),
                }
            }
            if plate == Holding::Held || signer == Holding::Held {
                held.push(format!("@{i}"))
            }
        }
        if !missing && destroyed.is_empty() {
            return Err("No item reported missing or destroyed.".into());
        }
        for (i, r) in self.cards.lines().enumerate() {
            if i != first {
                c.args
                    .extend(["--card".into(), card_parts(r, "mr1")?.join(" ")]);
            }
        }
        for d in destroyed {
            c.args.extend(["--destroyed".into(), d]);
        }
        c.args.extend([
            "--held".into(),
            if held.is_empty() {
                "none".into()
            } else {
                held.join(",")
            },
        ]);
        if self.none_grown {
            c.args.extend(["--grown".into(), "none".into()]);
        }
        self.observe(&mut c)?;
        Ok(c)
    }
    fn plan(&self, id: &str, p: &Programs) -> Check<Plan> {
        let (operation, calls) = match id {
            "inherit/1" if self.mode != Some("loss") => {
                let mut c = self.base(p, "procedure")?;
                c.args
                    .push(self.mode.ok_or("Choose a role or a loss.")?.into());
                ("instructions", vec![c])
            }
            "inherit/1" => ("assessment", vec![self.loss(p, &self.set()?)?]),
            "inherit/2" => {
                self.set()?;
                let mut c = self.card_call(p, "current")?;
                self.observe(&mut c)?;
                if self.lead.is_empty()
                    || !self
                        .lead
                        .bytes()
                        .all(|b| b.is_ascii_digit() || b"ywdh".contains(&b))
                {
                    return Err("Check Lead. Use a duration such as 60d.".into());
                }
                c.args.extend([
                    "--shape".into(),
                    unsigned(&self.shape)?.to_string(),
                    "--slot".into(),
                    unsigned(&self.slot)?.to_string(),
                    "--lead".into(),
                    self.lead.clone(),
                ]);
                ("period check", vec![c])
            }
            "issue/1" => {
                let mut c = self.base(p, "units")?;
                let mut calls = vec![];
                match self.mode {
                    Some("new") => c.args.extend([
                        "--scheme".into(),
                        self.scheme.ok_or("Choose a scheme.")?.into(),
                    ]),
                    Some("extend") => {
                        c.args.extend(
                            card_parts(&self.policy, "md1")
                                .map_err(|_| "An existing policy needs its complete card.")?,
                        );
                    }
                    Some("existing") => {
                        self.set()?;
                        calls.push(self.card_call(p, "decode")?);
                        // `mr units` reads one card.
                        c = self.first_call(p, "units")?;
                        c.args
                            .extend(["--shape".into(), unsigned(&self.shape)?.to_string()]);
                    }
                    _ => return Err("Choose a starting point.".into()),
                }
                calls.push(c);
                ("unit list", calls)
            }
            "issue/2" => {
                self.set()?;
                ("chain review", vec![self.card_call(p, "decode")?])
            }
            _ => self.member_plan(id, p)?,
        };
        let mut details = vec!["Public records only · No wallet changes".into()];
        if id == "inherit/3" {
            details.push(format!("Independent address · {}", self.evidence.reference));
            if self.evidence.spend == Some(true) {
                details.push("For comparison only. Do not receive here.".into());
                details.push(member::SKIPPED.into());
                if calls.len() == 1 {
                    details.push(self.comparison_scope()?);
                }
            }
            if self.evidence.deadline {
                details.push("Exception used · --accept-deadline".into())
            }
        }
        if id == "inherit/4" {
            details.push("Watch-only heir file preview. No scan. No file written. Signing and missing children excluded.".into());
            if self.cards.lines().count() > 1 {
                details.push(member::ONE_CARD.into())
            }
        }
        if let Some(role) = self.evidence.role {
            details.push(format!("Role · {role}"))
        }
        for c in &calls {
            details.push(format!("{} · {}", c.verb, c.args.join(" ")))
        }
        if self.fresh == Some(true) {
            details.push(format!(
                "Median time · {} · You reported reading this within the last day.",
                date(unsigned(&self.time)?)
            ))
        }
        if self.tip_exception {
            details.push("Exception used · --accept-tip".into())
        }
        Ok(Plan {
            operation,
            calls,
            details,
        })
    }

    fn summarize(&mut self, id: &str, replies: &[Reply]) -> Check<Vec<String>> {
        if matches!(id, "inherit/3" | "inherit/4" | "issue/4") {
            return self.member_result(id, replies);
        }
        let mut result = vec![];
        for r in replies {
            let text = std::str::from_utf8(&r.output).map_err(|_| UNKNOWN)?;
            if text.trim().is_empty() || private_output(text) {
                return Err(UNKNOWN.into());
            }
            if id == "inherit/1" && self.mode == Some("loss") {
                let lines: Vec<_> = text.lines().collect();
                let verdict = lines
                    .iter()
                    .position(|l| l.starts_with("EMERGENCY"))
                    .or_else(|| {
                        lines.iter().position(|l| {
                            !l.is_empty()
                                && !l.starts_with("tip =")
                                && !l.starts_with("this verdict")
                                && !l.starts_with("you hold")
                        })
                    })
                    .ok_or(UNKNOWN)?;
                self.emergency = lines[verdict].starts_with("EMERGENCY");
                result.push(lines[verdict].into());
                // lost-or-stolen reports the verdict but does not run the tip
                // guard used by current. Preserve the verdict in either case.
                let tip = mr_codec::eval::Tip {
                    height: i64::from(unsigned(&self.height)?),
                    time: i64::from(unsigned(&self.time)?),
                };
                let net = self.net.ok_or(CHAIN)?.parse().map_err(|_| CHAIN)?;
                let check = mr_codec::tip::check_tip(net, tip, mr_codec::tip::TipMode::WarnOnly);
                if !matches!(check,Ok(v) if v.outcome==mr_codec::guard::Outcome::Pass) {
                    result.push(TIP.into());
                    result.push("Get a new observation from your node and repeat the assessment. The timing below may be wrong.".into());
                }
                result.extend(
                    lines
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != verdict)
                        .map(|(_, l)| l.to_string()),
                );
            } else if id == "issue/2" {
                result.extend(self.set()?.summary());
                result.extend(
                    text.lines()
                        .filter(|l| {
                            l.starts_with("set id:")
                                || l.starts_with("card digest:")
                                || l.starts_with("seat map")
                                || l.starts_with("this set may have addenda:")
                                || l.starts_with("warning:")
                        })
                        .map(String::from),
                );
            } else {
                result.extend(text.lines().map(String::from))
            }
            result.extend(r.warnings.iter().cloned());
            for message in &r.remarks {
                if !message.is_empty() && *message != TIP {
                    result.push(message.to_string())
                }
            }
            if r.warning {
                result.push("Program warnings · Check the complete kit and all applicable periods before acting.".into())
            }
        }
        if self.tip_exception {
            result.push("Exception used · --accept-tip".into())
        }
        if self.fresh == Some(true) {
            result.push(format!(
                "Height {} · Median time {} · {} · From your observation. Spendability unchecked.",
                self.height,
                self.time,
                date(unsigned(&self.time)?)
            ))
        }
        Ok(result)
    }
    fn observation(&mut self, ui: &mut Ui) {
        let old = (self.height.clone(), self.time.clone());
        self.closed |= field(ui, "Height", &mut self.height, false);
        self.closed |= field(ui, "Median time", &mut self.time, false);
        if old.0 != self.height || old.1 != self.time {
            self.fresh = None;
            self.tip_exception = false;
            self.tip_offered = false;
        }
        if let Ok(t) = unsigned(&self.time) {
            ui.label(format!(
                "Your node’s time says {}. Did you read it within the last day?",
                date(t)
            ));
            ui.selectable_value(&mut self.fresh, Some(true), "Yes");
            ui.selectable_value(&mut self.fresh, Some(false), "No or not sure");
            if self.fresh == Some(false) {
                self.tip_exception = false;
                ui.label(STALE_TIP);
            }
        }
    }
    fn holdings(&mut self, ui: &mut Ui) {
        ui.label(LOSS);
        if let Ok(set) = self.set() {
            self.items
                .resize_with(usize::from(set.chain.next_seat()), Item::default);
            let hot = set.hot();
            for (i, item) in self.items.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.label(format!("Seat @{i}"));
                    let questions = if hot == Some(i) {
                        vec![(HOT_DEVICE, &mut item.signer)]
                    } else {
                        vec![
                            ("Seed plate", &mut item.plate),
                            ("Signer", &mut item.signer),
                        ]
                    };
                    for (kind, state) in questions {
                        ui.push_id(kind, |ui| {
                            ui.label(kind);
                            ui.label(
                                "Do you know it was destroyed? If you are not sure, it counts as stolen.",
                            );
                            for (answer, text) in [
                                (Holding::Destroyed, "Destroyed, I am sure"),
                                (Holding::Missing, "Lost, stolen or not sure"),
                                (Holding::Held, "I have it in my hand"),
                                (Holding::Elsewhere, "Another person has it"),
                                (Holding::Never, "There never was one"),
                            ] {
                                ui.selectable_value(state, Some(answer), text);
                            }
                        });
                    }
                });
            }
            ui.label(OTHER_ITEMS);
            ui.checkbox(&mut self.none_grown, "No seeds grown from another seat");
        }
    }
    fn mode(&mut self, ui: &mut Ui, id: &str) {
        let choices: &[(&str, &str)] = match id {
            "inherit/1" => &[
                ("Heir", "for-an-heir"),
                ("Co-signer", "for-a-co-signer"),
                ("Owner", "the-first-sitting"),
                ("Loss or theft", "loss"),
            ],
            "issue/1" => &[
                ("New plan", "new"),
                ("Policy extension", "extend"),
                ("Existing set", "existing"),
            ],
            _ => return,
        };
        for &(title, value) in choices {
            if ui
                .selectable_value(&mut self.mode, Some(value), title)
                .changed()
            {
                self.complete = false;
                self.items.clear();
                self.fresh = None;
                self.none_grown = false;
            }
        }
    }
    pub fn show(&mut self, ui: &mut Ui, p: &Programs, id: &str) -> bool {
        if self.closed {
            *self = Self::default();
            self.closed = true;
            ui.label(WRONG_DESK);
            return false;
        }
        if self.run.reviewing() {
            let replies = self.run.show(ui);
            if let Some(v) = replies {
                match self.summarize(id, &v) {
                    Ok(r) => self.result = r,
                    Err(e) => self.run.error = Some(e),
                }
            }
            if !self.run.reviewing() && self.result.is_empty() {
                self.tip_exception = false;
                self.evidence.deadline = false;
            }
            if self.run.error.as_deref() == Some(DEADLINE) && self.evidence.spend == Some(true) {
                self.evidence.offered = true;
                self.run.error = None;
            }
            if self.run.error.as_deref() == Some(TIP) {
                self.tip_offered = true;
            }
            return false;
        }
        if !self.result.is_empty() {
            ui.heading(if self.emergency {
                "Act now"
            } else {
                "Completed with warnings"
            });
            for text in &self.result {
                ui.label(text);
            }
            ui.label("Program status 0 · No wallet changes");
            if id == "inherit/4" && ui.button("Change scope").clicked() {
                *self = Self::default();
                return false;
            }
            if ui.button("Edit").clicked() {
                *self = Self::default();
            }
            return ui.button("Finish").clicked();
        }
        if self.tip_offered && self.fresh == Some(true) {
            ui.label(TIP);
            ui.label("--accept-tip changes this check");
            ui.label(format!(
                "Height {} · Median time {}",
                self.height, self.time
            ));
            ui.label(TIME_CHANGE);
            ui.label("Accept a tip whose height and time disagree with this release's anchor by more than 180 days");
            if ui.button("Apply --accept-tip once").clicked() {
                self.tip_exception = true;
                self.tip_offered = false;
                self.run.review(self.plan(id, p));
                if !self.run.reviewing() {
                    self.tip_exception = false;
                }
                return false;
            }
            if ui.button("Go back").clicked() {
                self.tip_offered = false;
                self.fresh = None;
                self.run.error = None;
            }
            return false;
        }
        if id == "inherit/3" && self.evidence.offered {
            self.deadline_sheet(ui, p);
            return false;
        }
        if id == "inherit/3" && !self.purpose(ui) {
            return false;
        }
        let old = self.net;
        network(ui, &mut self.net);
        if old != self.net {
            *self = Self {
                net: self.net,
                evidence: member::Evidence::purpose_only(self.evidence.spend),
                ..Default::default()
            }
        }
        self.mode(ui, id);
        let needs = match id {
            "inherit/1" => self.mode == Some("loss"),
            "issue/1" => self.mode == Some("existing"),
            _ => true,
        };
        if needs {
            let before = self.cards.clone();
            self.closed |= field(ui, "Cards", &mut self.cards, true);
            ui.label("One complete card per line. Give all linked cards. Include later cards and changes.");
            if before != self.cards {
                self.evidence.hot = None;
                self.evidence.kits = None;
                self.complete = false;
                self.items.clear();
                self.none_grown = false;
                self.tip_exception = false;
                self.tip_offered = false;
            }
            ui.checkbox(&mut self.complete, "I have every card in this set");
            if !self.complete {
                ui.label(CHAIN);
            }
        }
        if id == "inherit/2" || id == "inherit/1" && needs {
            self.observation(ui)
        }
        let action = match id {
            "inherit/1" => {
                if needs {
                    self.holdings(ui)
                }
                "Read instructions"
            }
            "inherit/2" => {
                self.closed |= field(ui, "Shape", &mut self.shape, false);
                self.closed |= field(ui, "Slot", &mut self.slot, false);
                self.closed |= field(ui, "Lead", &mut self.lead, false);
                ui.label("Use the card’s horizon. No search beyond it.");
                "Check period"
            }
            "issue/1" => {
                match self.mode {
                    Some("new") => {
                        for s in [
                            "owner-heir",
                            "2of3-heir",
                            "3of5-2heirs",
                            "owner-heir-tr",
                            "2of3-heir-tr",
                            "3of5-2heirs-tr",
                        ] {
                            ui.selectable_value(&mut self.scheme, Some(s), s);
                        }
                    }
                    Some("extend") => {
                        ui.label("An existing policy needs its complete card.");
                        self.closed |= field(ui, "Policy card", &mut self.policy, true);
                    }
                    Some("existing") => self.closed |= field(ui, "Shape", &mut self.shape, false),
                    _ => (),
                }
                "List units"
            }
            "issue/2" => "Review chain",
            "issue/4" | "inherit/3" | "inherit/4" => self.evidence_fields(ui, id),
            _ => return false,
        };
        if self.closed {
            return false;
        }
        if ui.button(action).clicked() {
            self.run.review(self.plan(id, p));
        }
        if !self.run.reviewing() {
            self.run.show(ui);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    fn program() -> Programs {
        [(
            CliTab::Mr,
            super::super::program::Program {
                executable: Some(std::env::var_os("MR_BIN").unwrap().into()),
                ..Default::default()
            },
        )]
        .into_iter()
        .collect()
    }
    pub(super) fn page() -> Papers {
        Papers {
            net: Some("signet"),
            cards: include_str!("../../tests/fixtures/tasks/mr.txt")
                .trim()
                .into(),
            height: "270000".into(),
            time: "1745700000".into(),
            fresh: Some(true),
            shape: "0".into(),
            slot: "0".into(),
            lead: "60d".into(),
            ..Default::default()
        }
    }
    pub(super) fn run(a: &mut Papers, id: &str) -> Check<Vec<String>> {
        let v = a.plan(id, &program())?.execute(&AtomicBool::new(false))?;
        a.summarize(id, &v)
    }
    pub(super) fn both(state: Holding) -> Item {
        Item {
            plate: Some(state),
            signer: Some(state),
        }
    }
    #[test]
    #[ignore = "requires released MR_BIN"]
    fn public_kit_preview() {
        assert!(private_output("ms1abc"));
        assert!(!private_output("the ms1 plate of A"));
        let mut a = page();
        assert_eq!(date(0), "1970-01-01 UTC");
        assert_eq!(date(951782400), "2000-02-29 UTC");
        assert_eq!(run(&mut a, "issue/2").unwrap_err(), CHAIN);
        a.complete = true;
        let original = a.cards.clone();
        a.cards = format!("{original}\n{original}");
        assert_eq!(run(&mut a, "issue/2").unwrap_err(), CHAIN);
        a.cards = original;
        assert!(run(&mut a, "issue/2")
            .unwrap()
            .iter()
            .any(|s| s.contains("Surviving seats on this card")));
        a.mode = Some("new");
        a.scheme = Some("owner-heir-tr");
        assert!(run(&mut a, "issue/1")
            .unwrap()
            .iter()
            .any(|s| s.contains("unit 0")));
        a.mode = Some("extend");
        for input in [
            include_str!("../../tests/fixtures/tasks/spellings/after.pol"),
            include_str!("../../tests/fixtures/tasks/spellings/hash.pol"),
        ] {
            a.policy = input.into();
            assert!(run(&mut a, "issue/1")
                .unwrap()
                .iter()
                .any(|s| s.contains("unit 0")));
        }
        a.mode = Some("existing");
        assert!(run(&mut a, "issue/1")
            .unwrap()
            .iter()
            .any(|s| s.starts_with("unit 0")));
        for role in ["for-an-heir", "for-a-co-signer", "the-first-sitting"] {
            a.mode = Some(role);
            run(&mut a, "inherit/1").unwrap();
        }
        a.mode = Some("loss");
        a.items = vec![Item::default(), both(Holding::Held)];
        assert!(a.plan("inherit/1", &program()).is_err());
        a.items[0] = both(Holding::Missing);
        let lines = run(&mut a, "inherit/1").unwrap();
        assert!(
            a.emergency
                && lines[0].starts_with("EMERGENCY.")
                && lines.iter().any(|s| s == "sweep order: shape 0")
        );
        a.items[0].plate = Some(Holding::Destroyed);
        a.items[0].signer = Some(Holding::Held);
        assert!(
            run(&mut a, "inherit/1").unwrap()[0].starts_with("no seat is left") && !a.emergency
        );
        a.fresh = Some(false);
        assert_eq!(run(&mut a, "inherit/2").unwrap_err(), STALE_TIP);
        a.fresh = Some(true);
        assert!(run(&mut a, "inherit/2")
            .unwrap()
            .iter()
            .any(|s| s == "slot 0: epoch 0"));
        a.time = "1790000000".into();
        assert_eq!(run(&mut a, "inherit/2").unwrap_err(), TIP);
        a.tip_exception = true;
        assert!(run(&mut a, "inherit/2")
            .unwrap()
            .iter()
            .any(|s| s == "Exception used · --accept-tip"));
    }

    #[test]
    #[ignore = "requires released MR_BIN"]
    fn every_plate_signer_pair_agrees_with_the_loss_program() {
        use Holding::*;
        // Seat 1 has an incident in every row so the otherwise uneventful
        // pairs also exercise the program. P and S denote destroyed items.
        let choices = [Destroyed, Missing, Held, Elsewhere, Never];
        let destruction = [
            ["PS", "P", "P", "P", "PS"],
            ["S", "", "", "", ""],
            ["S", "", "", "", ""],
            ["S", "", "", "", ""],
            ["PS", "", "", "", "PS"],
        ];
        let mut a = page();
        a.mode = Some("loss");
        a.complete = true;
        let p = program();
        for (i, plate) in choices.into_iter().enumerate() {
            for (j, signer) in choices.into_iter().enumerate() {
                a.items = vec![
                    Item {
                        plate: Some(plate),
                        signer: Some(signer),
                    },
                    Item {
                        plate: Some(Missing),
                        signer: Some(Held),
                    },
                ];
                let mut expected = vec!["--network", "signet", a.cards.trim()];
                if i == 1 {
                    expected.push("ms1@0")
                }
                if j == 1 {
                    expected.push("signer@0")
                }
                expected.push("ms1@1");
                if destruction[i][j].contains('P') {
                    expected.extend(["--destroyed", "ms1@0"])
                }
                if destruction[i][j].contains('S') {
                    expected.extend(["--destroyed", "signer@0"])
                }
                expected.extend([
                    "--held",
                    if i == 2 || j == 2 { "@0,@1" } else { "@1" },
                    "--height",
                    "270000",
                    "--time",
                    "1745700000",
                ]);
                let plan = a.plan("inherit/1", &p).unwrap();
                assert_eq!(plan.calls[0].args, expected, "plate {i}, signer {j}");
                let direct = std::process::Command::new(std::env::var_os("MR_BIN").unwrap())
                    .arg("lost-or-stolen")
                    .args(expected)
                    .output()
                    .unwrap();
                assert!(direct.status.success(), "plate {i}, signer {j}");
                let output = String::from_utf8(direct.stdout).unwrap();
                let replies = plan.execute(&AtomicBool::new(false)).unwrap();
                let shown = a.summarize("inherit/1", &replies).unwrap();
                assert_eq!(
                    a.emergency,
                    output.lines().any(|line| line.starts_with("EMERGENCY."))
                );
                for line in output.lines().filter(|l| !l.is_empty()) {
                    assert!(
                        shown.iter().any(|s| s == line),
                        "plate {i}, signer {j} omitted {line}"
                    );
                }
            }
        }
    }
}
