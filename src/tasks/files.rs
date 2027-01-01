//! A sheet for one set of verified public records. No remembered locations.
//! An open directory pins the filesystem while a private stage is populated.
use super::public::Check;
use std::{
    io::Read,
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;
const SOURCE: &str = "Choose an existing owner-only regular file without links.";
const DEST: &str = "Choose an existing directory and a new name. Nothing saved.";
const CHANGED: &str = "Input file changed. Review again.";
const CAP: u64 = 256 * 1024;
#[derive(Clone, PartialEq)]
pub(super) struct Source {
    pub path: PathBuf,
    stamp: (u64, u64),
    hash: bitcoin::hashes::sha256::Hash,
}
impl Source {
    pub fn binary(path: &Path) -> Check<Zeroizing<Vec<u8>>> {
        let (file, _) = platform::input(path).map_err(|_| SOURCE)?;
        let mut data = Zeroizing::new(Vec::new());
        file.take(CAP + 1)
            .read_to_end(&mut data)
            .map_err(|_| SOURCE)?;
        if data.len() > CAP as usize || data.is_empty() {
            return Err(SOURCE.into());
        }
        Ok(data)
    }
    pub fn read(path: &Path) -> Check<(Self, Zeroizing<String>)> {
        use bitcoin::hashes::{sha256, Hash};
        let (file, stamp) = platform::input(path).map_err(|_| SOURCE)?;
        let mut data = Zeroizing::new(String::new());
        file.take(CAP + 1)
            .read_to_string(&mut data)
            .map_err(|_| SOURCE)?;
        if data.len() > CAP as usize || data.contains('\0') || data.trim().is_empty() {
            return Err(SOURCE.into());
        }
        Ok((
            Self {
                path: path.into(),
                stamp,
                hash: sha256::Hash::hash(data.as_bytes()),
            },
            data,
        ))
    }
    pub fn current(&self) -> Check<()> {
        if Self::read(&self.path).is_ok_and(|(current, _)| current == *self) {
            Ok(())
        } else {
            Err(CHANGED.into())
        }
    }
}
pub(super) fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::path::Component;
    use std::{
        ffi::CString,
        fs::{DirBuilder, File, OpenOptions},
        io::{self, Write},
        os::unix::{
            fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
            io::AsRawFd,
        },
        sync::atomic::{AtomicU64, Ordering},
    };
    fn at(f: &File) -> PathBuf {
        PathBuf::from(format!("/proc/self/fd/{}", f.as_raw_fd()))
    }
    fn directory(path: &Path) -> io::Result<File> {
        if !path.is_absolute()
            || path
                .to_str()
                .is_none_or(|v| v.chars().any(char::is_control))
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut f = File::open("/")?;
        for c in path.components().skip(1) {
            let Component::Normal(n) = c else {
                return Err(io::ErrorKind::InvalidInput.into());
            };
            f = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
                .open(at(&f).join(n))?;
        }
        Ok(f)
    }
    pub fn input(path: &Path) -> io::Result<(File, (u64, u64))> {
        let dir = directory(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        if path
            .to_str()
            .is_none_or(|v| v.chars().any(char::is_control))
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let path = at(&dir).join(path.file_name().ok_or(io::ErrorKind::InvalidInput)?);
        // Inspect before opening so a device or FIFO is never used as input.
        let h = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_PATH | libc::O_NOFOLLOW)
            .open(path)?;
        let meta = h.metadata()?;
        // SAFETY: geteuid has no arguments or memory effects.
        if !meta.is_file()
            || meta.nlink() != 1
            || meta.uid() != unsafe { libc::geteuid() }
            || meta.mode() & 0o077 != 0
            || meta.len() > CAP
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok((File::open(at(&h))?, (meta.dev(), meta.ino())))
    }
    fn same(a: &File, b: &File) -> bool {
        let id = |f: &File| f.metadata().map(|m| (m.dev(), m.ino())).ok();
        id(a).is_some() && id(a) == id(b)
    }
    pub struct Stage {
        dir: File,
        base: PathBuf,
        name: String,
        tmp: String,
        folder: File,
        files: Vec<(String, String)>,
        written: usize,
        published: bool,
    }
    impl Stage {
        pub fn start(base: &Path, name: &str, files: Vec<(String, String)>) -> Check<Self> {
            if !name_ok(name)
                || files.is_empty()
                || files.iter().any(|(n, data)| !name_ok(n) || data.is_empty())
            {
                return Err(DEST.into());
            }
            let dir = directory(base).map_err(|_| DEST)?;
            if at(&dir).join(name).try_exists().map_err(|_| DEST)? {
                return Err(DEST.into());
            }
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let tmp = format!(
                ".mnemonic-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let path = at(&dir).join(&tmp);
            DirBuilder::new()
                .mode(0o700)
                .create(&path)
                .map_err(|_| DEST)?;
            let folder = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
                .open(&path)
                .map_err(|_| DEST)?;
            Ok(Self {
                dir,
                base: base.into(),
                name: name.into(),
                tmp,
                folder,
                files,
                written: 0,
                published: false,
            })
        }
        fn ours(&self) -> bool {
            OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
                .open(at(&self.dir).join(&self.tmp))
                .is_ok_and(|f| same(&f, &self.folder))
        }
        pub fn advance(&mut self, #[cfg(feature = "test-hooks")] _interrupt: bool) -> Check<bool> {
            if let Some((name, text)) = self.files.get(self.written) {
                let mut f = OpenOptions::new()
                    .mode(0o600)
                    .create_new(true)
                    .write(true)
                    .open(at(&self.folder).join(name))
                    .map_err(|_| DEST)?;
                self.written += 1;
                f.write_all(text.as_bytes())
                    .and_then(|_| f.sync_all())
                    .map_err(|_| DEST)?;
                return Ok(false);
            }
            if !self.ours()
                || !directory(&self.base).is_ok_and(|d| same(&d, &self.dir))
                || self.folder.metadata().map_err(|_| DEST)?.mode() & 0o777 != 0o700
                || std::fs::read_dir(at(&self.folder))
                    .map_err(|_| DEST)?
                    .count()
                    != self.files.len()
            {
                return Err(DEST.into());
            }
            for (name, text) in &self.files {
                let file = OpenOptions::new()
                    .read(true)
                    .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                    .open(at(&self.folder).join(name))
                    .map_err(|_| DEST)?;
                let m = file.metadata().map_err(|_| DEST)?;
                if !m.is_file()
                    || m.nlink() != 1
                    || m.mode() & 0o777 != 0o600
                    || m.len() != text.len() as u64
                {
                    return Err(DEST.into());
                }
                let mut data = String::new();
                file.take(m.len() + 1)
                    .read_to_string(&mut data)
                    .map_err(|_| DEST)?;
                if data != *text {
                    return Err(DEST.into());
                }
            }
            self.folder.sync_all().map_err(|_| DEST)?;
            let fd = self.dir.as_raw_fd();
            let from = CString::new(self.tmp.as_str()).map_err(|_| DEST)?;
            let to = CString::new(self.name.as_str()).map_err(|_| DEST)?;
            // SAFETY: both strings are live, relative basenames and dir is held open.
            let rc = unsafe {
                libc::syscall(
                    libc::SYS_renameat2,
                    fd,
                    from.as_ptr(),
                    fd,
                    to.as_ptr(),
                    libc::RENAME_NOREPLACE,
                )
            };
            if rc != 0 {
                return Err(DEST.into());
            }
            self.published = true;
            #[cfg(feature = "test-hooks")]
            if _interrupt {
                return Err(format!(
                    "Saving interrupted. Check {} before retrying.",
                    self.base.join(&self.name).display()
                ));
            }
            if self.dir.sync_all().is_err()
                || !directory(&self.base.join(&self.name)).is_ok_and(|d| same(&d, &self.folder))
            {
                return Err(format!(
                    "Saving interrupted. Check {} before retrying.",
                    self.base.join(&self.name).display()
                ));
            }
            Ok(true)
        }
    }
    impl Drop for Stage {
        fn drop(&mut self) {
            if !self.published && self.ours() {
                for (name, _) in &self.files[..self.written] {
                    let _ = std::fs::remove_file(at(&self.folder).join(name));
                }
                let _ = std::fs::remove_dir(at(&self.dir).join(&self.tmp));
            }
        }
    }
}
#[cfg(not(target_os = "linux"))]
mod platform {
    use super::*;
    pub fn input(_: &Path) -> std::io::Result<(std::fs::File, (u64, u64))> {
        Err(std::io::ErrorKind::Unsupported.into())
    }
    pub struct Stage;
    impl Stage {
        pub fn start(_: &Path, _: &str, _: Vec<(String, String)>) -> Check<Self> {
            Err("Exclusive publication unavailable.".into())
        }
        pub fn advance(&mut self, #[cfg(feature = "test-hooks")] _interrupt: bool) -> Check<bool> {
            Err(DEST.into())
        }
    }
}
pub(super) use platform::Stage;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};
    #[test]
    fn occupied_name_and_links_block_the_whole_set() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let data = || vec![("one.mk1".into(), "first\n".into())];
        let target = base.join("set");
        fs::write(&target, b"existing").unwrap();
        assert!(Stage::start(base, "set", data()).is_err());
        symlink(&target, base.join("alias")).unwrap();
        assert!(Stage::start(base, "alias", data()).is_err());
        symlink(base, base.join("link")).unwrap();
        assert!(Stage::start(&base.join("link"), "other", data()).is_err());
        assert!(Source::read(&base.join("link/set")).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"existing");
    }
    #[test]
    fn raced_name_survives_final_rename_and_stage_is_removed() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let mut s =
            Stage::start(base, "out", vec![("key.mk1".into(), "example\n".into())]).unwrap();
        assert!(!s.advance(false).unwrap());
        fs::create_dir(base.join("out")).unwrap();
        assert!(s.advance(false).is_err());
        drop(s);
        assert!(base.join("out").is_dir());
        assert_eq!(fs::read_dir(base).unwrap().count(), 1);
    }
    #[test]
    fn flush_failure_preserves_the_whole_published_set() {
        let tmp = tempfile::tempdir().unwrap();
        let mut s = Stage::start(
            tmp.path(),
            "out",
            vec![("key.mk1".into(), "example\n".into())],
        )
        .unwrap();
        assert!(!s.advance(false).unwrap());
        assert!(s
            .advance(true)
            .unwrap_err()
            .starts_with("Saving interrupted."));
        drop(s);
        assert_eq!(
            fs::read_to_string(tmp.path().join("out/key.mk1")).unwrap(),
            "example\n"
        );
    }
}
