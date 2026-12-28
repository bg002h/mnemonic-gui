//! Where the seed file lies: in encrypted RAM, in plain RAM, or elsewhere
//! (design/SPEC_gui_one_click_wallet.md §6). egui-free.

use std::fs::File;
use std::path::Path;

/// The kind of place that holds the seed file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedPlace {
    EncryptedRam,
    NoSwapRam,
    PlainRam,
    Elsewhere,
}

impl SeedPlace {
    /// What to say beside the button, when there is something to say.
    pub fn warning(self) -> Option<&'static str> {
        match self {
            SeedPlace::EncryptedRam | SeedPlace::NoSwapRam => None,
            SeedPlace::PlainRam => Some("Warning: the seed file is in RAM, but not encrypted. When memory runs short, Linux may write it to the disk. The ? button says how to make a safe place."),
            SeedPlace::Elsewhere => Some("Warning: the seed file is not in an encrypted RAM folder. It may stay readable on a disk, even after you delete it. The ? button says how to make a safe place."),
        }
    }
}

/// What a look at the seed file finds; its content is not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeedStatus {
    Missing,
    Refused(String),
    Ready(SeedPlace),
}

/// The message for a seed file that the secret-file rules refuse.
#[cfg(target_os = "linux")]
pub(crate) fn refused(e: crate::form::secret_file_read::LoadError) -> String {
    format!("The seed file was refused: {e}.")
}

#[cfg(target_os = "linux")]
pub(crate) fn unreadable(e: &std::io::Error) -> String {
    format!("The seed file cannot be read ({}).", e.kind())
}

/// A symbolic link and anything but a regular file are refused.
#[cfg(target_os = "linux")]
pub(crate) fn kind_refusal(meta: &std::fs::Metadata) -> Option<String> {
    use crate::form::secret_file_read::LoadError;
    if meta.file_type().is_symlink() {
        Some(refused(LoadError::Symlink))
    } else if !meta.is_file() {
        Some(refused(LoadError::NotRegular))
    } else {
        None
    }
}

/// Only the user's own file, closed to everyone else.
#[cfg(target_os = "linux")]
pub(crate) fn owner_refusal(meta: &std::fs::Metadata, path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let path = path.display();
    // SAFETY: geteuid has no arguments and cannot fail.
    let me = unsafe { libc::geteuid() };
    if meta.mode() & 0o077 != 0 {
        Some(format!("Other users of this computer can read or change {path}. To mend that, run \"chmod 600 {path}\"."))
    } else if meta.uid() != me {
        Some(format!("{path} belongs to another user. Make it again as yourself."))
    } else {
        None
    }
}

/// The id of the mount that holds `file`.
#[cfg(target_os = "linux")]
fn mount_id(file: &File) -> Option<u64> {
    use std::os::fd::AsRawFd;
    let fd = file.as_raw_fd();
    // The system call itself: releases link an old glibc that has no `statx`.
    // SAFETY: statx writes into `st` only; the path is an empty C string.
    let st = unsafe {
        let mut st: libc::statx = std::mem::zeroed();
        let done = libc::syscall(
            libc::SYS_statx,
            fd,
            c"".as_ptr(),
            libc::AT_EMPTY_PATH,
            libc::STATX_MNT_ID,
            &mut st,
        );
        (done == 0 && st.stx_mask & libc::STATX_MNT_ID != 0).then_some(st)
    };
    if let Some(st) = st {
        return Some(st.stx_mnt_id);
    }
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}")).ok()?;
    info.lines()
        .find_map(|l| l.strip_prefix("mnt_id:"))?
        .trim()
        .parse()
        .ok()
}

/// The place of an open file. Anything that cannot be read is `Elsewhere`.
#[cfg(target_os = "linux")]
pub fn of_file(file: &File) -> SeedPlace {
    match (mount_id(file), std::fs::read_to_string("/proc/self/mountinfo")) {
        (Some(id), Ok(table)) => classify(&table, id, Path::new("/sys")),
        _ => SeedPlace::Elsewhere,
    }
}

#[cfg(not(target_os = "linux"))]
pub fn of_file(_file: &File) -> SeedPlace {
    SeedPlace::Elsewhere
}

/// Look at the seed file without opening it for reading.
#[cfg(target_os = "linux")]
pub fn look(path: &Path) -> SeedStatus {
    use std::os::unix::fs::OpenOptionsExt;
    let file = match std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return SeedStatus::Missing,
        Err(e) => return SeedStatus::Refused(unreadable(&e)),
    };
    let meta = match file.metadata() {
        Ok(meta) => meta,
        Err(e) => return SeedStatus::Refused(unreadable(&e)),
    };
    match kind_refusal(&meta).or_else(|| owner_refusal(&meta, path)) {
        Some(why) => SeedStatus::Refused(why),
        None => SeedStatus::Ready(of_file(&file)),
    }
}

#[cfg(not(target_os = "linux"))]
pub fn look(_path: &Path) -> SeedStatus {
    SeedStatus::Missing
}

struct Mount<'a> {
    id: u64,
    device: &'a str,
    point: String,
    fstype: &'a str,
    options: &'a str,
}

/// One line of mountinfo: `id parent major:minor root mountpoint options
/// [tags..] - fstype source superoptions`.
fn mount_line(line: &str) -> Option<Mount<'_>> {
    let (head, tail) = line.split_once(" - ")?;
    let mut head = head.split(' ');
    let id = head.next()?.parse().ok()?;
    let device = head.nth(1)?;
    let point = unescape(head.nth(1)?);
    let mut tail = tail.split(' ');
    let fstype = tail.next()?;
    let options = tail.nth(1).unwrap_or("");
    Some(Mount { id, device, point, fstype, options })
}

fn unescape(point: &str) -> String {
    point
        .replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

/// The place of the mount `mount_id` in `mountinfo`, with the block devices
/// read under `sys`.
pub fn classify(mountinfo: &str, mount_id: u64, sys: &Path) -> SeedPlace {
    let mounts: Vec<Mount<'_>> = mountinfo.lines().filter_map(mount_line).collect();
    let Some(mount) = mounts.iter().find(|m| m.id == mount_id) else {
        return SeedPlace::Elsewhere;
    };
    match mount.fstype {
        "ramfs" => SeedPlace::NoSwapRam,
        "tmpfs" if mount.options.split(',').any(|o| o == "noswap") => SeedPlace::NoSwapRam,
        "tmpfs" => SeedPlace::PlainRam,
        _ if encrypted_in_ram(&mounts, mount.device, sys) == Some(true) => SeedPlace::EncryptedRam,
        _ => SeedPlace::Elsewhere,
    }
}

/// Is `device` a dm-crypt mapping over one loop device whose file is in RAM?
fn encrypted_in_ram(mounts: &[Mount<'_>], device: &str, sys: &Path) -> Option<bool> {
    let block = sys.join("dev/block").join(device);
    let uuid = std::fs::read_to_string(block.join("dm/uuid")).ok()?;
    if !(uuid.starts_with("CRYPT-PLAIN-") || uuid.starts_with("CRYPT-LUKS")) {
        return Some(false);
    }
    let mut slaves = std::fs::read_dir(block.join("slaves")).ok()?;
    let slave = slaves.next()?.ok()?.file_name();
    let slave = slave.to_str()?;
    if slaves.next().is_some() || !slave.starts_with("loop") {
        return Some(false);
    }
    let backing = sys.join("block").join(slave).join("loop/backing_file");
    let backing = std::fs::read_to_string(backing).ok()?;
    let backing = backing.strip_suffix('\n').unwrap_or(&backing);
    let file = Path::new(backing);
    if !file.is_absolute() || backing.ends_with(" (deleted)") {
        return Some(false);
    }
    // The longest mount point over the file; of equal ones the last line
    // (`max_by_key` gives the last of equals).
    let holder = mounts
        .iter()
        .filter(|m| file.starts_with(&m.point))
        .max_by_key(|m| Path::new(&m.point).components().count())?;
    Some(matches!(holder.fstype, "tmpfs" | "ramfs"))
}
