//! Reading a secret field's value from a file
//! (`design/SPEC_gui_secret_from_file.md` §3.4, §3.5). egui-free.
//!
//! [`read_secret_file`] returns the file's RAW bytes in one never-grown
//! zeroizing buffer; [`validate_loaded`] applies the value rules after it and
//! is the only constructor of [`ValidatedSecret`], so a reader swapped in
//! through the GUI's seam cannot skip them. No message ever names the path or
//! holds a byte of the file.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use zeroize::{Zeroize, Zeroizing};

/// The most bytes a file may hold, its trailing line end included.
pub const FILE_MAX: usize = 4096;
/// The most bytes the value may hold after its one trailing line end is
/// stripped: `pipe_payload_max` (4096) minus the longest terminator (`\r\n`).
pub const VALUE_MAX: usize = 4094;

/// Why a file was not loaded. `Display` is fixed text (plus an
/// `io::ErrorKind` name): never the path, the file name or any byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    Symlink,
    NotRegular,
    TooLarge,
    NotUtf8,
    HasBom,
    HasNul,
    EndsInNewline,
    LoneCarriageReturn,
    MultiLine,
    Empty,
    LooksLikeChannel,
    ReadFailed(io::ErrorKind),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Symlink => {
                f.write_str("that is a symbolic link or junction; choose the file itself")
            }
            LoadError::NotRegular => f.write_str("that is not a regular file"),
            LoadError::TooLarge => write!(
                f,
                "that file is too large: a secret field holds at most {VALUE_MAX} bytes"
            ),
            LoadError::NotUtf8 => f.write_str("that file is not UTF-8 text"),
            LoadError::HasBom => f.write_str(
                "that file starts with a byte-order mark; save it without a byte-order mark",
            ),
            LoadError::HasNul => f.write_str("that file contains a NUL character"),
            LoadError::LoneCarriageReturn => f.write_str(
                "that file ends in a lone carriage return. Save it with LF or CRLF instead",
            ),
            LoadError::EndsInNewline => {
                f.write_str("that file ends in more than one line end; remove the blank line")
            }
            LoadError::MultiLine => {
                f.write_str("that file holds more than one line; use a file with a single line")
            }
            LoadError::Empty => f.write_str("that file is empty"),
            LoadError::LooksLikeChannel => f.write_str(
                "that file's text reads as a channel (`-`, `@env` or `@fd:`), so it is not loaded",
            ),
            LoadError::ReadFailed(kind) => write!(f, "the file could not be read ({kind})"),
        }
    }
}

impl std::error::Error for LoadError {}

/// A value that passed [`validate_loaded`]. Only that function builds one.
pub struct ValidatedSecret(Zeroizing<String>);

impl fmt::Debug for ValidatedSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValidatedSecret")
            .field("len", &self.0.len())
            .finish()
    }
}

impl ValidatedSecret {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The `String`, moved out of its `Zeroizing` wrapper without a copy
    /// (the wrapper is left holding an empty string). The caller owns the
    /// scrub from here on.
    pub fn into_string(self) -> String {
        let mut z = self.0;
        std::mem::take(&mut *z)
    }

    /// The bytes, moved (no copy) into a zeroizing buffer.
    pub fn into_bytes(self) -> Zeroizing<Vec<u8>> {
        Zeroizing::new(self.into_string().into_bytes())
    }
}

/// Apply the value rules (§3.5), in order, in place on the one buffer.
pub fn validate_loaded(buf: Zeroizing<Vec<u8>>) -> Result<ValidatedSecret, LoadError> {
    let mut buf = buf;
    {
        let s = std::str::from_utf8(&buf).map_err(|_| LoadError::NotUtf8)?;
        if s.starts_with('\u{feff}') {
            return Err(LoadError::HasBom);
        }
        if s.contains('\0') {
            return Err(LoadError::HasNul);
        }
    }
    let strip = if buf.ends_with(b"\r\n") {
        2
    } else if buf.ends_with(b"\n") {
        1
    } else {
        0
    };
    let end = buf.len() - strip;
    let body = &buf[..end];
    if let Some(pos) = body.iter().position(|&b| b == b'\r' || b == b'\n') {
        if strip == 0 && body[pos..] == *b"\r" {
            return Err(LoadError::LoneCarriageReturn);
        }
        return Err(if body[pos..].iter().all(|&b| b == b'\r' || b == b'\n') {
            LoadError::EndsInNewline
        } else {
            LoadError::MultiLine
        });
    }
    if end > VALUE_MAX {
        return Err(LoadError::TooLarge);
    }
    if end == 0 {
        return Err(LoadError::Empty);
    }
    {
        // The strip removed whole ASCII bytes, so the body is still UTF-8.
        let s = std::str::from_utf8(body).map_err(|_| LoadError::NotUtf8)?;
        if s == "-"
            || s.starts_with("@env:")
            || crate::form::channels::looks_like_channel(crate::form::channels::policy(), s)
        {
            return Err(LoadError::LooksLikeChannel);
        }
    }
    buf[end..].zeroize();
    buf.truncate(end);
    let bytes = std::mem::take(&mut *buf);
    match String::from_utf8(bytes) {
        Ok(s) => Ok(ValidatedSecret(Zeroizing::new(s))),
        Err(e) => {
            // Unreachable after the check above; scrub anyway.
            let mut b = e.into_bytes();
            b.zeroize();
            Err(LoadError::NotUtf8)
        }
    }
}

/// Read at most `FILE_MAX + 1` bytes into one buffer allocated up front.
/// Reading `FILE_MAX + 1` means the file is over the cap.
pub fn read_capped(r: impl Read) -> Result<Zeroizing<Vec<u8>>, LoadError> {
    read_capped_observed(r, &mut None)
}

/// [`read_capped`], recording the buffer's address at allocation (test 9).
#[doc(hidden)]
pub fn read_capped_observed(
    mut r: impl Read,
    allocated_at: &mut Option<usize>,
) -> Result<Zeroizing<Vec<u8>>, LoadError> {
    let mut buf = Zeroizing::new(vec![0u8; FILE_MAX + 1]);
    *allocated_at = Some(buf.as_ptr() as usize);
    let mut filled = 0;
    while filled < buf.len() {
        match r.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(k) => filled += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(LoadError::ReadFailed(e.kind())),
        }
    }
    if filled > FILE_MAX {
        return Err(LoadError::TooLarge);
    }
    buf[filled..].zeroize();
    buf.truncate(filled);
    Ok(buf)
}

/// Open `path` read-only without following a final-component link, then
/// require a regular file on the HANDLE (the race defence; no `lstat` here).
#[cfg(unix)]
pub fn open_regular_nofollow(path: &Path) -> Result<File, LoadError> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| {
            if e.raw_os_error() == Some(libc::ELOOP) {
                LoadError::Symlink
            } else {
                LoadError::ReadFailed(e.kind())
            }
        })?;
    let meta = file
        .metadata()
        .map_err(|e| LoadError::ReadFailed(e.kind()))?;
    if !meta.is_file() {
        return Err(LoadError::NotRegular);
    }
    Ok(file)
}

/// Open `path` read-only as the reparse point itself (not its target), then
/// refuse a name-surrogate reparse point (symlink, junction) and anything
/// that is not a regular file. Its test is 7d
/// (`windows_refuses_reparse_points_and_devices`), run by hand: no CI job
/// runs tests on Windows (FOLLOWUP `secret-file-windows-ci-test-step`).
#[cfg(windows)]
pub fn open_regular_nofollow(path: &Path) -> Result<File, LoadError> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|e| LoadError::ReadFailed(e.kind()))?;
    let meta = file.metadata().map_err(|_| LoadError::NotRegular)?;
    if meta.file_type().is_symlink() {
        return Err(LoadError::Symlink);
    }
    if !meta.is_file() {
        return Err(LoadError::NotRegular);
    }
    Ok(file)
}

#[cfg(not(any(unix, windows)))]
pub fn open_regular_nofollow(path: &Path) -> Result<File, LoadError> {
    let file = File::open(path).map_err(|e| LoadError::ReadFailed(e.kind()))?;
    let meta = file
        .metadata()
        .map_err(|e| LoadError::ReadFailed(e.kind()))?;
    if !meta.is_file() {
        return Err(LoadError::NotRegular);
    }
    Ok(file)
}

/// The default reader: refuse a symlink or non-regular file on
/// `symlink_metadata` (so a device node is never opened), then
/// [`open_regular_nofollow`], then [`read_capped`]. Raw bytes; the value rules
/// run after the seam ([`validate_loaded`]).
pub fn read_secret_file(path: &Path) -> Result<Zeroizing<Vec<u8>>, LoadError> {
    read_secret_file_with(path, &mut |p| open_regular_nofollow(p))
}

/// [`read_secret_file`] with the open step injected (test 7e counts opens).
#[doc(hidden)]
pub fn read_secret_file_with(
    path: &Path,
    open: &mut dyn FnMut(&Path) -> Result<File, LoadError>,
) -> Result<Zeroizing<Vec<u8>>, LoadError> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| LoadError::ReadFailed(e.kind()))?;
    if meta.file_type().is_symlink() {
        return Err(LoadError::Symlink);
    }
    if !meta.is_file() {
        return Err(LoadError::NotRegular);
    }
    let file = open(path)?;
    read_capped(file)
}

/// The GUI secret fields with a CLI file flag that reads the same value
/// (§2.1): `(bin, subcommand, field, file flag)`. `field` is the flag name, or
/// `positional:<name>`. On an OS without private channels the load control
/// names the file flag as the way to keep the value off the command line.
pub const SIBLING_FILE_FLAGS: &[(&str, &str, &str, &str)] = &[
    ("mnemonic", "nostr", "--secret", "--secret-file"),
    ("mnemonic", "silent-payment", "--secret", "--secret-file"),
    (
        "mnemonic",
        "electrum-decrypt",
        "--decrypt-password",
        "--decrypt-password-file",
    ),
    (
        "mnemonic",
        "import-wallet",
        "--decrypt-password",
        "--decrypt-password-file",
    ),
    ("ms", "decode", "positional:ms1", "--in"),
    ("ms", "derive", "positional:ms1", "--in"),
    ("ms", "inspect", "positional:ms1", "--in"),
    ("ms", "verify", "positional:ms1", "--in"),
    ("ms", "repair", "--ms1", "--in"),
    ("ms", "hashlock", "positional:ms1", "--in"),
    ("ms", "encode", "--phrase", "--in"),
    ("ms", "split", "--phrase", "--in"),
    ("ms", "combine", "positional:shares", "--in"),
];

/// The sibling file flag for a channel-table key (`mnemonic nostr --secret`,
/// `ms decode <ms1>`: a positional is `<name>` there, `positional:<name>` in
/// [`SIBLING_FILE_FLAGS`]), if it has one.
pub fn sibling_file_flag_for_key(key: &str) -> Option<&'static str> {
    SIBLING_FILE_FLAGS.iter().find_map(|(b, s, f, file)| {
        let field = match f.strip_prefix("positional:") {
            Some(name) => format!("<{name}>"),
            None => (*f).to_string(),
        };
        (key == format!("{b} {s} {field}")).then_some(*file)
    })
}

/// The sibling file flag for `(bin, sub, field)`, if it has one.
pub fn sibling_file_flag(bin: &str, sub: &str, field: &str) -> Option<&'static str> {
    SIBLING_FILE_FLAGS
        .iter()
        .find(|(b, s, f, _)| *b == bin && *s == sub && *f == field)
        .map(|(_, _, _, file)| *file)
}
