//! Review and execution for bounded, offline, public-only operations.
use super::{
    program::{required, Program},
    CliTab,
};
use bitcoin::hashes::{sha256, Hash};
use egui::Ui;
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

pub(super) type Programs = BTreeMap<CliTab, Program>;
pub(super) type Check<T> = Result<T, String>;
pub(super) const UNKNOWN: &str =
    "No reliable result. Check the program output before trying again.";
pub(super) const STALE: &str = "The program changed. Review again.";
pub(super) const UNTIED: &str = "Wallet binding · Unchecked. A key card names no wallet. Compare another address that you know before you trust these cards.";
pub(super) const FAR: &str = "Date or height lock · Far ahead. Check the number in the policy before you pay to this wallet.";
pub(super) const NO_KEY: &str =
    "Anyone can spend by this path once its condition is met. No key is needed.";
/// A line that the pinned md and mk print beside a sound result, with what the
/// page must say about it ("" for nothing). `None` is a line not known here.
pub(super) const FIRST_DEPOSIT: &str = "Check this address on the signer before the first deposit.";
fn remark(s: &str) -> Option<&'static str> {
    if s.starts_with("a Coldcard signs as the first registered wallet with the same keys") {
        Some("On a Coldcard, start from this member’s registered wallet. Another wallet can use the same keys.")
    } else if s.starts_with("before the first deposit to this shape, check this address") {
        Some(FIRST_DEPOSIT)
    } else if s.starts_with("compare seat checks: ") {
        Some("Compare each seat check with the independent kit record.")
    } else if s.starts_with("mr: this card is compromised:") {
        Some("This card is compromised. Do not register or fund it. Do not use its addresses as sweep destinations.")
    } else if s.starts_with("mr: seat @") && s.contains("not `--seat-check`") {
        Some("Seat check differs. Stop and check the key and the independent seat record.")
    } else if s.starts_with("mr: the set id is ") {
        Some("Set ID differs. Check the original card.")
    } else if s.starts_with("mr: every kit must hold the card with digest ") {
        Some("Every kit must have this card before you receive on it.")
    } else if s.starts_with("mr: card ") && s.contains(" is retired: successor ") {
        Some("This card was replaced. Give the card that replaced it first to receive money.")
    } else if s.starts_with("mr: epoch ") && s.contains("beyond the heir's default scan") {
        Some("An heir’s search does not reach this period. Do not receive here. Choose an earlier period.")
    } else if s.starts_with("mr: epoch ") && s.contains("does not exist on this card") {
        Some("This card has no such period.")
    } else if s.starts_with("mr: slot ") && s.ends_with(": open") {
        Some("This slot is open. A key can spend sooner than the plan says. Do not receive here. Choose another slot.")
    } else if s.starts_with("mr: the card digest is ") {
        Some("Card digest differs. Check the original engraving.")
    } else if s == "override: --accept-deadline" {
        Some(super::papers::DEADLINE)
    } else if s.contains("tip height") && s.contains("disagree") {
        Some(super::papers::TIP)
    } else if s.starts_with("this set may have addenda:") {
        Some("Check for addenda. Keep all cards of this set together.")
    } else if s.starts_with("warning: key @") && s.contains("alone spends now") {
        Some("A single key may spend now. Check the policy.")
    } else if s.starts_with("me: this is the number the device shows for a ")
        || s.starts_with("digest:")
    {
        Some("")
    } else if s.starts_with("WARNING: possible dust at output ") {
        Some("Possible dust. Check each amount with the signing wallet before engraving.")
    } else if s.starts_with("WARNING: signatures not checked:") {
        Some("Signatures unchecked.")
    } else if s.starts_with("WARNING: the plate is good only while ") {
        Some("The plate is usable only while every input stays unspent.")
    } else if s.starts_with("WARNING: when you are done, verify the ENGRAVING") {
        Some("Read back and compare the engraving itself.")
    } else if s.starts_with("note: after(") || s.starts_with("note: a hash path opens only with ") {
        Some("")
    } else if s.starts_with("warning: after(") && s.contains(" Until then nobody can use ") {
        Some(FAR)
    } else if s.starts_with("warning: no key card names its wallet, ")
        || s.starts_with("warning: the key card names no wallet, ")
        || s.starts_with("note: the card names no wallet: ")
        || (s.starts_with("note: key card ") && s.contains(" names no wallet; its key is one of "))
    {
        Some(UNTIED)
    } else if s.contains(" -- a spend path that needs no key. ") {
        Some(NO_KEY)
    } else {
        None
    }
}
const LIMIT: u64 = 2 * 1024 * 1024;

pub(super) fn digest(path: &Path) -> Check<sha256::Hash> {
    let mut file = std::fs::File::open(path).map_err(|_| STALE)?;
    let mut h = sha256::Hash::engine();
    std::io::copy(&mut file, &mut h).map_err(|_| STALE)?;
    Ok(sha256::Hash::from_engine(h))
}

#[derive(Clone)]
pub(super) struct Call {
    pub tool: CliTab,
    pub verb: &'static str,
    path: PathBuf,
    stamp: sha256::Hash,
    pub args: Vec<String>,
    // Only reviewed public card text, or validated BIP380 public keys.
    pub lines: Vec<String>,
    auxiliary: Vec<Zeroizing<Vec<u8>>>,
    pub binary: Zeroizing<Vec<u8>>,
}

impl Drop for Call {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.lines.zeroize();
    }
}
impl Call {
    pub fn new(
        programs: &Programs,
        tool: CliTab,
        verb: &'static str,
        args: &[&str],
    ) -> Check<Self> {
        let p = programs.get(&tool).ok_or(UNKNOWN)?;
        let path = p
            .executable
            .as_ref()
            .filter(|_| p.available(verb))
            .ok_or_else(|| p.notice(tool))?
            .clone();
        let stamp = digest(&path)?;
        if crate::cli_version::probe(path.to_str().ok_or(STALE)?)
            .ok()
            .is_none_or(|v| {
                v.split_whitespace()
                    .take(2)
                    .ne([tool.bin_name(), required(tool)])
            })
        {
            return Err(STALE.into());
        }
        Ok(Self {
            tool,
            verb,
            path,
            stamp,
            args: args.iter().map(|s| s.to_string()).collect(),
            lines: vec![],
            binary: Zeroizing::default(),
            auxiliary: vec![],
        })
    }
    pub fn with_lines(mut self, lines: Vec<String>) -> Check<Self> {
        if lines.is_empty()
            || lines
                .iter()
                .any(|s| s.is_empty() || s.contains(['\0', '\r', '\n']))
        {
            return Err("Check the input lines.".into());
        }
        self.lines = lines;
        Ok(self)
    }
    pub fn file_input(&mut self, flag: &str, data: &str) -> Check<()> {
        if !cfg!(target_os = "linux")
            || data.is_empty()
            || data.len() > LIMIT as usize
            || self.auxiliary.len() >= 32
        {
            return Err("This record needs a supported Linux pipe and a bounded input.".into());
        }
        self.args.extend([
            flag.into(),
            format!("/dev/fd/{}", 70 + self.auxiliary.len()),
        ]);
        self.auxiliary
            .push(Zeroizing::new(format!("{data}\n").into_bytes()));
        Ok(())
    }
    fn invoke(&self, cancel: &AtomicBool) -> Check<Reply> {
        if cancel.load(Ordering::Acquire) {
            return Err("Stopped".into());
        }
        if digest(&self.path)? != self.stamp {
            return Err(STALE.into());
        }
        let mut cmd = Command::new(&self.path);
        crate::runner::die_with_the_window(&mut cmd);
        #[cfg(target_os = "linux")]
        let pipes = {
            use command_fds::{CommandFdExt, FdMapping};
            let mut writers = vec![];
            let mut mappings = vec![];
            for (i, data) in self.auxiliary.iter().enumerate() {
                let (reader, writer) = std::io::pipe().map_err(|_| UNKNOWN)?;
                writers.push((writer, data));
                mappings.push(FdMapping {
                    parent_fd: reader.into(),
                    child_fd: 70 + i as i32,
                });
            }
            if !mappings.is_empty() {
                cmd.fd_mappings(mappings).map_err(|_| UNKNOWN)?;
            }
            writers
        };
        let mut child = cmd
            .arg(self.verb)
            .args(&self.args)
            .stdin(if self.lines.is_empty() && self.binary.is_empty() {
                Stdio::null()
            } else {
                Stdio::piped()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| UNKNOWN)?;
        drop(cmd);
        let start = Instant::now();
        thread::scope(|scope| {
            #[cfg(target_os = "linux")]
            let extra: Vec<_> = pipes
                .into_iter()
                .map(|(mut w, data)| scope.spawn(move || w.write_all(data)))
                .collect();
            let out = child.stdout.take().unwrap();
            let err = child.stderr.take().unwrap();
            let input = child.stdin.take();
            let stdout = scope.spawn(move || capture(out));
            let stderr = scope.spawn(move || capture(err));
            let writer = scope.spawn(move || -> std::io::Result<()> {
                if let Some(mut pipe) = input {
                    pipe.write_all(&self.binary)?;
                    for line in &self.lines {
                        pipe.write_all(line.as_bytes())?;
                        pipe.write_all(b"\n")?
                    }
                }
                Ok(())
            });
            let status = loop {
                let poll = child.try_wait();
                if let Ok(Some(s)) = poll {
                    break s;
                }
                let stop = cancel.load(Ordering::Acquire);
                if stop || poll.is_err() || start.elapsed() > Duration::from_secs(30) {
                    let _ = child.kill();
                    child.wait().map_err(|_| UNKNOWN)?;
                    return Err(if stop { "Stopped" } else { UNKNOWN }.into());
                }
                thread::sleep(Duration::from_millis(8));
            };
            let code = status.code().ok_or(UNKNOWN)?;
            let output = stdout.join().map_err(|_| UNKNOWN)??;
            let notes = stderr.join().map_err(|_| UNKNOWN)??;
            if self.tool == CliTab::Mr && !status.success() {
                let reason = std::str::from_utf8(&notes)
                    .map_err(|_| UNKNOWN)?
                    .lines()
                    .filter(|l| l.starts_with("mr: "))
                    .find_map(remark);
                if let Some(message) = reason {
                    return Err(format!(
                        "Refused · mr {} · status {code} · {message}",
                        self.verb
                    ));
                }
            }
            if self.tool == CliTab::Mr
                && matches!(self.verb, "current" | "member" | "address")
                && !self.args.iter().any(|s| s == "--accept-tip")
                && std::str::from_utf8(&notes)
                    .map_err(|_| UNKNOWN)?
                    .lines()
                    .any(|l| remark(l) == Some(super::papers::TIP))
            {
                return Err(super::papers::TIP.into());
            }
            if self.tool == CliTab::Mr
                && matches!(self.verb, "member" | "address")
                && code == 8
                && std::str::from_utf8(&notes)
                    .map_err(|_| UNKNOWN)?
                    .lines()
                    .any(|l| remark(l) == Some(super::papers::DEADLINE))
            {
                return Err(super::papers::DEADLINE.into());
            }
            // mt looked at the chain and its answer is no: the report says why.
            let answered = self.tool == CliTab::Mt
                && self.verb == "inspect"
                && code == 1
                && !self.args.iter().any(|a| a == "--offline");
            if !status.success() && !answered {
                if self.tool == CliTab::Md && self.verb == "address" && code == 2 {
                    if let Some(s) = super::reading::checks::seating_error(&self.args, &notes) {
                        return Err(format!("Refused · status {code} · {s}"));
                    }
                }
                let mut reasons = vec![];
                if (1..64).contains(&code) {
                    for (mask, text) in [
                        (1, "check differs"),
                        (2, "invalid input"),
                        (4, "verification incomplete"),
                        (8, "refused"),
                        (16, "correction"),
                        (32, "I/O failure"),
                    ] {
                        if code & mask != 0 {
                            reasons.push(text)
                        }
                    }
                } else {
                    reasons.push("no reliable result")
                }
                return Err(format!(
                    "Refused · {} {} · status {code} · {}",
                    self.tool.bin_name(),
                    self.verb,
                    reasons.join(", ")
                ));
            }
            #[cfg(target_os = "linux")]
            for job in extra {
                job.join().map_err(|_| UNKNOWN)?.map_err(|_| UNKNOWN)?;
            }
            writer.join().map_err(|_| UNKNOWN)?.map_err(|_| UNKNOWN)?;
            let diagnostics = std::str::from_utf8(&notes).map_err(|_| UNKNOWN)?;
            let mut remarks: Vec<_> = diagnostics.lines().filter_map(remark).collect();
            remarks.sort();
            remarks.dedup();
            let warning = diagnostics.lines().any(|s| {
                !s.is_empty()
                    && remark(s).is_none_or(|r| r == NO_KEY)
                    && !s.starts_with("note: stdout is watch-only")
                    && s != "note: stdout is a keyless descriptor template (no keys)"
                    && !(s.starts_with("note: the keys make wallet ")
                        && s.contains("key cards name it:"))
                    && !(s.starts_with("note: the key makes wallet ")
                        && s.contains("and the key card names it:"))
                    && !((s.starts_with("note: address 0 (chain 0, index 0) is ")
                        || s.starts_with("note: address 1 (chain 0, index 1) is "))
                        && s.ends_with("compare against your wallet software before trusting."))
                    && !s.starts_with("note: the fingerprints shown are privacy-sensitive")
            });
            let mut warnings: Vec<_> = diagnostics
                .lines()
                .filter(|s| self.tool == CliTab::Mt && remark(s).is_none())
                .filter_map(|s| s.strip_prefix("WARNING: "))
                .map(str::to_owned)
                .collect();
            if self.tool == CliTab::Mr {
                // On success these are public advice lines, separate from the
                // command examples, descriptors and progress also on stderr.
                for line in diagnostics.lines().filter(|s| s.starts_with("warning: ")) {
                    if line.len() > 2048
                        || line.chars().any(char::is_control)
                        || super::papers::private_output(line)
                    {
                        return Err(UNKNOWN.into());
                    }
                    warnings.push(line.to_owned());
                }
            }
            if self.tool == CliTab::Me && self.verb == "sysw" {
                // The released reader prints the comparison digest on stderr.
                let mut lines = diagnostics.lines().filter(|l| l.starts_with("digest:"));
                let line = lines.next().ok_or(UNKNOWN)?;
                if lines.next().is_some() {
                    return Err(UNKNOWN.into());
                }
                return Ok(Reply {
                    output: Zeroizing::new(line.as_bytes().to_vec()),
                    warning,
                    warnings,
                    remarks,
                });
            }
            if self.tool == CliTab::Mt && self.verb == "decode" {
                // mt writes binary-transaction hex to stdout and the JSON report to stderr.
                let j: serde_json::Value = serde_json::from_slice(&notes).map_err(|_| UNKNOWN)?;
                let count = j["warnings"].as_array().ok_or(UNKNOWN)?.len();
                if output.is_empty()
                    || !output
                        .iter()
                        .all(|b| b.is_ascii_hexdigit() || b.is_ascii_whitespace())
                    || j["strings"] != self.lines.len()
                {
                    return Err(UNKNOWN.into());
                }
                return Ok(Reply {
                    output: Zeroizing::new(count.to_string().into_bytes()),
                    warning: false,
                    warnings,
                    remarks: vec![],
                });
            }
            Ok(Reply {
                output,
                warning,
                warnings,
                remarks,
            })
        })
    }
}

fn capture(stream: impl Read) -> Check<Zeroizing<Vec<u8>>> {
    let mut buf = Zeroizing::new(Vec::new());
    stream
        .take(LIMIT + 1)
        .read_to_end(&mut buf)
        .map_err(|_| UNKNOWN)?;
    if buf.len() as u64 > LIMIT {
        return Err(UNKNOWN.into());
    }
    Ok(buf)
}
pub(super) struct Reply {
    pub output: Zeroizing<Vec<u8>>,
    /// A line that this page does not know.
    pub warning: bool,
    /// Public warnings from a successful report, including seat and deadline details.
    pub warnings: Vec<String>,
    pub remarks: Vec<&'static str>,
}
impl Reply {
    pub fn json(&self) -> Check<serde_json::Value> {
        serde_json::from_slice(&self.output).map_err(|_| UNKNOWN.into())
    }
}

#[derive(Clone)]
pub(super) struct Plan {
    pub operation: &'static str,
    pub calls: Vec<Call>,
    pub details: Vec<String>,
}
impl Plan {
    pub fn execute(&self, cancel: &AtomicBool) -> Check<Vec<Reply>> {
        let mut results = vec![];
        for c in &self.calls {
            let reply = c.invoke(cancel)?;
            if c.tool == CliTab::Mk && c.verb == "encode" {
                let groups = super::keys::encoded(&reply.json()?)?;
                results.push(reply);
                for group in groups {
                    let mut check = c.clone();
                    check.verb = "decode";
                    check.args = vec!["--in".into(), "-".into(), "--json".into()];
                    results.push(check.with_lines(group)?.invoke(cancel)?);
                }
            } else {
                results.push(reply)
            }
        }
        Ok(results)
    }
}

struct Work {
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<Check<Vec<Reply>>>>,
}
impl Drop for Work {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[derive(Default)]
pub(super) struct Run {
    plan: Option<Plan>,
    work: Option<Work>,
    pub error: Option<String>,
}
impl Run {
    pub fn busy(&self) -> bool {
        self.work.is_some()
    }
    pub fn reviewing(&self) -> bool {
        self.plan.is_some()
    }
    pub fn review(&mut self, plan: Check<Plan>) {
        if !self.busy() {
            self.error = None;
            match plan {
                Ok(p) => self.plan = Some(p),
                Err(e) => self.error = Some(e),
            }
        }
    }
    pub fn show(&mut self, ui: &mut Ui) -> Option<Vec<Reply>> {
        if let Some(e) = &self.error {
            ui.colored_label(ui.visuals().warn_fg_color, e);
        }
        let plan = self.plan.as_ref()?;
        if let Some(work) = &mut self.work {
            if work.thread.as_ref().unwrap().is_finished() {
                let result = work
                    .thread
                    .take()
                    .unwrap()
                    .join()
                    .unwrap_or_else(|_| Err(UNKNOWN.into()));
                let cancelled = work.stop.load(Ordering::Acquire);
                self.work = None;
                self.plan = None;
                ui.ctx().request_repaint();
                if cancelled {
                    self.error = Some("Stopped".into());
                    return None;
                }
                return match result {
                    Ok(replies) => Some(replies),
                    Err(e) => {
                        self.error = Some(e);
                        None
                    }
                };
            }
            ui.label(format!("Running {}.", plan.operation));
            if work.stop.load(Ordering::Acquire) {
                ui.label("Still running. Do not start another copy.");
            } else if ui.button("Stop").clicked() {
                work.stop.store(true, Ordering::Release)
            }
            ui.ctx().request_repaint_after(Duration::from_millis(500));
            return None;
        }
        ui.heading("What will happen");
        if plan.operation == "node check" {
            ui.label("Separate check · Local node · No broadcast requested");
        } else if plan.calls.iter().any(|c| c.tool == CliTab::Mt) {
            ui.label("Offline · Transaction data concealed · No files written");
        } else {
            ui.label(
                "Public records · Offline · 0 hidden inputs · On screen only · No files written",
            );
        }
        for c in &plan.calls {
            ui.label(format!(
                "{} {} · {}",
                c.tool.bin_name(),
                required(c.tool),
                c.verb
            ));
        }
        for text in &plan.details {
            ui.label(text);
        }
        ui.label(
            "Public keys and addresses can reveal wallet activity. No ownership or balance check.",
        );
        if ui.button(format!("Run {}", plan.operation)).clicked() {
            let stop = Arc::new(AtomicBool::new(false));
            let signal = stop.clone();
            let frozen = plan.clone();
            let context = ui.ctx().clone();
            let t = thread::spawn(move || {
                let outcome = frozen.execute(&signal);
                context.request_repaint();
                outcome
            });
            self.work = Some(Work {
                stop,
                thread: Some(t),
            });
            ui.ctx().request_repaint();
        } else if ui.button("Edit").clicked() || ui.button("Cancel").clicked() {
            self.plan = None;
        }
        None
    }
}

pub(super) fn network(ui: &mut Ui, choice: &mut Option<&'static str>) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Network");
        for (label, key) in [
            ("Mainnet", "mainnet"),
            ("Testnet", "testnet"),
            ("Signet", "signet"),
            ("Regtest", "regtest"),
        ] {
            ui.selectable_value(choice, Some(key), label);
        }
    });
}
