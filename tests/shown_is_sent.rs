//! Money check (2026-12-25): forms that make or read keys, cards, descriptors
//! or addresses are filled at random, and the command is compared with the
//! drawn window: every value filled in is in the command or refused in words,
//! and nothing is in the command that the window does not show.
//!
//! The window is read from its accessibility tree and its painted text, not
//! from the program's own state. The seed is fixed; `SHOWN_IS_SENT_ROUNDS`
//! fills every form more often and `SHOWN_IS_SENT_SEED` picks other fillings.
#![cfg(target_os = "linux")]

mod hunt_common;

use std::collections::{BTreeMap, BTreeSet};

use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{by, Queryable};
use hunt_common::{schemas, with_form, Window};
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::channels::plan_for_run;
use mnemonic_gui::form::conditional::{keys_not_sent, run_block_text};
use mnemonic_gui::form::invocation::{assemble_argv, is_gui_managed_flag};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::form::slot_editor::{SlotRow, SlotSubkey};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::schema::{
    self, FlagKind, FlagSchema, FlagValue, FormState, NumberMax, Schema, SeatValue, SubcommandSchema,
    TaggedOrIndexedValue, TimestampValue,
};
use mnemonic_gui::secrets::flag_is_secret;

/// The `mnemonic` forms of the check; of `md`, `mk` and `mr` it is every form.
const MNEMONIC: [&str; 5] = ["bundle", "restore", "verify-bundle", "convert", "export-wallet"];
const KEYS: [&str; 3] = [hunt_common::A, hunt_common::B, "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M"];

/// SplitMix64: the fillings are the same on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
    fn of<'a, T: ?Sized>(&mut self, of: &[&'a T]) -> &'a T {
        of[self.below(of.len())]
    }
}

fn forms() -> Vec<(CliTab, &'static Schema, &'static SubcommandSchema)> {
    let mut out = Vec::new();
    for (tab, sch) in schemas() {
        for sub in sch.subcommands {
            let times = if sub.allows_slots { 5 } else { 1 };
            let wanted = match sch.cli_name {
                "mnemonic" => MNEMONIC.contains(&sub.name),
                "md" | "mk" | "mr" => true,
                _ => false,
            };
            // The forms that make a wallet from keys are filled most.
            if wanted {
                out.extend(vec![(tab, sch, sub); times]);
            }
        }
    }
    out
}

/// A card string by its shape, another one each time.
fn card(rng: &mut Rng, kind: &str) -> String {
    let body = (0..30).map(|_| b"qpzry9x8gf2tvdw0s3jn54khce6mua7l"[rng.below(32)] as char);
    format!("{kind}1{}", body.collect::<String>())
}

/// A text for the field or positional `name`: mostly of the kind it takes.
fn some_text(rng: &mut Rng, name: &str, n: usize) -> String {
    if rng.chance(4) {
        return [format!("w{n} two"), format!("q'{n}\"x"), format!("w{n}")][rng.below(3)].clone();
    }
    let key = rng.of(&KEYS).to_string();
    match name.to_ascii_lowercase().as_str() {
        "--descriptor" | "descriptors" | "template" | "--template" => rng
            .of(&[
                "wpkh(@0/<0;1>/*)",
                "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))",
                "tr(@0/<0;1>/*)",
                "wsh(pk(@0/<0;1>/*))",
                &format!("wpkh([73c5da0a/84h/1h/0h]{key}/<0;1>/*)"),
            ])
            .to_string(),
        "expr" | "--from-policy" => format!("or(pk(@0/<0;1>/*),and(pk(@1/<0;1>/*),older({n})))"),
        "strings" | "phrases" | "md1-strings" | "--md1" | "--from-md1" => card(rng, "md"),
        "mk1-strings" | "mk1_strings" | "--mk1" | "--from-mk1" => card(rng, "mk"),
        "mr1" | "mr1 strings" | "--card" | "--sibling" => card(rng, "mr"),
        "--xpub" | "--expect-xpub" => key,
        "--key" | "--keys" | "--cosigner" => format!("@{}={key}", rng.below(4)),
        "--origin-fingerprint" | "--expect-fingerprint" | "--tie" => {
            format!("{:08x}", rng.next() as u32)
        }
        "--fingerprint" => format!("@{}={:08x}", rng.below(4), rng.next() as u32),
        "--chunk-set-id" | "--expect-wallet-id" => format!("{:08x}", rng.next() as u32),
        "--path" | "--origin" | "--origin-path" => {
            let place = if rng.chance(20) { "@1=" } else { "" };
            format!("{place}m/{}h/1h/{}h", rng.of(&["84", "48", "86"]), rng.below(9))
        }
        _ => n.to_string(),
    }
}

fn some_value(rng: &mut Rng, flag: &FlagSchema, n: usize) -> FlagValue {
    match flag.kind {
        FlagKind::Text => FlagValue::Text(some_text(rng, flag.name, n)),
        FlagKind::Number { min, max } => {
            let top = if let NumberMax::Static(m) = max { m } else { 5 };
            FlagValue::Number(min + rng.below((top - min).clamp(0, 20) as usize + 1) as i64)
        }
        FlagKind::Dropdown(o) => FlagValue::Dropdown(rng.of(o).to_string()),
        FlagKind::Boolean => FlagValue::Boolean(true),
        FlagKind::Range => {
            let a = rng.below(9) as u32;
            FlagValue::Range(a, a + rng.below(9) as u32)
        }
        FlagKind::Timestamp => FlagValue::Timestamp(TimestampValue::Unix(1_700_000_000 + n as u64)),
        FlagKind::NodeValueComposite(o) => {
            let node = rng.of(o).to_string();
            let value = match node.as_str() {
                "xpub" => rng.of(&KEYS).to_string(),
                "path" => some_text(rng, "--path", n).replace("@1=", ""),
                "fingerprint" => some_text(rng, "--origin-fingerprint", n),
                _ => format!("v{n}"),
            };
            FlagValue::NodeValueComposite { node, value }
        }
        FlagKind::TaggedOrIndexed(_) => {
            FlagValue::TaggedOrIndexed(TaggedOrIndexedValue::Indexed(rng.below(9) as u8))
        }
        FlagKind::Path { .. } => {
            FlagValue::Path(if rng.chance(5) { "-".into() } else { format!("/x/file {n}") })
        }
        FlagKind::SeatRow(kind) => FlagValue::NodeValueComposite {
            node: rng.below(4).to_string(),
            value: match kind {
                SeatValue::None => String::new(),
                SeatValue::Path => format!("/x/seat{n}"),
                SeatValue::Lang(l) => rng.of(l).to_string(),
            },
        },
    }
}

/// Fill the form at random. The second list says what was filled in: the field
/// and, unless it is a tick, the token that says it in a command.
fn fill(rng: &mut Rng, sub: &SubcommandSchema) -> (FormState, Vec<(String, Option<String>)>) {
    let mut st = FormState::default();
    let mut filled = Vec::new();
    let mut n = 0;
    let busy = [10, 25, 50][rng.below(3)];
    for flag in sub.flags {
        if is_gui_managed_flag(flag.name) || (flag.name == "--slot" && sub.allows_slots) {
            continue;
        }
        // The choices Run waits for are mostly made.
        let choice = matches!(flag.name, "--network" | "--scheme" | "--threshold" | "--multisig-path-family")
            || matches!(flag.name, "--context" | "--wrapper" | "--tie")
            || flag.required;
        if !rng.chance(if choice { 85 } else { busy }) {
            continue;
        }
        for _ in 0..if flag.repeating { 1 + rng.below(3) } else { 1 } {
            n += 1;
            let empty_row = flag.repeating && rng.chance(4);
            if flag_is_secret(flag) && matches!(flag.kind, FlagKind::Text) {
                let v = if empty_row { String::new() } else { format!("s{n} é{}", " ".repeat(rng.below(2))) };
                let row = SecretLineEdit::from_text(&v);
                st.secret_widgets.entry(flag.name.into()).or_default().push(row);
                filled.push((flag.name.to_string(), Some(v)));
                continue;
            }
            let mut v = some_value(rng, flag, n);
            if let (true, FlagValue::Text(t)) = (empty_row, &mut v) {
                t.clear();
            }
            if let Some(token) = token_of(&v) {
                filled.push((flag.name.to_string(), token));
            }
            st.values.push((flag.name.into(), v));
        }
    }
    if sub.allows_slots {
        for index in 0..rng.below(5) as u8 {
            for _ in 0..1 + rng.below(2) {
                let subkey = if rng.chance(60) {
                    SlotSubkey::Xpub
                } else {
                    SlotSubkey::ALL[rng.below(SlotSubkey::ALL.len())]
                };
                n += 1;
                let value = match subkey {
                    _ if rng.chance(4) => String::new(),
                    SlotSubkey::Xpub => rng.of(&KEYS).to_string(),
                    SlotSubkey::Path => some_text(rng, "--path", n).replace("@1=", ""),
                    SlotSubkey::Fingerprint => some_text(rng, "--origin-fingerprint", n),
                    _ => format!("k{n}"),
                };
                let said = format!("@{index}.{}={value}", subkey.as_str());
                filled.push(("--slot".into(), Some(if value.is_empty() { String::new() } else { said })));
                st.slots.rows.push(SlotRow { index, subkey, value });
            }
        }
    }
    for pos in sub.positional_args {
        for _ in 0..if pos.repeating { rng.below(4) } else { rng.below(2) } {
            n += 1;
            let v = some_text(rng, pos.name, n);
            if pos.secret {
                let key = format!("positional:{}", pos.name);
                st.secret_widgets.entry(key).or_default().push(SecretLineEdit::from_text(&v));
            } else {
                st.positionals.push(v.clone());
            }
            filled.push((pos.name.into(), Some(v)));
        }
    }
    (st, filled)
}

/// The words a command says a value with: `Some(None)` for a tick, `None` for
/// a value that says nothing.
fn token_of(v: &FlagValue) -> Option<Option<String>> {
    Some(Some(match v {
        FlagValue::Boolean(true) => return Some(None),
        FlagValue::Boolean(false) | FlagValue::Unset => return None,
        FlagValue::Text(t) | FlagValue::Dropdown(t) => t.clone(),
        FlagValue::Path(p) => p.clone(),
        FlagValue::Number(n) => n.to_string(),
        FlagValue::Range(a, b) => format!("{a},{b}"),
        FlagValue::Timestamp(TimestampValue::Unix(t)) => t.to_string(),
        FlagValue::Timestamp(_) => return None,
        FlagValue::TaggedOrIndexed(TaggedOrIndexedValue::Indexed(i)) => format!("@{i}"),
        FlagValue::TaggedOrIndexed(_) => return None,
        FlagValue::NodeValueComposite { node, value } if value.is_empty() => node.clone(),
        FlagValue::NodeValueComposite { node, value } => format!("{node}={value}"),
    }))
}

/// One control of the drawn window.
#[derive(Debug, Clone)]
struct Control {
    role: Role,
    text: String,
    ticked: bool,
    on: bool,
}

/// What the window shows: the controls beside each field name, the slot rows,
/// and every line of text.
#[derive(Default)]
struct Shown {
    fields: BTreeMap<String, Vec<Control>>,
    slots: Vec<Control>,
    lines: Vec<String>,
}

fn painted(shape: &egui::Shape, out: &mut Vec<(egui::Pos2, String)>) {
    match shape {
        egui::Shape::Text(t) => out.push((t.pos, t.galley.text().to_string())),
        egui::Shape::Vec(v) => v.iter().for_each(|s| painted(s, out)),
        _ => {}
    }
}

fn read(h: &Window, bin: &str, sub: &SubcommandSchema) -> Shown {
    let mut texts = Vec::new();
    for s in &h.output().shapes {
        painted(&s.shape, &mut texts);
    }
    // The text drawn beside a field, and the name of the field.
    let names: Vec<(&str, &str)> = sub
        .flags
        .iter()
        .map(|f| (f.name, f.name))
        .chain(sub.positional_args.iter().map(|p| {
            (mnemonic_gui::form::widget::positional_label(bin, sub.name, p.name), p.name)
        }))
        .collect();
    let name_of = |line: &str| {
        // A positional is drawn as `name *...`: needed, repeating.
        let bare = line.trim_end_matches("...").trim_end_matches(" *").trim_end();
        [line, bare]
            .into_iter()
            .find_map(|l| names.iter().find(|(drawn, _)| *drawn == l))
            .map(|(_, name)| name.to_string())
    };
    let mut shown = Shown::default();
    let mut field: Option<String> = None;
    let mut in_slots = false;
    // The panel of the form begins below the choice of the subcommand.
    let mut in_form = false;
    for node in h.query_all(by()) {
        let role = node.role();
        let label = node.label().unwrap_or_default();
        let value = node.value().unwrap_or_default();
        if role == Role::Label {
            shown.lines.push(value.clone());
            in_form |= value == "subcommand";
            if value == "Slot rows:" {
                in_slots = true;
            } else if let Some(name) = name_of(&value) {
                in_slots = false;
                field = Some(name);
            }
            continue;
        }
        if !in_form {
            continue;
        }
        let mut c = Control {
            role,
            text: value,
            ticked: node.toggled() == Some(Toggled::True),
            on: !node.is_disabled(),
        };
        match role {
            Role::CheckBox => {
                if let Some(name) = name_of(&label) {
                    field = Some(name);
                } else if !label.is_empty() {
                    continue;
                }
            }
            // The tree does not hold the chosen option; the paint does.
            Role::ComboBox => {
                let b = node.raw_bounds().expect("a drawn control has bounds");
                let inside = |p: &egui::Pos2| {
                    (b.x0..b.x1).contains(&f64::from(p.x)) && (b.y0..b.y1).contains(&f64::from(p.y))
                };
                c.text = texts.iter().find(|(p, _)| inside(p)).map(|(_, t)| t.clone()).unwrap_or_default();
            }
            Role::TextInput | Role::PasswordInput | Role::MultilineTextInput | Role::SpinButton => {}
            _ => continue,
        }
        if in_slots {
            shown.slots.push(c);
        } else if let Some(name) = &field {
            shown.fields.entry(name.clone()).or_default().push(c);
        }
    }
    shown
}

/// Do these controls show `token`? A masked control shows only its length.
fn shows(controls: &[&Control], token: &str) -> bool {
    let is = |c: &Control, part: &str| {
        if c.role == Role::PasswordInput {
            c.text.chars().all(|m| m == '•') && c.text.chars().count() == part.chars().count()
        } else {
            c.text == part
        }
    };
    if controls.iter().any(|c| is(c, token)) {
        return true;
    }
    // A row of several controls: `node=value`, `3,9`, `@3`.
    let pairs = |sep: char| {
        token.split_once(sep).is_some_and(|(a, b)| controls.windows(2).any(|w| is(w[0], a) && is(w[1], b)))
    };
    pairs('=') || pairs(',') || token.strip_prefix('@').is_some_and(|i| controls.iter().any(|c| is(c, i)))
}

/// `@N.subkey=value` as the slot rows show it: index, subkey, value.
fn slot_is_shown(slots: &[Control], token: &str) -> bool {
    let (lhs, value) = token.split_once('=').unwrap();
    let (index, subkey) = lhs.trim_start_matches('@').split_once('.').unwrap();
    let place: Vec<&Control> = slots.iter().collect();
    place.windows(3).any(|w| {
        w[0].role == Role::SpinButton
            && w[0].text == index
            && w[1].text == subkey
            && w.iter().all(|c| c.on)
            && shows(&w[2..], value)
    })
}

/// The command as fields and values.
fn said(sch: &Schema, sub: &SubcommandSchema, argv: &[String]) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let start = assemble_argv(sch, sub, &FormState::default()).len();
    let mut rest = argv[start..].iter();
    while let Some(t) = rest.next() {
        match sub.flags.iter().find(|f| f.name == t) {
            Some(f) if matches!(f.kind, FlagKind::Boolean) => out.push((t.clone(), None)),
            Some(_) => out.push((t.clone(), Some(rest.next().expect("a value").clone()))),
            None if t == "--" => {}
            None => out.push(("<>".into(), Some(t.clone()))),
        }
    }
    out
}

struct Tally {
    fillings: usize,
    stopped: usize,
    values: usize,
    sent: usize,
    named_off: usize,
    tokens: usize,
}

fn open(tab: CliTab, sch: &Schema, sub: &SubcommandSchema, st: FormState) -> (Window, String) {
    let f = |p: &str| Detected::Found(std::path::PathBuf::from(p));
    let found = AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: tab,
    };
    let key = format!("{}:{}", sch.cli_name, sub.name);
    let mut app = MnemonicGuiApp::new_headless(found, Some(with_form(&key, FormState::default())), None);
    // Put in as typed, not as read from a draft: a draft holds no secret.
    app.form_state.insert(key.clone(), st);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.name.to_string());
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::Vec2::new(2400.0, 9000.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    (h, key)
}

/// Compare one filling. Every difference is a line in `bad`.
fn compare(
    (tab, sch, sub): (CliTab, &'static Schema, &'static SubcommandSchema),
    st: FormState,
    filled: &[(String, Option<String>)],
    tally: &mut Tally,
    bad: &mut Vec<String>,
) {
    let (h, key) = open(tab, sch, sub, st);
    let shown = read(&h, sch.cli_name, sub);
    let st = &h.state().form_state[&key];
    let argv = assemble_argv(sch, sub, st);
    let said = said(sch, sub, &argv);
    let stop = run_block_text(sch.cli_name, sub.name, st)
        .or_else(|| match plan_for_run(sch, sub, st) {
            Err(refused) => Some(refused.line("Run")),
            Ok(plan) => keys_not_sent(sub, st, &plan.argv),
        })
        .unwrap_or_default();
    let off_line = shown.lines.iter().find(|l| l.starts_with("Note: Filled in but not in the command"));
    let is_named = |f: &str| {
        off_line.is_some_and(|l| l.split([' ', ',', '.']).any(|w| w == f))
    };
    tally.fillings += 1;
    tally.stopped += usize::from(!stop.is_empty());
    let mut fail = |what: String| {
        bad.push(format!("{} {}: {what}\n    stop {stop:?}\n    {argv:?}", sch.cli_name, sub.name))
    };

    // A stop must be on the screen, not only in a tip.
    if !stop.is_empty() && !shown.lines.iter().any(|l| l.contains(&stop)) {
        let last: Vec<&String> = shown.lines.iter().rev().take(6).collect();
        fail(format!("the stop is not on the screen: {last:?}"));
    }

    let is_positional = |f: &str| sub.positional_args.iter().any(|p| p.name == f);
    let same = |f: &str, s: &str| f == s || (s == "<>" && is_positional(f));
    // An empty row of a repeating field states a key or a card, too, unless the
    // field is greyed.
    let states_one = |f: &str| {
        sub.flags.iter().any(|x| x.name == f && x.repeating)
            && (f == "--slot" || shown.fields.get(f).is_some_and(|c| c.iter().any(|c| c.on)))
    };
    let default_of = |f: &str| sub.flags.iter().find(|x| x.name == f).and_then(|x| x.default_value);
    // The one empty `@0.xpub` row that a fresh form has, where the keys come from a
    // descriptor or an import envelope: it states no key.
    let own_row = matches!(&st.slots.rows[..],
        [r] if r.index == 0 && r.subkey == SlotSubkey::Xpub && r.value.is_empty());

    // Every value filled in is in the command or refused in words.
    for (f, token) in filled {
        tally.values += 1;
        if said.iter().any(|(g, t)| same(f, g) && t == token) {
            tally.sent += 1;
        } else if is_named(f) {
            tally.named_off += 1;
        } else if stop.is_empty()
            && (token.as_deref() != Some("") || states_one(f))
            && token.as_deref() != default_of(f)
            && !token.as_deref().is_some_and(schema::dropdown_value_is_gui_only)
            && !(f == "--slot" && own_row)
        {
            fail(format!("{f} {token:?} was filled in, is not in the command, and no word says so"));
        }
    }

    // Nothing is in the command that the window does not show, switched on.
    for (f, token) in &said {
        tally.tokens += 1;
        let ok = match token {
            Some(t) if f == "--slot" && sub.allows_slots => slot_is_shown(&shown.slots, t),
            Some(t) => shown.fields.iter().filter(|(g, _)| same(g, f)).any(|(_, c)| {
                shows(&c.iter().filter(|c| c.on).collect::<Vec<_>>(), t)
            }),
            None => shown.fields.get(f).is_some_and(|c| c.iter().any(|c| c.on && c.ticked)),
        };
        if !ok {
            fail(format!("the command says {f} {token:?}; the window shows {:?} {:?}", shown.fields.get(f), shown.slots));
        }
    }

    // What the window shows switched on is in the command, whoever put it there.
    if stop.is_empty() {
        for (f, controls) in &shown.fields {
            // The kind chosen beside an empty box is no answer.
            let composite = sub.flags.iter().any(|x| {
                x.name == f && matches!(x.kind, FlagKind::NodeValueComposite(_) | FlagKind::SeatRow(_))
            });
            for c in controls.iter().filter(|c| c.on && !(composite && c.role == Role::ComboBox)) {
                let is_empty = c.text.is_empty() || c.text.starts_with('(') || Some(c.text.as_str()) == default_of(f);
                let in_it = match c.role {
                    Role::CheckBox => !c.ticked || said.iter().any(|(g, _)| g == f),
                    _ => is_empty || said.iter().any(|(g, t)| same(f, g) && t.is_some()),
                };
                if !in_it {
                    fail(format!("the window shows {f} {c:?}; the command does not say it"));
                }
            }
        }
    }
}

fn env_or(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().map_or(or, |v| v.parse().expect("a number"))
}

#[test]
fn the_command_says_what_the_window_shows() {
    let rounds = env_or("SHOWN_IS_SENT_ROUNDS", 10);
    let seed = env_or("SHOWN_IS_SENT_SEED", 20261225);
    let forms = forms();
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let jobs: Vec<(u64, usize)> =
        (0..rounds).flat_map(|r| (0..forms.len()).map(move |f| (r, f))).collect();
    let results: Vec<(Tally, Vec<String>, BTreeSet<String>)> = std::thread::scope(|s| {
        let (jobs, forms) = (&jobs, &forms);
        let work = |t: usize| {
            move || {
                let mut tally =
                    Tally { fillings: 0, stopped: 0, values: 0, sent: 0, named_off: 0, tokens: 0 };
                let (mut bad, mut open_forms) = (Vec::new(), BTreeSet::new());
                for (round, form) in jobs.iter().skip(t).step_by(threads) {
                    let mut rng = Rng(seed ^ (round << 20) ^ (*form as u64));
                    let what = forms[*form];
                    let (st, filled) = fill(&mut rng, what.2);
                    let before = tally.stopped;
                    let had = bad.len();
                    compare(what, st, &filled, &mut tally, &mut bad);
                    if tally.stopped == before {
                        open_forms.insert(format!("{} {}", what.1.cli_name, what.2.name));
                    }
                    for b in &mut bad[had..] {
                        *b = format!("[round {round}] {b}");
                    }
                }
                (tally, bad, open_forms)
            }
        };
        let running: Vec<_> = (0..threads).map(|t| s.spawn(work(t))).collect();
        running.into_iter().map(|r| r.join().expect("a worker")).collect()
    });
    let sum = |f: fn(&Tally) -> usize| results.iter().map(|(t, ..)| f(t)).sum::<usize>();
    let bad: Vec<&String> = results.iter().flat_map(|(_, b, _)| b).collect();
    let ran: BTreeSet<&String> = results.iter().flat_map(|(.., o)| o).collect();
    println!(
        "{} fillings of {} forms ({} names), {} stopped in words; {} values filled in: {} sent, {} named as switched off; \
         {} command tokens checked; {} forms ran at least once; {} differences",
        sum(|t| t.fillings), forms.len(), forms.iter().map(|f| (f.1.cli_name, f.2.name)).collect::<BTreeSet<_>>().len(), sum(|t| t.stopped), sum(|t| t.values), sum(|t| t.sent),
        sum(|t| t.named_off), sum(|t| t.tokens), ran.len(), bad.len(),
    );
    for f in &forms {
        let name = format!("{} {}", f.1.cli_name, f.2.name);
        if !ran.contains(&name) {
            println!("always stopped: {name}");
        }
    }
    let first: Vec<&str> = bad.iter().take(25).map(|b| b.as_str()).collect();
    assert!(bad.is_empty(), "{} differences:\n{}", bad.len(), first.join("\n"));
    assert!(sum(|t| t.sent) > 100 && sum(|t| t.tokens) > 100, "too little was compared");
}

/// The copied POSIX command, run by a real shell, starts the program with the
/// words that Run gives it. Every form of every program.
#[test]
fn the_copied_command_starts_the_program_as_run_does() {
    use mnemonic_gui::form::channels::copy::{copy_commands, CopyState};
    use std::os::unix::fs::PermissionsExt;
    let rounds = env_or("SHOWN_IS_SENT_ROUNDS", 10);
    let dir = tempfile::tempdir().unwrap();
    for (_, sch) in schemas() {
        let p = dir.path().join(sch.cli_name);
        std::fs::write(&p, "#!/bin/sh\nprintf '%s\\0' \"${0##*/}\" \"$@\" > \"$WORDS\"\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:/usr/bin:/bin", dir.path().display());
    let words = dir.path().join("words.out");
    let (mut ran, mut with_secret, mut with_file, mut off, mut apart) = (0, 0, 0, 0, 0);
    let mut bad: Vec<String> = Vec::new();
    for round in 0..rounds {
        for (_, sch) in schemas() {
            for (i, sub) in sch.subcommands.iter().enumerate() {
                let mut rng = Rng(77 ^ (round << 20) ^ ((i as u64) << 8) ^ sch.cli_name.len() as u64);
                let (st, _) = fill(&mut rng, sub);
                let plan = plan_for_run(sch, sub, &st);
                let copy = copy_commands(sch, sub, &st, &|_| None).0;
                let stopped = run_block_text(sch.cli_name, sub.name, &st).is_some();
                let (text, plan) = match (copy, plan) {
                    (CopyState::Ready(t), Ok(p)) if !stopped => (t, p),
                    (CopyState::Ready(t), _) => {
                        apart += 1;
                        bad.push(format!("{} {}: Copy is on and Run is off: {t}", sch.cli_name, sub.name));
                        continue;
                    }
                    _ => {
                        off += 1;
                        continue;
                    }
                };
                if text.contains("<FILE") {
                    with_file += 1;
                    continue;
                }
                with_secret += usize::from(plan.has_secrets());
                for shell in ["sh", "bash"] {
                    let _ = std::fs::remove_file(&words);
                    let done = std::process::Command::new(shell)
                        .args(["-c", &text])
                        .env("PATH", &path)
                        .env("WORDS", &words)
                        .stdin(std::process::Stdio::null())
                        .output()
                        .unwrap();
                    let got = std::fs::read(&words).unwrap_or_default();
                    let got: Vec<String> = String::from_utf8(got)
                        .unwrap()
                        .split_terminator('\0')
                        .map(str::to_string)
                        .collect();
                    // Copy has no spelling for `@fd:N`: it names the
                    // variable of the same input. Nothing else may differ.
                    let mut want = plan.argv.clone();
                    for (k, b) in plan.bindings.iter().enumerate() {
                        if let (Some(at), Some(fd)) = (b.argv_index, b.binding.fd) {
                            want[at] = want[at].replace(&format!("@fd:{fd}"), &format!("@env:MNEMONIC_GUI_S{k}"));
                        }
                    }
                    if got != want {
                        bad.push(format!(
                            "{} {} in {shell}:\n  run  {:?}\n  copy {got:?}\n  text {text}\n  err {}",
                            sch.cli_name, sub.name, plan.argv, String::from_utf8_lossy(&done.stderr)
                        ));
                    }
                    ran += 1;
                }
            }
        }
    }
    println!("{ran} copies run in a shell, {with_secret} forms with a secret, {with_file} with a file, {off} off, {apart} on beside a refused Run; {} differences", bad.len());
    let first: Vec<&str> = bad.iter().take(12).map(|b| b.as_str()).collect();
    assert!(bad.is_empty(), "{} differences:\n{}", bad.len(), first.join("\n"));
    assert!(ran > 200, "too little was run");
}
