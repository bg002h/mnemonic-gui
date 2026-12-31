//! The one-click wallet: one run from the seed file to the checked card
//! strings and two wallet files (design/SPEC_gui_one_click_wallet.md §4, §5).
//! egui-free.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};
use zeroize::Zeroizing;

use crate::form::channels::RunPlan;
use crate::runner::{self, RunResult};
use crate::seed_place::{SeedPlace, SeedStatus};

pub const SEED_FILE: &str = "/run/seed/seed.txt";
pub const CORE_FILE: &str = "one-click-wallet-bitcoin-core.json";
pub const SPARROW_FILE: &str = "one-click-wallet-sparrow.json";

/// Room for the words, taken once, so that the string never moves.
#[cfg(target_os = "linux")]
const SEED_ROOM: usize = 4096;
/// The most bytes of step 1's answer: step 2 reads it through a pipe.
const BUNDLE_MAX: usize = 4096;
const NOTHING_RUN: &str = " Nothing was run.";
const CARDS_MADE: &str = " No wallet file was written. The cards below are made and checked.";

/// The seed words, joined by one space, in locked pages, wiped when dropped.
pub struct Seed {
    words: Zeroizing<String>,
}

impl std::fmt::Debug for Seed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Seed")
    }
}

#[cfg(target_os = "linux")]
impl Seed {
    fn new(words: &[&str]) -> Seed {
        let mut joined = Zeroizing::new(String::with_capacity(SEED_ROOM));
        for (i, word) in words.iter().enumerate() {
            if i > 0 {
                joined.push(' ');
            }
            joined.push_str(word);
        }
        // SAFETY: the range is the string's own. A failure changes nothing.
        unsafe { libc::mlock(joined.as_ptr().cast(), joined.len()) };
        Seed { words: joined }
    }
}

#[cfg(target_os = "linux")]
impl Drop for Seed {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        let (start, len) = (self.words.as_ptr(), self.words.len());
        self.words.zeroize();
        // SAFETY: the same range as in `new`; the string still owns it.
        unsafe { libc::munlock(start.cast(), len) };
    }
}

/// Read and check the seed file. The error is the whole message for the user.
#[cfg(target_os = "linux")]
pub fn read_seed(path: &Path) -> Result<(Seed, SeedPlace), String> {
    use crate::form::secret_file_read::{open_regular_nofollow, read_capped, validate_loaded};
    use crate::seed_place::{kind_refusal, of_file, owner_refusal, refused, unreadable};

    let meta = std::fs::symlink_metadata(path).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => format!(
            "There is no file {}. The ? button beside this one says how to make it.",
            path.display()
        ),
        _ => unreadable(&e),
    })?;
    if let Some(why) = kind_refusal(&meta) {
        return Err(why);
    }
    let file = open_regular_nofollow(path).map_err(refused)?;
    let meta = file.metadata().map_err(|e| unreadable(&e))?;
    if let Some(why) = owner_refusal(&meta, path) {
        return Err(why);
    }
    let place = of_file(&file);
    let text = read_capped(file).and_then(validate_loaded).map_err(refused)?;
    Ok((checked_words(text.as_str())?, place))
}

#[cfg(not(target_os = "linux"))]
pub fn read_seed(_path: &Path) -> Result<(Seed, SeedPlace), String> {
    Err("This button works on Linux only for now.".into())
}

/// An English BIP-39 phrase. No message holds a word.
#[cfg(target_os = "linux")]
fn checked_words(text: &str) -> Result<Seed, String> {
    use bip39::Language::English;
    let words: Vec<&str> = text.split_ascii_whitespace().collect();
    let n = words.len();
    if !matches!(n, 12 | 15 | 18 | 21 | 24) {
        return Err(format!(
            "The seed file holds {n} words. A seed has 12, 15, 18, 21 or 24."
        ));
    }
    if let Some(i) = words.iter().position(|w| English.find_word(w).is_none()) {
        return Err(format!(
            "Word {} in the seed file is not in the English word list. Check its spelling; all letters must be small.",
            i + 1
        ));
    }
    let seed = Seed::new(&words);
    if bip39::Mnemonic::parse_in_normalized(English, &seed.words).is_err() {
        return Err("These words do not belong together: at least one is wrong or in the wrong place. Compare every word with your paper or steel copy. Do not just change the last word: that would make another seed.".into());
    }
    Ok(seed)
}

/// What one click runs on.
pub struct Job {
    pub seed_file: PathBuf,
    pub folder: PathBuf,
    /// The status of the seed file that the window showed.
    pub shown: SeedStatus,
}

/// The card strings of a checked run.
pub struct Cards {
    pub fingerprint: String,
    pub ms1: Zeroizing<String>,
    pub mk1: Vec<String>,
    pub md1: Vec<String>,
}

impl std::fmt::Debug for Cards {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cards").finish_non_exhaustive()
    }
}

pub struct Files {
    pub core: PathBuf,
    pub sparrow: PathBuf,
    /// The command for Bitcoin Core's console that imports `core`'s text.
    pub console: String,
}

/// `importdescriptors` and the payload as one line that Bitcoin Core's console
/// takes: the line breaks and leading blanks go, and the whole is one
/// double-quoted argument.
fn console_command(payload: &str) -> String {
    let line: String = payload.lines().map(str::trim_start).collect();
    let quoted = line.replace('\\', "\\\\").replace('"', "\\\"");
    format!("importdescriptors \"{quoted}\"")
}

/// What a run leaves for the window.
pub struct Outcome {
    pub seed_file: PathBuf,
    pub cards: Option<Cards>,
    pub first_address: Option<String>,
    pub files: Option<Files>,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

impl std::fmt::Debug for Outcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Outcome").finish_non_exhaustive()
    }
}

/// The documents folder, else the home folder.
pub fn default_folder() -> Option<PathBuf> {
    let dirs = directories::UserDirs::new()?;
    Some(match dirs.document_dir() {
        Some(d) if d.is_dir() => d.to_path_buf(),
        _ => dirs.home_dir().to_path_buf(),
    })
}

/// The whole run, on the calling thread. `program` is the `mnemonic` found.
pub fn run(job: &Job, program: Result<PathBuf, String>) -> Outcome {
    let mut out = Outcome {
        seed_file: job.seed_file.clone(),
        cards: None,
        first_address: None,
        files: None,
        warnings: Vec::new(),
        error: None,
    };
    if let Err(why) = steps(job, program, &mut out) {
        out.error = Some(why);
    }
    out
}

fn steps(job: &Job, program: Result<PathBuf, String>, out: &mut Outcome) -> Result<(), String> {
    free_folder(&job.folder)?;
    let program = program?;
    check_version(&program)?;
    let (seed, place) = read_seed(&job.seed_file).map_err(|why| why + NOTHING_RUN)?;
    if place.warning().is_some() && job.shown != SeedStatus::Ready(place) {
        return Err("The place of the seed file has changed since the window looked. Read the line beside the button, then press it again. Nothing was run.".into());
    }
    let (cards, bundle) = make_cards(&program, &seed, &mut out.warnings)?;
    check_cards(&program, &seed, bundle, &mut out.warnings)?;
    let fingerprint = cards.fingerprint.clone();
    out.cards = Some(cards);

    let core = restore(&program, &seed, &fingerprint, "bitcoin-core", &mut out.warnings)?;
    let sparrow = restore(&program, &seed, &fingerprint, "sparrow", &mut out.warnings)?;
    compare(&core, &sparrow, &fingerprint, &seed)
        .map_err(|what| step_failed(3, &unexpected(what)))?;
    out.first_address = Some(core.address);
    out.files = Some(write_files(&job.folder, &core.payload, &sparrow.payload)?);
    Ok(())
}

/// The folder is there, and neither file is.
fn free_folder(folder: &Path) -> Result<(), String> {
    if !folder.is_dir() {
        return Err(format!(
            "The folder {} does not exist. Choose another one. Nothing was run.",
            folder.display()
        ));
    }
    for name in [CORE_FILE, SPARROW_FILE] {
        let path = folder.join(name);
        // A dangling link counts as a file.
        match std::fs::symlink_metadata(&path) {
            Ok(_) => {
                return Err(format!(
                    "{} already exists, and this button never replaces a file. Choose another folder. Nothing was run.",
                    path.display()
                ))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!(
                    "The folder {} cannot be read ({}). Nothing was run.",
                    folder.display(),
                    e.kind()
                ))
            }
        }
    }
    Ok(())
}

/// The version gate of Run, before the seed is read.
fn check_version(program: &Path) -> Result<(), String> {
    let pinned = crate::schema::mnemonic::SCHEMA.pinned_version;
    crate::cli_version::probe(&program.to_string_lossy())
        .and_then(|reported| crate::cli_version::check_reported(pinned, &reported))
        .map_err(|e| format!("{e}. Install {pinned} or newer. Nothing was run."))
}

fn step_failed(n: u8, why: &str) -> String {
    let (name, end) = match n {
        1 => ("make the cards", " No wallet file was written, and this run shows no card."),
        2 => ("check the cards", " No wallet file was written, and this run shows no card."),
        _ => ("write the wallet files", CARDS_MADE),
    };
    let stop = if why.ends_with('.') { "" } else { "." };
    format!("Step {n} of 3 failed ({name}): {why}{stop}{end}")
}

fn unexpected(what: &str) -> String {
    format!("its answer is not as expected ({what})")
}

/// Run `mnemonic args` with the words on stdin. An error is the `why` of a
/// program that did not start or did not end by itself.
fn call(
    program: &Path,
    args: &[&str],
    seed: &Seed,
    fds: Vec<(i32, Zeroizing<Vec<u8>>)>,
) -> Result<RunResult, String> {
    let argv = std::iter::once("mnemonic").chain(args.iter().copied());
    let mut plan = RunPlan::plain(argv.map(str::to_string).collect());
    let mut stdin = Zeroizing::new(Vec::with_capacity(seed.words.len() + 1));
    stdin.extend_from_slice(seed.words.as_bytes());
    stdin.push(b'\n');
    plan.stdin = Some(stdin);
    plan.fds = fds;
    let result = runner::run_plan_decoded(&plan, program)
        .map_err(|e| format!("the program could not run ({})", e.kind()))?;
    match (result.exit_code, result.notes.first()) {
        (None, _) => Err("the program was stopped".into()),
        // The seed was not read whole.
        (Some(0), Some(note)) => Err(note.clone()),
        _ => Ok(result),
    }
}

/// Exit 0, or the exit code with what the program said.
fn ended_well(result: &RunResult, seed: &Seed) -> Result<(), String> {
    let code = match result.exit_code {
        Some(0) => return Ok(()),
        Some(code) => code,
        None => return Err("the program was stopped".into()),
    };
    Err(match speakable(&result.stderr, seed) {
        Some(said) if said.is_empty() => format!("exit {code}"),
        Some(said) => format!("exit {code}: {said}"),
        None => format!(
            "exit {code}: (the program's message is hidden, because it may hold the seed)"
        ),
    })
}

/// Any three seed words in their order, however they are spaced.
fn holds_words(text: &str, seed: &Seed) -> bool {
    let mut folded = Zeroizing::new(String::with_capacity(text.len()));
    for part in text.split_whitespace() {
        if !folded.is_empty() {
            folded.push(' ');
        }
        folded.push_str(part);
    }
    let words: Vec<&str> = seed.words.split(' ').collect();
    words
        .windows(3)
        .any(|three| folded.contains(Zeroizing::new(three.join(" ")).as_str()))
}

/// The program's message as it may be shown: `None` when it may hold the seed.
fn speakable(stderr: &[u8], seed: &Seed) -> Option<String> {
    let raw = Zeroizing::new(String::from_utf8_lossy(stderr).into_owned());
    let clean: Zeroizing<String> = Zeroizing::new(
        raw.chars()
            .filter(|c| *c == '\n' || !c.is_control())
            .collect(),
    );
    // Both texts: a tab goes with the control characters, but parts words.
    let secret = |t: &str| t.contains("ms1") || holds_words(t, seed);
    if secret(&raw) || secret(&clean) {
        return None;
    }
    Some(clean.trim().chars().take(2000).collect())
}

/// The warnings of a step that ended well.
fn note_warnings(stderr: &[u8], seed: &Seed, warnings: &mut Vec<String>) {
    for line in String::from_utf8_lossy(stderr).lines() {
        let Some(line) = speakable(line.as_bytes(), seed) else {
            continue;
        };
        if (line.starts_with("warning:") || line.contains("UNVERIFIED"))
            && !line.starts_with("warning: stdout carries private key material")
            && !warnings.contains(&line)
        {
            warnings.push(line);
        }
    }
}

/// Step 1's answer. Every field is an `Option`, so that a missing one is named.
#[derive(Deserialize)]
struct Bundle {
    network: Option<String>,
    template: Option<String>,
    account: Option<u64>,
    mode: Option<String>,
    /// `Some(None)` for `null`, which is what is asked for.
    #[serde(default, deserialize_with = "present")]
    multisig: Option<Option<IgnoredAny>>,
    origin_path: Option<String>,
    master_fingerprint: Option<String>,
    ms1: Option<Vec<String>>,
    mk1: Option<Vec<String>>,
    md1: Option<Vec<String>>,
}

fn present<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Option<IgnoredAny>>, D::Error> {
    Option::deserialize(d).map(Some)
}

fn cards_of(stdout: &[u8]) -> Result<Cards, &'static str> {
    if stdout.len() > BUNDLE_MAX {
        return Err("length");
    }
    let mut b: Bundle = serde_json::from_slice(stdout).map_err(|_| "JSON")?;
    let mut ms1: Vec<Zeroizing<String>> = b
        .ms1
        .as_mut()
        .map(|all| all.iter_mut().map(|s| Zeroizing::new(std::mem::take(s))).collect())
        .unwrap_or_default();
    let is = |v: &Option<String>, want: &str| v.as_deref() == Some(want);
    let cards = |v: Option<Vec<String>>, prefix: &str| {
        v.filter(|all| !all.is_empty() && all.iter().all(|s| s.starts_with(prefix)))
    };
    if !is(&b.network, "mainnet") {
        return Err("network");
    }
    if !is(&b.template, "bip84") {
        return Err("template");
    }
    if b.account != Some(0) {
        return Err("account");
    }
    if !is(&b.mode, "full") {
        return Err("mode");
    }
    if !matches!(b.multisig, Some(None)) {
        return Err("multisig");
    }
    if !is(&b.origin_path, "m/84'/0'/0'") {
        return Err("origin_path");
    }
    let fingerprint = b
        .master_fingerprint
        .filter(|f| f.len() == 8 && f.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')))
        .ok_or("master_fingerprint")?;
    let ms1 = match (ms1.pop(), ms1.is_empty()) {
        (Some(one), true) if one.starts_with("ms1") => one,
        _ => return Err("ms1"),
    };
    Ok(Cards {
        fingerprint,
        ms1,
        mk1: cards(b.mk1, "mk1").ok_or("mk1")?,
        md1: cards(b.md1, "md1").ok_or("md1")?,
    })
}

/// Step 1: the cards, and the answer itself for step 2.
fn make_cards(
    program: &Path,
    seed: &Seed,
    warnings: &mut Vec<String>,
) -> Result<(Cards, Zeroizing<Vec<u8>>), String> {
    const ARGS: &[&str] = &[
        "bundle", "--network", "mainnet", "--scheme", "bip84", "--account", "0", "--slot",
        "@0.phrase=-", "--json",
    ];
    let failed = |why: String| step_failed(1, &why);
    let mut result = call(program, ARGS, seed, Vec::new()).map_err(failed)?;
    ended_well(&result, seed).map_err(failed)?;
    let cards = cards_of(&result.stdout).map_err(|what| failed(unexpected(what)))?;
    note_warnings(&result.stderr, seed, warnings);
    Ok((cards, Zeroizing::new(std::mem::take(&mut result.stdout))))
}

#[derive(Deserialize)]
struct Verdict {
    result: Option<String>,
    checks: Option<Vec<Row>>,
}

#[derive(Deserialize)]
struct Row {
    name: Option<String>,
    status: Option<String>,
}

impl Row {
    fn ok(&self) -> bool {
        self.status.as_deref() == Some("ok")
    }
    /// The name, when it is one that may be shown.
    fn shown_name(&self) -> Option<&str> {
        self.name.as_deref().filter(|n| {
            !n.is_empty()
                && n.bytes()
                    .all(|c| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'_'))
        })
    }
}

/// The rows that step 2 must have.
const ROWS: [&str; 6] = [
    "ms1_entropy_match",
    "mk1_xpub_match",
    "mk1_fingerprint_match",
    "mk1_path_match",
    "md1_xpub_match",
    "md1_origin_match",
];

/// What the check says against the cards, when it says anything but `ok`.
fn says_no(verdict: &Verdict) -> Option<String> {
    let result = verdict.result.as_deref().filter(|r| *r != "ok")?;
    let result: String = result.chars().filter(char::is_ascii_alphabetic).take(20).collect();
    let names: Vec<&str> = verdict
        .checks
        .iter()
        .flatten()
        .filter(|r| !r.ok())
        .filter_map(Row::shown_name)
        .collect();
    Some(match names.is_empty() {
        true => format!("the check says {result}"),
        false => format!("the check says {result}: {}", names.join(", ")),
    })
}

fn all_rows_ok(verdict: &Verdict) -> Result<(), &str> {
    if verdict.result.is_none() {
        return Err("result");
    }
    let rows = verdict.checks.as_ref().ok_or("checks")?;
    for name in ROWS {
        if !rows.iter().any(|r| r.name.as_deref() == Some(name)) {
            return Err(name);
        }
    }
    match rows.iter().find(|r| !r.ok()) {
        Some(row) => Err(row.shown_name().unwrap_or("checks")),
        None => Ok(()),
    }
}

/// Step 2: the cards are checked against the seed.
fn check_cards(
    program: &Path,
    seed: &Seed,
    bundle: Zeroizing<Vec<u8>>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    const ARGS: &[&str] = &[
        "verify-bundle", "--network", "mainnet", "--scheme", "bip84", "--account", "0", "--slot",
        "@0.phrase=-", "--bundle-json", "/dev/fd/3", "--json",
    ];
    let failed = |why: String| step_failed(2, &why);
    let result = call(program, ARGS, seed, vec![(3, bundle)]).map_err(failed)?;
    let verdict: Option<Verdict> = serde_json::from_slice(&result.stdout).ok();
    if let Some(why) = verdict.as_ref().and_then(says_no) {
        return Err(failed(why));
    }
    ended_well(&result, seed).map_err(failed)?;
    let verdict = verdict.ok_or_else(|| failed(unexpected("JSON")))?;
    all_rows_ok(&verdict).map_err(|what| failed(unexpected(what)))?;
    note_warnings(&result.stderr, seed, warnings);
    Ok(())
}

/// What step 3 takes from one answer of `restore`.
struct Wallet {
    descriptor: String,
    address: String,
    payload: String,
}

fn wallet_of(stdout: &[u8], fingerprint: &str) -> Result<Wallet, &'static str> {
    let v: Value = serde_json::from_slice(stdout).map_err(|_| "JSON")?;
    if v["network"] != "mainnet" {
        return Err("network");
    }
    if v["master_fingerprint"] != fingerprint {
        return Err("master_fingerprint");
    }
    if v["passphrase_applied"] != false {
        return Err("passphrase_applied");
    }
    if v["verification"]["status"] != "verified" {
        return Err("verification.status");
    }
    let wallet = match v["wallets"].as_array().map(Vec::as_slice) {
        Some([one]) => one,
        _ => return Err("wallets"),
    };
    if wallet["wallet_type"] != "bip84" {
        return Err("wallets.wallet_type");
    }
    let address = match wallet["first_addresses"].as_array().map(Vec::as_slice) {
        Some([one]) => one.as_str().filter(|a| a.starts_with("bc1q")),
        _ => None,
    };
    let address = address.ok_or("wallets.first_addresses")?.to_string();
    let text = |v: &Value| v.as_str().map(str::to_string);
    Ok(Wallet {
        descriptor: text(&wallet["descriptor"]).ok_or("wallets.descriptor")?,
        address,
        payload: text(&v["import_payload"]).ok_or("import_payload")?,
    })
}

/// Step 3a or 3b: `restore` in one format.
fn restore(
    program: &Path,
    seed: &Seed,
    fingerprint: &str,
    format: &str,
    warnings: &mut Vec<String>,
) -> Result<Wallet, String> {
    let args = [
        "restore", "--from", "phrase=-", "--network", "mainnet", "--scheme", "bip84", "--account",
        "0", "--expect-fingerprint", fingerprint, "--format", format, "--json",
    ];
    let failed = |why: String| step_failed(3, &why);
    let result = call(program, &args, seed, Vec::new()).map_err(failed)?;
    ended_well(&result, seed).map_err(failed)?;
    let wallet = wallet_of(&result.stdout, fingerprint).map_err(|w| failed(unexpected(w)))?;
    note_warnings(&result.stderr, seed, warnings);
    Ok(wallet)
}

/// Both answers name one wallet, and the two payloads hold it and no secret.
fn compare(core: &Wallet, sparrow: &Wallet, fp: &str, seed: &Seed) -> Result<(), &'static str> {
    if core.descriptor != sparrow.descriptor {
        return Err("wallets.descriptor");
    }
    if core.address != sparrow.address {
        return Err("wallets.first_addresses");
    }
    let origin = format!("wpkh([{fp}/84'/0'/0']");
    let xpub = core
        .descriptor
        .strip_prefix(&origin)
        .and_then(|rest| rest.split_once('/'))
        .map(|(xpub, _)| xpub)
        .filter(|xpub| xpub.starts_with("xpub"))
        .ok_or("wallets.descriptor")?;
    let held = core.payload.contains(xpub)
        && sparrow.payload.contains(xpub)
        && core_holds(&core.payload, &origin, xpub)
        && sparrow_holds(&sparrow.payload, fp, xpub);
    // Without the xpub: a good one can hold `ms1` by chance.
    let secret = [&core.payload, &sparrow.payload].iter().any(|p| {
        let rest = p.replace(xpub, "");
        rest.contains("xprv9") || rest.contains("ms1") || holds_words(&rest, seed)
    });
    if held && !secret {
        Ok(())
    } else {
        Err("import_payload")
    }
}

/// Receive and change descriptors, as Bitcoin Core imports them.
fn core_holds(payload: &str, origin: &str, xpub: &str) -> bool {
    let Ok(Value::Array(entries)) = serde_json::from_str(payload) else {
        return false;
    };
    entries.len() == 2
        && entries.iter().zip([0, 1]).all(|(entry, chain)| {
            let start = format!("{origin}{xpub}/{chain}/*)#");
            entry["desc"].as_str().is_some_and(|d| d.starts_with(&start))
                && entry["internal"] == json!(chain == 1)
        })
}

fn sparrow_holds(payload: &str, fp: &str, xpub: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(payload) else {
        return false;
    };
    let Some([key]) = v["keystores"].as_array().map(Vec::as_slice) else {
        return false;
    };
    v["network"] == "mainnet"
        && v["policyType"] == "SINGLE"
        && v["scriptType"] == "P2WPKH"
        && key["keyDerivation"]["masterFingerprint"] == fp
        && key["keyDerivation"]["derivationPath"] == "m/84'/0'/0'"
        && key["extendedPublicKey"] == xpub
}

/// Write both files, or neither. No file is ever replaced.
fn write_files(folder: &Path, core: &str, sparrow: &str) -> Result<Files, String> {
    let files = Files {
        core: folder.join(CORE_FILE),
        sparrow: folder.join(SPARROW_FILE),
        console: console_command(core),
    };
    let mut made: Vec<&Path> = Vec::new();
    for (path, payload) in [(&files.core, core), (&files.sparrow, sparrow)] {
        if let Err(e) = write_new(path, payload, &mut made) {
            for path in made {
                let _ = std::fs::remove_file(path);
            }
            let why = match e.kind() {
                io::ErrorKind::AlreadyExists => format!(
                    "{} appeared during the run and was left as it is.",
                    path.display()
                ),
                kind => format!("{} could not be written ({kind}).", path.display()),
            };
            return Err(why + CARDS_MADE);
        }
    }
    Ok(files)
}

/// Make `path`, which must not be there, and note it in `made`.
fn write_new<'a>(path: &'a Path, payload: &str, made: &mut Vec<&'a Path>) -> io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    made.push(path);
    file.write_all(payload.as_bytes())?;
    if !payload.ends_with('\n') {
        file.write_all(b"\n")?;
    }
    file.sync_all()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    // `/bin/true` ends with 0 and reads nothing. The words are more than the
    // socket on its standard input holds, so the write is still going when it
    // ends, and fails.
    #[test]
    fn a_program_that_ends_well_without_reading_the_whole_seed_is_refused() {
        let seed = Seed::new(&vec!["abandon"; 200_000]);
        let why = match call(Path::new("/bin/true"), &["bundle"], &seed, Vec::new()) {
            Err(why) => why,
            Ok(result) => panic!("taken as a good run: exit {:?}", result.exit_code),
        };
        assert!(
            why.starts_with("`mnemonic` stopped reading before this window had sent everything ("),
            "{why}"
        );
    }
}
