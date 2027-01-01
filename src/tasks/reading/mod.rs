//! Public readings only. Use the wire-format libraries to check framing.
//! Never infer a network, accept a repair or evaluate a wallet or payment.
pub(super) mod checks;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transcription;
mod view;

use crate::{app::CliTab, secrets};
use zeroize::{Zeroize, Zeroizing};

pub(super) const WRONG_DESK:&str="This looks private. It is off this screen, but this computer has seen it and the clipboard may still hold it. Copy something harmless to replace it. If this computer was ever online, treat it as known to others and plan to move that money to a new wallet.";
const MIXED: &str = "Cannot combine these records. Check the parts and their order.";
const UNRESOLVED: &str = "Leave this unresolved. Find another copy.";
const MAX_ROW: usize = 8192;
const TOO_LONG: &str = "That part is too long. Enter at most 8192 bytes.";
const TOO_LONG_TX: &str = "That is too long. Enter at most 256 KiB.";
const MAX_ROWS: usize = 256;
const MAX_FILE: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Key,
    Policy,
    Refugium,
    Transaction,
    KeyWords,
    PolicyWords,
}

impl Kind {
    fn words(self) -> bool {
        matches!(self, Self::KeyWords | Self::PolicyWords)
    }
    /// How much one field takes. Sixty ordinary inputs make a transaction of 9 kB.
    fn limit(self) -> (usize, &'static str) {
        match self {
            Self::Transaction => (MAX_FILE, TOO_LONG_TX),
            _ => (MAX_ROW, TOO_LONG),
        }
    }
    fn tool(self) -> CliTab {
        match self {
            Self::Key => CliTab::Mk,
            Self::Policy => CliTab::Md,
            Self::Refugium => CliTab::Mr,
            Self::Transaction => CliTab::Mt,
            Self::KeyWords | Self::PolicyWords => CliTab::Mnemonic,
        }
    }
}

fn private(kind: Kind, value: &str) -> bool {
    if secrets::text_holds_private_key(value) {
        return true;
    }
    if !kind.words() {
        return secrets::task_private_words(value);
    }
    if secrets::holds_slip39_share(value) {
        return true;
    }
    // On this named input a complete, uncorrected public plate can
    // coincidentally satisfy the phrase checksum as well.
    if value.split_whitespace().take(25).count() > 24 {
        return false;
    }
    let lower = Zeroizing::new(value.to_lowercase());
    if !bip39::Language::ALL
        .iter()
        .any(|&language| bip39::Mnemonic::parse_in(language, lower.as_str()).is_ok())
    {
        return false;
    }
    let words: Vec<_> = lower.split_whitespace().collect();
    !wc_codec::decode(&words).is_ok_and(|plate| {
        !plate.truncated
            && plate.raid.is_none()
            && plate.wrong_words.is_empty()
            && plate.repair.erasures_filled == 0
            && matches!(
                plate.kind,
                wc_codec::SourceKind::Mk1Xpub | wc_codec::SourceKind::Md1Descriptor
            )
    })
}

/// While a Word Card is typed, its first 12 to 24 words can pass the seed
/// phrase checksum by chance. `read` and a paste of several words apply it.
fn private_typed(kind: Kind, value: &str) -> bool {
    if kind.words() {
        secrets::text_holds_private_key(value) || secrets::holds_slip39_share(value)
    } else {
        private(kind, value)
    }
}

/// One spelling for one reading: no display groups, one letter case.
/// A string of mixed case stays as it is, and its reader refuses it.
fn plain(kind: Kind, value: &str) -> String {
    if kind.words() {
        let words: Vec<_> = value.split_whitespace().collect();
        return words.join(" ").to_lowercase();
    }
    let joined = md_codec::encode::strip_display_separators(value);
    if joined.chars().any(|c| c.is_ascii_lowercase()) {
        joined
    } else {
        joined.to_ascii_lowercase()
    }
}

struct Checked<'a> {
    kind: Kind,
    dst: &'a mut String,
    stop: &'a mut Option<&'static str>,
}

impl egui::TextBuffer for Checked<'_> {
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.dst
    }
    fn insert_text(&mut self, value: &str, at: usize) -> usize {
        if self.stop.is_some() {
            return 0;
        }
        let (limit, too_long) = self.kind.limit();
        if self.dst.len().saturating_add(value.len()) > limit {
            *self.stop = Some(if private(self.kind, value) {
                WRONG_DESK
            } else {
                too_long
            });
            self.dst.zeroize();
            return 0;
        }
        let mut proposed = Zeroizing::new(self.dst.clone());
        let count = egui::TextBuffer::insert_text(&mut *proposed, value, at);
        let check = if value.split_whitespace().nth(1).is_some() {
            private
        } else {
            private_typed
        };
        if check(self.kind, value) || check(self.kind, &proposed) {
            *self.stop = Some(WRONG_DESK);
            self.dst.zeroize();
            return 0;
        }
        self.dst.zeroize();
        std::mem::swap(self.dst, &mut proposed);
        count
    }
    fn delete_char_range(&mut self, r: std::ops::Range<usize>) {
        egui::TextBuffer::delete_char_range(self.dst, r);
        if private_typed(self.kind, self.dst) {
            self.dst.zeroize();
            *self.stop = Some(WRONG_DESK);
        }
    }
}

#[derive(Debug)]
struct Reading {
    parts: Vec<String>,
    corrected: bool,
}
impl Drop for Reading {
    fn drop(&mut self) {
        self.parts.zeroize()
    }
}
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Same,
    Different(usize),
    Unresolved,
}

fn compare(a: &Reading, b: &Reading) -> Verdict {
    if a.corrected || b.corrected {
        return Verdict::Unresolved;
    }
    let mut one = a.parts.iter().map(String::as_str);
    let mut two = b.parts.iter().map(String::as_str);
    for group in 1.. {
        match (one.next(), two.next()) {
            (None, None) => return Verdict::Same,
            (x, y) if x != y => return Verdict::Different(group),
            _ => {}
        }
    }
    unreachable!()
}

#[derive(Clone, Copy)]
struct Part {
    set: Option<u32>,
    index: usize,
    count: usize,
    corrected: bool,
}

fn part(kind: Kind, value: &str) -> Option<Part> {
    let single = Part {
        set: None,
        index: 0,
        count: 1,
        corrected: false,
    };
    match kind {
        Kind::Key => {
            use mk_codec::string_layer::{bch::decode_string, StringLayerHeader};
            let d = decode_string(value).ok()?;
            let corrected = d.corrections_applied != 0;
            match StringLayerHeader::from_5bit_symbols(d.data()).ok()?.0 {
                StringLayerHeader::SingleString { .. } => Some(Part {
                    corrected,
                    ..single
                }),
                StringLayerHeader::Chunked {
                    chunk_set_id,
                    total_chunks,
                    chunk_index,
                    ..
                } => Some(Part {
                    set: Some(chunk_set_id),
                    index: chunk_index.into(),
                    count: total_chunks.into(),
                    corrected,
                }),
                _ => None,
            }
        }
        Kind::Policy => {
            let (fixed, edits) = md_codec::correct_chunks(&[value]).ok()?;
            let (data, bits) = md_codec::codex32::unwrap_string(fixed.first()?).ok()?;
            let corrected = !edits.is_empty();
            let mut reader = md_codec::bitstream::BitReader::with_bit_limit(&data, bits);
            if let Ok(h) = md_codec::ChunkHeader::read(&mut reader) {
                Some(Part {
                    set: Some(h.chunk_set_id),
                    index: h.index.into(),
                    count: h.count.into(),
                    corrected,
                })
            } else {
                md_codec::decode_md1_string(fixed.first()?).ok()?;
                Some(Part {
                    corrected,
                    ..single
                })
            }
        }
        Kind::Transaction => {
            let d = mt_codec::string_layer::decode_chunk(value, None).ok()?;
            Some(Part {
                set: Some(d.header.chunk_set_id),
                index: d.header.index,
                count: d.header.count,
                corrected: d.corrected != 0,
            })
        }
        Kind::Refugium => {
            let r = mr_codec::repair::repair(&[value]).ok()?;
            if r.refused.is_some() {
                return None;
            }
            let corrected = r.corrected();
            let cleaned = r.strings.first()?;
            match r.form {
                mr_codec::repair::Form::Single => {
                    mr_codec::codex32::unwrap(cleaned).ok()?;
                    Some(Part {
                        corrected,
                        ..single
                    })
                }
                mr_codec::repair::Form::Chunks { .. } => {
                    let h = mr_codec::chunked::read_chunk(cleaned).ok()?.header;
                    Some(Part {
                        set: Some(h.set_id),
                        index: h.index.into(),
                        count: h.count.into(),
                        corrected,
                    })
                }
            }
        }
        _ => None,
    }
}

fn word_set(kind: Kind, rows: &[String]) -> Result<bool, String> {
    use wc_codec::{PlateRole, SourceKind};
    let mut array = None;
    let mut positions = std::collections::BTreeSet::new();
    let mut plates = Vec::new();
    let mut corrected = false;
    for s in rows {
        let words: Vec<_> = s.split_whitespace().collect();
        if rows.len() > 1 && words.len() <= 24 {
            return Err("A plate of 24 words or fewer cannot enter a multi-plate reading.".into());
        }
        let decoded = wc_codec::decode(&words).map_err(|_| UNRESOLVED)?;
        if !matches!(
            (kind, decoded.kind),
            (Kind::KeyWords, SourceKind::Mk1Xpub) | (Kind::PolicyWords, SourceKind::Md1Descriptor)
        ) || decoded.truncated
        {
            return Err("Check the Word Card type and length.".into());
        }
        corrected |= decoded.repair.erasures_filled != 0 || !decoded.wrong_words.is_empty();
        if let Some(meta) = decoded.raid {
            if *array.get_or_insert((meta.array_id, meta.n)) != (meta.array_id, meta.n) {
                return Err(MIXED.into());
            }
            let pos = match meta.role {
                PlateRole::Data => meta.index,
                PlateRole::ParityA => meta.n,
                PlateRole::ParityB => meta.n + 1,
            };
            if positions.last().is_some_and(|last| *last > pos) || !positions.insert(pos) {
                return Err(MIXED.into());
            }
        } else if rows.len() != 1 {
            return Err(MIXED.into());
        }
        plates.push(words);
    }
    if let Some((_, n)) = array {
        if plates.len() < n {
            return Err(format!(
                "Only {} of {n} required plates. Find another plate.",
                plates.len()
            ));
        }
        let result = wc_codec::raid_reconstruct(&plates).map_err(|_| MIXED)?;
        corrected |=
            !result.reconstructed.is_empty() || result.wrong_words.iter().any(|r| !r.is_empty());
    }
    Ok(corrected)
}

fn private_across_rows(kind: Kind, rows: &[String]) -> bool {
    rows.len() > 1 && private(kind, &Zeroizing::new(rows.join(" ")))
}

/// The set number that `mt` derives from a whole transaction.
fn transaction_set(bytes: &[u8]) -> Option<u32> {
    let tx: bitcoin::Transaction = bitcoin::consensus::deserialize(bytes).ok()?;
    let id = tx.compute_wtxid().to_string();
    mt_codec::string_layer::pipeline::content_id_from_wtxid_display(&id).ok()
}

pub(super) fn valid_transaction(rows: &[String]) -> Result<(), String> {
    if read(Kind::Transaction, rows)?.corrected {
        Err(UNRESOLVED.into())
    } else {
        Ok(())
    }
}
fn read(kind: Kind, rows: &[String]) -> Result<Reading, String> {
    if rows.is_empty() || rows.len() > MAX_ROWS {
        return Err("Check the number of parts.".into());
    }
    for (i, row) in rows.iter().enumerate() {
        if row.len() > MAX_ROW || row.trim().is_empty() {
            return Err(format!("Check row {}. Expected one part.", i + 1));
        }
        if private(kind, row) {
            return Err(WRONG_DESK.into());
        }
    }
    if private_across_rows(kind, rows) {
        return Err(WRONG_DESK.into());
    }
    let parts: Vec<String> = rows.iter().map(|s| plain(kind, s)).collect();
    if parts.iter().any(|s| private(kind, s)) {
        return Err(WRONG_DESK.into());
    }
    if kind.words() {
        let corrected = word_set(kind, &parts)?;
        return Ok(Reading { parts, corrected });
    }
    let mut group = None;
    let mut order = Vec::new();
    let mut corrected = false;
    for (i, value) in parts.iter().enumerate() {
        let found = part(kind, value).ok_or_else(|| {
            format!(
                "Check row {}. Expected one readable part for this card.",
                i + 1
            )
        })?;
        if found.count == 0
            || found.count > MAX_ROWS
            || found.index >= found.count
            || *group.get_or_insert((found.set, found.count)) != (found.set, found.count)
            || order.contains(&found.index)
        {
            return Err(MIXED.into());
        }
        order.push(found.index);
        corrected |= found.corrected;
    }
    let n = group.unwrap().1;
    if let Some(missing) = (0..n).find(|i| !order.contains(i)) {
        return Err(format!(
            "Part {} of {n}. Find part {}.",
            order[0] + 1,
            missing + 1
        ));
    }
    if !order.iter().copied().eq(0..n) {
        return Err(MIXED.into());
    }
    if !corrected {
        let refs: Vec<_> = parts.iter().map(String::as_str).collect();
        let valid = match kind {
            Kind::Key => mk_codec::decode(&refs).is_ok(),
            Kind::Policy if n == 1 && group.unwrap().0.is_none() => true,
            Kind::Policy => md_codec::reassemble(&refs).is_ok(),
            Kind::Transaction => mt_codec::decode(&parts).is_ok_and(|v| {
                v.unreadable.is_empty()
                    && v.duplicates.is_empty()
                    && transaction_set(&v.bytes) == group.unwrap().0
            }),
            // The card does not name its network, so none is chosen or shown.
            Kind::Refugium => mr_codec::network::Network::ALL
                .into_iter()
                .any(|net| mr_codec::chunked::decode_strings(&refs, net).is_ok()),
            _ => false,
        };
        if !valid {
            return Err(MIXED.into());
        }
    }
    Ok(Reading { parts, corrected })
}

#[derive(Clone, Copy)]
enum Edit {
    Swap(usize, usize),
    Remove(usize),
    Add,
    Undo,
}

#[derive(Default)]
pub(super) struct Reader {
    kind: Option<Kind>,
    first: Vec<String>,
    second: Vec<String>,
    original: Option<Reading>,
    reading: Option<Reading>,
    pub(super) confirmed: bool,
    closed: bool,
    undo: Option<(bool, usize, usize)>,
    error: Option<String>,
    comparing: bool,
}
impl Drop for Reader {
    fn drop(&mut self) {
        self.first.zeroize();
        self.second.zeroize();
    }
}

impl Reader {
    fn close_private(&mut self) {
        *self = Self::default();
        self.closed = true;
    }
    fn invalidate(&mut self, second: bool) {
        if !second {
            self.original = None
        }
        self.reading = None;
        self.confirmed = false;
        self.error = None;
    }
    fn changed(&mut self, second: bool) {
        self.invalidate(second);
        // Back keeps an independent reading. Editing its source does not.
        if !second {
            self.second.zeroize();
            self.second.push(String::new());
        }
        let rows = if second { &self.second } else { &self.first };
        if self
            .kind
            .is_some_and(|kind| private_typed(kind, &Zeroizing::new(rows.join(" "))))
        {
            self.close_private();
        }
    }
    fn edit(&mut self, second: bool, edit: Edit) {
        let rows = if second {
            &mut self.second
        } else {
            &mut self.first
        };
        let undo = self.undo.take();
        match edit {
            Edit::Swap(a, b) => {
                rows.swap(a, b);
                self.undo = Some((second, a, b))
            }
            Edit::Undo => {
                if let Some((side, a, b)) = undo {
                    if side == second {
                        rows.swap(a, b)
                    }
                }
            }
            Edit::Remove(i) => {
                rows.remove(i).zeroize();
            }
            Edit::Add => rows.push(String::new()),
        }
        self.changed(second);
    }
}

/// One row of a public card, however it was spaced or capitalised.
pub(super) fn public_row(value: &str) -> Option<String> {
    let row = plain(Kind::Key, value);
    public_part(&row).then_some(row)
}

/// Check one public text part without claiming the whole set is complete.
pub(super) fn public_part(value: &str) -> bool {
    let kind = match value.get(..3) {
        Some("mk1") => Kind::Key,
        Some("md1") => Kind::Policy,
        Some("mr1") => Kind::Refugium,
        _ => return false,
    };
    value.bytes().all(|b| b.is_ascii_alphanumeric())
        && !private(kind, value)
        && part(kind, value).is_some_and(|v| !v.corrected)
}
