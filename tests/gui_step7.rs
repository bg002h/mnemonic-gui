//! Public Signet transaction examples in the task window. Run the ignored rows
//! with the released MT_BIN and ME_BIN. No node: a stand-in program answers.
#![cfg(all(feature = "gui", target_os = "linux"))]
mod task_window;
use bitcoin::{
    consensus::{deserialize, serialize},
    hex::{DisplayHex, FromHex},
    psbt::Psbt,
    Amount, ScriptBuf, Sequence, Transaction, TxOut, Witness,
};
use std::{
    os::unix::fs::{symlink, PermissionsExt},
    path::{Path, PathBuf},
};
use task_window::*;

const PARENT: &str = include_str!("fixtures/tasks/parent.hex");
/// Input 0 spends the pay-to-anchor output of PARENT and needs no signature.
const ANCHOR: &str = include_str!("fixtures/tasks/incomplete.hex");
const TASK: &str = "Check a transaction before storing it";
const RECEIVED: &str = "What did I receive?";
const PLATE: &str = "What do I want on the plate?";
const SAME: &str = "Did I read the same transaction back?";
const EXPOSE: &str = "Should I expose the final bytes?";
const WRONG: &str = "This looks private.";

fn parse(text: &str) -> Transaction {
    deserialize(&Vec::<u8>::from_hex(text.trim()).unwrap()).unwrap()
}
fn text(tx: &Transaction) -> String {
    serialize(tx).to_lower_hex_string()
}
fn changed(f: impl FnOnce(&mut Transaction)) -> String {
    let mut tx = parse(PARENT);
    f(&mut tx);
    text(&tx)
}
fn lock(n: u32) -> String {
    changed(|tx| tx.lock_time = bitcoin::absolute::LockTime::from_consensus(n))
}
/// A finished PSBT whose wallet claims that its coin holds 5000001000 sats.
fn finished() -> String {
    let mut tx = parse(PARENT);
    let witness = std::mem::replace(&mut tx.input[0].witness, Witness::new());
    let key = bitcoin::PublicKey::from_slice(witness.nth(1).unwrap()).unwrap();
    let mut psbt = Psbt::from_unsigned_tx(tx).unwrap();
    psbt.inputs[0].witness_utxo = Some(TxOut {
        value: Amount::from_sat(5_000_001_000),
        script_pubkey: ScriptBuf::new_p2wpkh(&key.wpubkey_hash().unwrap()),
    });
    psbt.inputs[0].final_script_witness = Some(witness);
    psbt.to_string()
}
/// One of the two signatures that a 2-of-3 input needs.
fn partly_signed() -> String {
    changed(|tx| {
        let (signature, key) = {
            let w = &tx.input[0].witness;
            (w.nth(0).unwrap().to_vec(), w.nth(1).unwrap().to_vec())
        };
        let mut script = vec![0x52];
        for _ in 0..3 {
            script.push(0x21);
            script.extend(&key);
        }
        script.extend([0x53, 0xae]);
        tx.input[0].witness = Witness::from_slice(&[vec![], signature, script]);
    })
}
fn inspect(source: &str) -> Window {
    let mut h = open(TASK, RECEIVED, None);
    fill(&mut h, "Transaction or PSBT", source);
    click(&mut h, "Inspect offline");
    run(&mut h, "inspection");
    h
}
fn prepare(source: &str, parents: &str, kind: &str) -> Window {
    let mut h = open(TASK, PLATE, None);
    fill(&mut h, "Signed bytes", source);
    if !parents.is_empty() {
        fill(&mut h, "Parent transactions", parents);
    }
    click(&mut h, kind);
    click(&mut h, "Prepare records");
    h
}
fn plates(source: &str) -> String {
    let bytes = Vec::<u8>::from_hex(source.trim()).unwrap();
    let out = std::process::Command::new(std::env::var_os("MT_BIN").unwrap())
        .args(["encode", "--offline"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .and_then(|mut c| {
            use std::io::Write;
            writeln!(c.stdin.take().unwrap(), "{}", bytes.to_lower_hex_string())?;
            c.wait_with_output()
        })
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}
fn compare(source: &str, readings: &str, question: &str, node: Option<PathBuf>) -> Window {
    let mut h = open(TASK, question, node);
    fill(&mut h, "Original transaction", source);
    fill(&mut h, "Plate readings", readings);
    click(&mut h, "Compare offline");
    h
}

#[test]
#[ignore = "requires released MT_BIN"]
fn every_time_lock_is_named() {
    for (source, said) in [
        (lock(3_000_000), "Lock · Only after block 3000000"),
        (
            lock(1_893_456_000),
            "Lock · Only after 2030-01-01 00:00 UTC",
        ),
        (
            changed(|tx| tx.input[0].sequence = Sequence::from_height(144)),
            "Lock · Input 1 waits 144 blocks after its coin confirms",
        ),
        (
            changed(|tx| tx.input[0].sequence = Sequence::from_512_second_intervals(2)),
            "Lock · Input 1 waits 1024 seconds after its coin confirms",
        ),
        (PARENT.to_owned(), "Lock · None"),
        (
            changed(|tx| {
                tx.lock_time = bitcoin::absolute::LockTime::from_consensus(3_000_000);
                tx.input[0].sequence = Sequence::MAX;
            }),
            "Lock · None",
        ),
    ] {
        let h = inspect(&source);
        require(&h, said);
        absent(&h, "height none");
        // The same words stand on the review page before a plate is prepared.
        require(&prepare(&source, "", "Text"), said);
    }
}

#[test]
#[ignore = "requires released MT_BIN"]
fn a_known_fee_is_shown_with_its_source() {
    let h = inspect(&finished());
    require(
        &h,
        "Fee 1000 sats · Claimed by the supplied data, not proven",
    );
    require(&h, "This is a PSBT. Inspection only.");
    require(&inspect(PARENT), "Fee unknown");
}

#[test]
#[ignore = "requires released MT_BIN"]
fn program_warnings_reach_the_person() {
    let burnt = changed(|tx| {
        tx.output[1].value = Amount::from_sat(100_000);
        tx.output[1].script_pubkey = ScriptBuf::from_bytes(vec![0x6a, 0x01, 0x41]);
    });
    let said = "output 1 puts 0.00100000 BTC into an OP_RETURN: nobody can ever spend it.";
    let counted =
        "The program counts from 0. Its input 0 is Input 1 here, and its output 0 is Payment 1.";
    let h = inspect(&burnt);
    require(&h, said);
    require(&h, counted);
    let mut h = prepare(&burnt, "", "Text");
    run(&mut h, "encoding");
    require(&h, said);
    require(&h, counted);

    let idle = changed(|tx| {
        tx.lock_time = bitcoin::absolute::LockTime::from_consensus(3_000_000);
        tx.input[0].sequence = Sequence::MAX;
    });
    let mut h = prepare(&idle, "", "Text");
    require(
        &h,
        "Lock · None · The number for block 3000000 has no effect.",
    );
    run(&mut h, "encoding");
    require(
        &h,
        "the time lock does NOT work: nLockTime 3000000 is ignored.",
    );
    require(&h, "Fee unknown");

    let h = inspect(&partly_signed());
    require(&h, "Signing incomplete or unknown");
    absent(&h, "Signed-copy identifier present");
}

#[test]
#[ignore = "requires released MT_BIN"]
fn a_pay_to_anchor_input_needs_its_parent_not_a_signature() {
    let refusal = "Unsigned or incomplete transaction. Inspection only.";
    require(&prepare(ANCHOR, "", "Text"), refusal);
    // A parent that does not make the coin proves nothing.
    let stranger = changed(|tx| tx.version = bitcoin::transaction::Version::TWO);
    require(&prepare(ANCHOR, &stranger, "Text"), refusal);
    // An empty input whose parent output is no anchor stays unsigned.
    let bare = changed(|tx| tx.input[0].witness = Witness::new());
    require(&prepare(&bare, PARENT, "Text"), refusal);

    let mut h = prepare(ANCHOR, PARENT, "Text");
    require(&h, "Input 1 · Pay-to-anchor coin. It needs no signature.");
    run(&mut h, "encoding");
    require(&h, "ordered mt1 parts prepared");

    let rows = mt_rows(ANCHOR, PARENT);
    for question in [SAME, EXPOSE] {
        let mut h = open(TASK, question, None);
        fill(&mut h, "Original transaction", ANCHOR);
        fill(&mut h, "Parent transactions", PARENT);
        fill(&mut h, "Plate readings", &rows);
        click(&mut h, "Compare offline");
        run(&mut h, "comparison");
        require(&h, "Transaction bytes · Matches");
    }
}
/// The plates of a transaction that the encoder takes only with its parent.
fn mt_rows(source: &str, parent: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("parent.hex");
    std::fs::write(&file, parent).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    let out = std::process::Command::new(std::env::var_os("MT_BIN").unwrap())
        .args(["encode", "--offline", "--parent"])
        .arg(&file)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .and_then(|mut c| {
            use std::io::Write;
            writeln!(c.stdin.take().unwrap(), "{}", source.trim())?;
            c.wait_with_output()
        })
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
#[ignore = "requires released MT_BIN"]
fn a_scanned_qr_plate_can_be_read_back() {
    let scanned = format!("tx:{}", PARENT.trim());
    for reading in [
        scanned.clone(),
        PARENT.to_owned(),
        scanned.to_ascii_uppercase(),
        plates(PARENT),
        plates(PARENT).to_ascii_uppercase(),
    ] {
        let mut h = compare(PARENT, &reading, SAME, None);
        run(&mut h, "comparison");
        require(&h, "Transaction bytes · Matches");
    }
    let mut h = compare(PARENT, &format!("tx:{}", lock(5)), SAME, None);
    run(&mut h, "comparison");
    require(&h, "Transaction bytes differ.");
    absent(&h, "Matches");
    // A capture of the plate is also something a person may have received.
    require(
        &inspect(&scanned),
        &parse(PARENT).compute_txid().to_string(),
    );
}

#[test]
#[ignore = "requires released MT_BIN"]
fn an_ordinary_large_transaction_fits() {
    // Sixty ordinary inputs, 9 kB. A wallet makes this when it gathers small coins.
    let large = changed(|tx| {
        let one = tx.input[0].clone();
        tx.input = (0..60)
            .map(|n| {
                let mut i = one.clone();
                i.previous_output.vout = n;
                i
            })
            .collect();
    });
    assert!(large.len() > 8192 * 2);
    require(&inspect(&large), &parse(&large).compute_txid().to_string());
}

#[test]
fn a_refused_paste_says_why_until_something_is_entered() {
    let why = "That is too long. Enter at most 256 KiB.";
    let mut h = open(TASK, RECEIVED, None);
    fill(&mut h, "Transaction or PSBT", &"ab".repeat(140_000));
    require(&h, why);
    fill(&mut h, "Transaction or PSBT", "ab");
    absent(&h, why);
    fill(&mut h, "Transaction or PSBT", &"ab".repeat(140_000));
    require(&h, why);
}

/// A stand-in for bitcoin-cli. It writes down what it is asked.
struct Node {
    dir: tempfile::TempDir,
}
impl Node {
    fn new(coin: &str, own: &str, parent: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let tx = parse(PARENT);
        let log = dir.path().join("calls");
        let script = format!(
            "#!/bin/sh\nread -r verb; read -r first; rest=$(cat)\necho \"$* $verb $first $rest\" >> '{}'\ncase \"$verb\" in\n\
             getblockcount) echo 900000 ;;\n\
             getblockchaininfo) echo '{{\"chain\":\"regtest\",\"mediantime\":1700000000}}' ;;\n\
             getnetworkinfo) echo '{{\"version\":320100}}' ;;\n\
             getindexinfo) echo '{{\"txindex\":{{\"synced\":true,\"best_block_height\":900000}}}}' ;;\n\
             signrawtransactionwithkey) echo \"{{\\\"hex\\\":\\\"$first\\\",\\\"complete\\\":true}}\" ;;\n\
             gettxout) {coin} ;;\n\
             getrawtransaction) case \"$first\" in {}) {own} ;; *) {parent} ;; esac ;;\n\
             *) exit 1 ;;\nesac\n",
            log.display(),
            tx.compute_txid(),
        );
        let program = dir.path().join("stand-in");
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        Self { dir }
    }
    fn program(&self) -> PathBuf {
        self.dir.path().join("stand-in")
    }
    fn calls(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("calls")).unwrap_or_default()
    }
}
fn ask(node: &Node, how: &str) -> Window {
    let mut h = compare(PARENT, &plates(PARENT), SAME, Some(node.program()));
    run(&mut h, "comparison");
    require(&h, "Transaction bytes · Matches");
    assert_eq!(node.calls(), "", "the node was asked before the choice");
    click(&mut h, "Check with a local node");
    click(&mut h, "Yes, it is mine");
    click(&mut h, how);
    click(&mut h, "Review node check");
    require(
        &h,
        "This may send the full transaction to the configured node.",
    );
    assert_eq!(node.calls(), "", "the node was asked before the review");
    run(&mut h, "node check");
    assert!(node.calls().contains("getblockcount"));
    assert!(!node.calls().contains("send"), "{}", node.calls());
    // The offline result stays, whatever the node says.
    require(&h, "Transaction bytes · Matches");
    require(&h, "Separate node result");
    h
}

#[test]
#[ignore = "requires released MT_BIN"]
fn the_node_answer_is_told() {
    let value = "echo '{\"value\":50.00001000,\"scriptPubKey\":{\"hex\":\"001473ff93c90eade0c71d8a225933cf1a7e55be6aca\"}}'";
    let buried = "echo '{\"confirmations\":7}'";
    for how in ["Try local node", "Require local node"] {
        for (node, said) in [
            (
                Node::new("echo", "exit 5", buried),
                "Spent. Another transaction used an input, so this one can never be sent.",
            ),
            (
                Node::new("echo", buried, buried),
                "Already confirmed. This transaction is in a block.",
            ),
            (
                Node::new("echo", "exit 5", "exit 5"),
                "Not ready. An input spends a coin that is not in a block yet.",
            ),
            (
                Node::new(value, "exit 5", buried),
                "Every input is unspent in the blocks that the node has.",
            ),
        ] {
            let h = ask(&node, how);
            require(&h, said);
            absent(&h, "Node check skipped.");
            absent(&h, "Required node check failed.");
        }
        // This coin belongs to another key, so the signature cannot fit it.
        let h = ask(&Node::new(value, "exit 5", buried), how);
        require(
            &h,
            "input 0 is not fully signed, or its signatures do not fit",
        );
        require(&h, "Fee 1000 sats · Input amounts checked");
        let h = ask(&Node::new("exit 1", "exit 1", "exit 1"), how);
        require(
            &h,
            if how.starts_with("Try") {
                "Node check skipped."
            } else {
                "Required node check failed."
            },
        );
        absent(&h, "Every input is unspent");
    }
}

#[test]
#[ignore = "requires released MT_BIN"]
fn nothing_but_the_reviewed_choice_asks_a_node() {
    let node = Node::new("echo", "exit 5", "exit 5");
    let mut h = compare(PARENT, &plates(PARENT), SAME, Some(node.program()));
    run(&mut h, "comparison");
    for leave in ["Offline", "No or not sure"] {
        click(&mut h, "Check with a local node");
        click(&mut h, leave);
        require(&h, "Check with a local node");
    }
    click(&mut h, "Check with a local node");
    click(&mut h, "Yes, it is mine");
    click(&mut h, "Require local node");
    click(&mut h, "Review node check");
    click(&mut h, "Cancel");
    // A cancelled review keeps neither answer.
    click(&mut h, "Check with a local node");
    absent(&h, "Review node check");
    click(&mut h, "Edit");
    click(&mut h, "Compare offline");
    run(&mut h, "comparison");
    absent(&h, "Separate node result");
    assert_eq!(node.calls(), "");
}

#[test]
#[ignore = "requires released MT_BIN"]
fn private_text_closes_every_field() {
    const SEED: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    for (question, fields) in [
        (RECEIVED, &["Transaction or PSBT"][..]),
        (
            PLATE,
            &["Signed bytes", "Parent transactions", "Intended payments"][..],
        ),
        (
            SAME,
            &[
                "Original transaction",
                "Parent transactions",
                "Plate readings",
            ][..],
        ),
        (
            EXPOSE,
            &[
                "Original transaction",
                "Parent transactions",
                "Plate readings",
            ][..],
        ),
    ] {
        for name in fields {
            let mut h = open(TASK, question, None);
            fill(&mut h, name, SEED);
            require(&h, WRONG);
            absent(&h, "abandon");
        }
    }
    for name in ["Destination folder", "Name"] {
        let mut h = compare(PARENT, &plates(PARENT), EXPOSE, None);
        run(&mut h, "comparison");
        click(&mut h, "Review byte export");
        fill(&mut h, name, SEED);
        require(&h, WRONG);
        absent(&h, "abandon");
    }
}

fn mode(p: &Path) -> u32 {
    std::fs::symlink_metadata(p).unwrap().permissions().mode() & 0o777
}
#[test]
#[ignore = "requires released MT_BIN"]
fn bytes_leave_only_by_the_reviewed_export() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = compare(PARENT, &plates(PARENT), EXPOSE, None);
    absent(&h, PARENT.trim());
    run(&mut h, "comparison");
    absent(&h, PARENT.trim());
    require(&h, "Anyone with these bytes may broadcast the transaction.");
    click(&mut h, "Review byte export");
    fill(&mut h, "Destination folder", dir.path().to_str().unwrap());
    fill(&mut h, "Name", "taken");
    symlink("/nonexistent", dir.path().join("taken")).unwrap();
    h.run();
    require(&h, "File already exists. Choose a new name.");
    fill(&mut h, "Name", "final");
    assert!(!dir.path().join("final").exists());
    click(&mut h, "Save");
    require(&h, "Saved");
    let out = dir.path().join("final");
    assert_eq!(
        (mode(&out), mode(&out.join("transaction.hex"))),
        (0o700, 0o600)
    );
    assert_eq!(
        std::fs::read_to_string(out.join("transaction.hex")).unwrap(),
        PARENT
    );
    // Only the saved folder and the other name are there: nothing is left over.
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
}
