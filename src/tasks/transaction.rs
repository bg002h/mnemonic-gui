//! Bounded, offline transaction work. A node request is always a separate review.
use super::{
    files::{name_ok, Stage},
    public::*,
    reading::{
        checks::{field, parts},
        WRONG_DESK,
    },
    CliTab,
};
use bitcoin::{consensus::deserialize, hex::FromHex, Transaction};
use egui::Ui;
use std::path::Path;
use zeroize::Zeroize;
const PSBT: &str = "This is a PSBT. Inspection only.";
const SCOPE: &str = "No node contacted. Signature acceptance and unspent status unknown.";
const WARNING: &str = "Anyone with these bytes may broadcast the transaction.";
const EXISTS: &str = "File already exists. Choose a new name.";
const REQUIRED: &str = "Required node check failed.";
const BAD: &str = "Check the transaction. Nothing started.";
const SIGN: &str = "Unsigned or incomplete transaction. Inspection only.";
const NODE:&str="This may send the full transaction to the configured node. No broadcast is requested. Confirm the local configuration.";

fn raw(s: &str, signed: bool) -> Check<Transaction> {
    if is_psbt(s) {
        return Err(PSBT.into());
    }
    let bytes = Vec::from_hex(s.trim()).map_err(|_| BAD)?;
    let tx: Transaction = deserialize(&bytes).map_err(|_| BAD)?;
    if tx.input.is_empty() || tx.output.is_empty() {
        return Err(BAD.into());
    }
    if signed
        && tx
            .input
            .iter()
            .any(|i| i.script_sig.is_empty() && i.witness.is_empty())
    {
        return Err(SIGN.into());
    }
    Ok(tx)
}
fn is_psbt(s: &str) -> bool {
    s.trim().starts_with("cHNidP") || s.trim().to_ascii_lowercase().starts_with("70736274ff")
}
fn plates(s: &str) -> Check<Vec<String>> {
    let rows = parts(s);
    if rows.is_empty()
        || rows
            .iter()
            .any(|s| !s.starts_with("mt1") || !s.bytes().all(|c| c.is_ascii_alphanumeric()))
    {
        return Err("Check the plate readings.".into());
    }
    super::reading::valid_transaction(&rows)?;
    Ok(rows)
}
fn inspect_lines(s: &str) -> Check<Vec<String>> {
    let s = s.trim();
    if s.to_ascii_lowercase().starts_with("mt1") {
        return plates(s);
    }
    if !is_psbt(s) {
        raw(s, false)?;
    }
    Ok(vec![s.to_owned()])
}
fn describe(tx: &Transaction) -> Vec<String> {
    let mut result = vec![format!(
        "Transaction ID {} · {} inputs · Lock {}",
        tx.compute_txid(),
        tx.input.len(),
        tx.lock_time.to_consensus_u32()
    )];
    for (i, out) in tx.output.iter().enumerate() {
        result.push(format!(
            "Payment {} · {} sats · Script {}",
            i + 1,
            out.value.to_sat(),
            out.script_pubkey.to_hex_string()
        ));
    }
    result
}
fn inspection(reply: &Reply, psbt: bool) -> Check<Vec<String>> {
    let v = reply.json()?;
    let id = v["txid"]
        .as_str()
        .filter(|s| crate::secrets::is_hex_of(s, &[64]))
        .ok_or(UNKNOWN)?;
    let mut result = vec![];
    if psbt {
        result.push(PSBT.into())
    }
    result.push(format!("Transaction ID {id}"));
    if v["txid_provisional"] == true {
        result.push("Provisional transaction ID".into())
    }
    result.push(
        if v["signed_copy"].is_null()
            || v["warnings"].as_array().is_none_or(|warnings| {
                warnings.iter().any(|w| {
                    w.as_str().is_none_or(|s| {
                        s.contains("no signature")
                            || s.contains("unsigned")
                            || s.contains("incomplete")
                            || s.contains("not finalized")
                    })
                })
            })
        {
            "Signing incomplete or unknown"
        } else {
            "Signed-copy identifier present · Completeness and acceptance unchecked"
        }
        .into(),
    );
    result.push("Network unchecked. Offline display may use mainnet spelling.".into());
    for (i, out) in v["outputs"]
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or(UNKNOWN)?
        .iter()
        .enumerate()
    {
        let to = out["to"]
            .as_str()
            .filter(|s| {
                s.parse::<bitcoin::Address<bitcoin::address::NetworkUnchecked>>()
                    .is_ok()
            })
            .unwrap_or("Unclassified script");
        result.push(format!(
            "Payment {} · {to} · {} sats",
            i + 1,
            out["sats"].as_u64().ok_or(UNKNOWN)?
        ));
    }
    result.push(
        v["fee"]
            .as_u64()
            .map_or_else(|| "Fee unknown".into(), |n| format!("Fee {n} sats")),
    );
    let lock = &v["locktime"];
    result.push(format!(
        "Lock · height {} · median time {} · {} relative locks",
        lock["height"]
            .as_u64()
            .map_or("none".into(), |n| n.to_string()),
        lock["mtp"]
            .as_u64()
            .map_or("none".into(), |n| n.to_string()),
        lock["relative"].as_array().map_or(0, Vec::len)
    ));
    let warnings = v["warnings"].as_array().map_or(0, Vec::len);
    result.push(format!(
        "{warnings} program warnings · No spendability claim."
    ));
    Ok(result)
}

#[derive(Default)]
pub(super) struct Transfer {
    #[cfg(feature = "test-hooks")]
    pub test_node: Option<std::path::PathBuf>,
    encoded: Option<zeroize::Zeroizing<String>>,
    pub run: Run,
    source: String,
    expected: String,
    parents: String,
    readback: String,
    qr: Option<bool>,
    result: Vec<String>,
    closed: bool,
    node: bool,
    required: Option<bool>,
    owned: Option<bool>,
    node_result: Option<String>,
    node_running: bool,
    #[cfg(not(feature = "test-hooks"))]
    cli: String,
    save: bool,
    folder: String,
    name: String,
    saved: bool,
}
impl Drop for Transfer {
    fn drop(&mut self) {
        self.source.zeroize();
        self.parents.zeroize();
        self.readback.zeroize();
        self.result.zeroize();
    }
}
impl Transfer {
    fn plan(&self, p: &Programs, id: &str) -> Check<Plan> {
        let mut details =
            vec!["Transaction data stays concealed · No broadcast · Network unchecked".into()];
        let mut calls = vec![];
        let operation = match id {
            "transaction/1" => {
                let input = inspect_lines(&self.source)?;
                details.push(if is_psbt(&self.source) {
                    PSBT.into()
                } else {
                    format!("Offline inspection · {} input records", input.len())
                });
                calls.push(
                    Call::new(p, CliTab::Mt, "inspect", &["--offline", "--json"])?
                        .with_lines(input)?,
                );
                "inspection"
            }
            "transaction/2" => {
                let tx = raw(&self.source, true)?;
                details.extend(describe(&tx));
                let qr = self.qr.ok_or("Choose Text or QR.")?;
                let mut c = Call::new(p, CliTab::Mt, "encode", &["--offline"])?
                    .with_lines(vec![self.source.trim().into()])?;
                if qr {
                    c.args.push("--qr".into())
                }
                details.push(
                    if qr {
                        "QR · transaction record"
                    } else {
                        "Text · mt1 parts"
                    }
                    .into(),
                );
                for parent in self.parents.lines() {
                    let parent_tx = raw(parent, false)?;
                    details.push(format!("Parent {}", parent_tx.compute_txid()));
                    c.file_input("--parent", parent.trim())?;
                }
                if self.expected.trim().is_empty() {
                    details.push("Intended payments unchecked.".into())
                } else {
                    let amounts = self
                        .expected
                        .split_whitespace()
                        .map(str::parse::<u64>)
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|_| "Enter one amount in sats per payment.")?;
                    if amounts
                        .iter()
                        .copied()
                        .ne(tx.output.iter().map(|o| o.value.to_sat()))
                    {
                        return Err("Payments differ. Check order and amounts.".into());
                    }
                    details.push(
                        "Payment amounts agree in order. Check every destination independently."
                            .into(),
                    );
                }
                calls.push(c);
                "encoding"
            }
            _ => {
                let tx = raw(&self.source, true)?;
                details.extend(describe(&tx));
                let rows = plates(&self.readback)?;
                details.push(format!(
                    "{} fresh parts · Compare full transaction bytes and signing data.",
                    rows.len()
                ));
                // verify alone can report equality for a plate with an incomplete satisfaction.
                // Require the released encoder's backup checks before comparing or exporting.
                calls.push(
                    Call::new(p, CliTab::Mt, "encode", &["--offline"])?
                        .with_lines(vec![self.source.trim().into()])?,
                );
                let mut c = Call::new(p, CliTab::Mt, "verify", &["--offline"])?.with_lines(rows)?;
                c.file_input("--transaction", self.source.trim())?;
                calls.push(c);
                "comparison"
            }
        };
        Ok(Plan {
            operation,
            calls,
            details,
        })
    }
    fn result(&self, id: &str, r: &Reply) -> Check<Vec<String>> {
        let mut lines = match id {
            "transaction/1" => inspection(r, is_psbt(&self.source))?,
            "transaction/2" => {
                let text = std::str::from_utf8(&r.output).map_err(|_| UNKNOWN)?.trim();
                if self.qr == Some(true) {
                    if text.strip_prefix("tx:")
                        != Some(self.source.trim().to_ascii_lowercase().as_str())
                    {
                        return Err(UNKNOWN.into());
                    }
                    vec!["QR · Transaction record prepared. Keep concealed until reviewed.".into()]
                } else {
                    let rows = plates(text)?;
                    if mt_codec::decode(&rows).map_err(|_| UNKNOWN)?.bytes
                        != Vec::from_hex(self.source.trim()).map_err(|_| BAD)?
                    {
                        return Err(UNKNOWN.into());
                    }
                    vec![format!(
                        "Text · {} ordered mt1 parts prepared. Keep concealed until reviewed.",
                        rows.len()
                    )]
                }
            }
            _ => {
                let a = raw(&self.source, true)?;
                let decoded = mt_codec::decode(&plates(&self.readback)?).map_err(|_| UNKNOWN)?;
                if decoded.bytes != Vec::from_hex(self.source.trim()).map_err(|_| BAD)? {
                    return Err("Transaction bytes differ.".into());
                }
                vec![
                    "Transaction bytes · Matches".into(),
                    format!("Transaction ID · Matches · {}", a.compute_txid()),
                    format!("Signing data · Matches · {}", a.compute_wtxid()),
                ]
            }
        };
        lines.push(SCOPE.into());
        Ok(lines)
    }
    fn node_plan(&self, p: &Programs) -> Check<Plan> {
        if self.owned != Some(true) || self.required.is_none() || self.result.is_empty() {
            return Err("Review the offline result and confirm the node first.".into());
        }

        let mut c = Call::new(p, CliTab::Mt, "inspect", &["--json"])?
            .with_lines(inspect_lines(&self.source)?)?;
        #[cfg(feature = "test-hooks")]
        {
            let stub = self
                .test_node
                .as_deref()
                .and_then(Path::to_str)
                .ok_or("No test stand-in.")?;
            c.args.extend(["--bitcoin-cli".into(), stub.into()]);
        }
        #[cfg(not(feature = "test-hooks"))]
        if self.required == Some(true) {
            if !Path::new(&self.cli).is_absolute() {
                return Err("Choose the full path to bitcoin-cli.".into());
            }
            c.args.extend(["--bitcoin-cli".into(), self.cli.clone()]);
        }
        let target = c
            .args
            .windows(2)
            .find(|w| w[0] == "--bitcoin-cli")
            .map_or("Program discovery", |w| w[1].as_str())
            .to_string();
        Ok(Plan {
            operation: "node check",
            calls: vec![c],
            details: vec![
                NODE.into(),
                format!("Node client · {target}"),
                format!(
                    "Transaction ID · {}",
                    raw(&self.source, true)?.compute_txid()
                ),
                "You confirmed ownership of the node this computer is set up to use.".into(),
                if self.required == Some(true) {
                    "Required check"
                } else {
                    "Optional check"
                }
                .into(),
            ],
        })
    }
    fn node_observation(&self, reply: &Reply) -> String {
        let failure = if self.required == Some(true) {
            REQUIRED
        } else {
            "Node check skipped."
        };
        let (Ok(j), Ok(tx)) = (reply.json(), raw(&self.source, true)) else {
            return failure.into();
        };
        if j["txid"] != tx.compute_txid().to_string() {
            return "Transaction ID differs. Stop before using it.".into();
        }
        let Some(inputs) = j["inputs"].as_array().filter(|a| a.len() == tx.input.len()) else {
            return failure.into();
        };
        let checked = inputs.iter().filter(|i| i["verified"] == true).count();
        let count = inputs.len();
        let scope=format!("The node this computer is set up to use · Verified input amounts {checked} of {count} · No broadcast requested. Signature acceptance unchecked.");
        if checked == count {
            scope
        } else {
            format!("{failure} {scope}")
        }
    }
    fn node_page(&mut self, ui: &mut Ui, p: &Programs) {
        ui.label(NODE);
        if ui.button("Offline").clicked() {
            self.node = false;
            self.owned = None;
            self.required = None;
            return;
        }
        ui.label("Is that node your own?");
        ui.selectable_value(&mut self.owned, Some(true), "Yes, it is mine");
        if ui.button("No or not sure").clicked() {
            self.node = false;
            self.owned = None;
            self.required = None;
            return;
        }
        ui.selectable_value(&mut self.required, Some(false), "Try local node");
        ui.selectable_value(&mut self.required, Some(true), "Require local node");
        #[cfg(not(feature = "test-hooks"))]
        if self.required == Some(true) && field(ui, "Bitcoin CLI path", &mut self.cli, false) {
            self.closed = true;
            return;
        }
        if self.owned != Some(true) || self.required.is_none() {
            return;
        }
        if ui.button("Review node check").clicked() {
            let plan = self.node_plan(p);
            self.node_running = plan.is_ok();
            self.run.review(plan);
        }
    }
    fn export(&mut self, ui: &mut Ui, id: &str) {
        ui.label(WARNING);
        if self.saved {
            return;
        }
        if !self.save {
            if ui.button("Keep concealed").clicked() {
                self.save = false
            }
            if ui.button("Review byte export").clicked() {
                self.save = true
            }
            return;
        }
        if field(ui, "Destination folder", &mut self.folder, false)
            | field(ui, "Name", &mut self.name, false)
        {
            self.closed = true;
            return;
        }
        let dest = Path::new(&self.folder).join(&self.name);
        let file = if id == "transaction/2" {
            "plates.txt"
        } else {
            "transaction.hex"
        };
        ui.label(format!(
            "One file · Owner only · 0600 · {}",
            dest.join(file).display()
        ));
        if dest.symlink_metadata().is_ok() {
            ui.label(EXISTS);
        } else if name_ok(&self.name)
            && Path::new(&self.folder).is_absolute()
            && ui.button("Save").clicked()
        {
            let result = (|| -> Check<()> {
                let data = if id == "transaction/2" {
                    self.encoded.as_ref().ok_or(UNKNOWN)?.to_string()
                } else {
                    format!("{}\n", self.source.trim())
                };
                let mut stage = Stage::start(
                    Path::new(&self.folder),
                    &self.name,
                    vec![(file.into(), data)],
                )?;
                while !stage.advance(
                    #[cfg(feature = "test-hooks")]
                    false,
                )? {}
                Ok(())
            })();
            match result {
                Ok(()) => {
                    self.saved = true;
                    self.result.push("Saved".into())
                }
                Err(e) => {
                    self.saved = e.starts_with("Saving interrupted.");
                    self.run.error = Some(e)
                }
            }
        }
        if ui.button("Cancel").clicked() {
            self.save = false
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
            let busy = self.run.busy();
            let replies = self.run.show(ui);
            if self.node_running {
                if !self.run.reviewing() {
                    if let Some(v) = replies {
                        self.node_result = Some(self.node_observation(&v[0]));
                    } else if busy {
                        self.node_result = Some(
                            if self.required == Some(true) {
                                REQUIRED
                            } else {
                                "Node check skipped."
                            }
                            .into(),
                        );
                    }
                    self.node = false;
                    self.node_running = false;
                    self.owned = None;
                    self.required = None;
                }
            } else if let Some(v) = replies {
                match self.result(id, v.last().expect("one reply per transaction call")) {
                    Ok(lines) => {
                        if id == "transaction/2" {
                            self.encoded = std::str::from_utf8(&v[0].output)
                                .ok()
                                .map(|s| zeroize::Zeroizing::new(s.to_string()));
                        }
                        self.result = lines;
                        for message in v.iter().flat_map(|reply| &reply.remarks) {
                            if !message.is_empty() && !self.result.iter().any(|l| l == message) {
                                self.result.push(message.to_string())
                            }
                        }
                    }
                    Err(e) => self.run.error = Some(e),
                }
            }
            return false;
        }
        if !self.result.is_empty() {
            ui.heading("Completed with warnings");
            ui.label("Offline result · Program status 0");
            for text in &self.result {
                ui.label(text);
            }
            if let Some(s) = &self.node_result {
                ui.label("Separate node result");
                if s != REQUIRED && s.starts_with(REQUIRED) {
                    ui.label(REQUIRED);
                }
                ui.label(s);
            }
            if id == "transaction/3" {
                if self.node {
                    self.node_page(ui, p)
                } else if ui.button("Check with a local node").clicked() {
                    self.node = true;
                    self.node_result = None;
                    self.run.error = None;
                }
            }
            if matches!(id, "transaction/4" | "transaction/2") {
                self.export(ui, id)
            }
            if !self.run.reviewing() {
                self.run.show(ui);
            }
            if ui.button("Edit").clicked() {
                self.result.zeroize();
                self.encoded = None;
                self.node = false;
                self.node_result = None;
                self.owned = None;
                self.required = None;
                self.save = false;
                self.saved = false;
                self.run = Run::default()
            }
            return ui.button("Finish").clicked();
        }
        let (label, button) = match id {
            "transaction/1" => ("Transaction or PSBT", "Inspect offline"),
            "transaction/2" => ("Signed bytes", "Prepare records"),
            _ => ("Original transaction", "Compare offline"),
        };
        ui.label(
            "Use only public test records on this screen. Transaction bytes can reveal a payment.",
        );
        let mut stop = super::reading::checks::concealed(ui, label, &mut self.source);
        if is_psbt(&self.source) {
            ui.label(PSBT);
        }
        if id == "transaction/2" {
            ui.label("Text plates use mt1. QR plates need a transaction record.");
            stop |= super::reading::checks::concealed(ui, "Parent transactions", &mut self.parents);
            ui.label("Enter amounts in sats in payment order.");
            stop |= field(ui, "Intended payments", &mut self.expected, true);
            ui.selectable_value(&mut self.qr, Some(false), "Text");
            ui.selectable_value(&mut self.qr, Some(true), "QR");
        } else if id != "transaction/1" {
            stop |= super::reading::checks::concealed(ui, "Plate readings", &mut self.readback);
        }
        if stop {
            *self = Self::default();
            self.closed = true;
            return false;
        }
        if ui.button(button).clicked() {
            self.run.review(self.plan(p, id))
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
    const TX: &str = include_str!("../../tests/fixtures/tasks/parent.hex");
    #[test]
    #[ignore = "requires released MT_BIN"]
    fn transfer_round_trip() {
        let p = [(
            CliTab::Mt,
            super::super::program::Program {
                executable: Some(std::env::var_os("MT_BIN").unwrap().into()),
                ..Default::default()
            },
        )]
        .into_iter()
        .collect();
        let mut page = Transfer::default();
        let exercise = |page: &Transfer, id: &str| {
            let plan = page.plan(&p, id).unwrap();
            assert!(plan
                .calls
                .iter()
                .all(|c| c.args.iter().any(|v| v == "--offline")
                    && !c.args.iter().any(|v| v.contains(TX.trim()))));
            let v = plan.execute(&AtomicBool::new(false)).unwrap();
            let lines = page.result(id, v.last().unwrap()).unwrap();
            assert!(lines.iter().any(|l| l == SCOPE));
            (lines, String::from_utf8(v[0].output.to_vec()).unwrap())
        };
        page.source = include_str!("../../tests/fixtures/tasks/inspection.psbt").into();
        assert!(exercise(&page, "transaction/1").0.iter().any(|l| l == PSBT));
        assert!(page.plan(&p, "transaction/2").is_err());
        page.source = include_str!("../../tests/fixtures/tasks/incomplete.hex").into();
        assert!(raw(&page.source, true).is_err());
        assert!(exercise(&page, "transaction/1")
            .0
            .iter()
            .any(|l| l == "Signing incomplete or unknown"));
        page.source = TX.into();
        page.qr = Some(true);
        exercise(&page, "transaction/2");
        page.qr = Some(false);
        page.readback = exercise(&page, "transaction/2").1;
        page.result = exercise(&page, "transaction/3").0;
        #[cfg(all(feature = "test-hooks", target_os = "linux"))]
        {
            use std::os::unix::fs::PermissionsExt;
            let temp = tempfile::tempdir().unwrap();
            let stub = temp.path().join("stand-in");
            let log = temp.path().join("calls");
            std::fs::write(
                &stub,
                format!("#!/bin/sh\necho called >> '{}'\nexit 1\n", log.display()),
            )
            .unwrap();
            std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o700)).unwrap();
            page.test_node = Some(stub);
            page.result = exercise(&page, "transaction/3").0;
            assert!(!log.exists());
            assert!(page.node_plan(&p).is_err());
            page.owned = Some(true);
            page.required = Some(true);
            let failed = page.node_plan(&p).unwrap().execute(&AtomicBool::new(false));
            assert!(failed.is_err() && log.exists());
            assert!(page.result.iter().any(|l| l == SCOPE));
        }
        page.source = page.readback.clone();
        exercise(&page, "transaction/1");
    }
}
