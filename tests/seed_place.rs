//! Where the seed file lies (design/SPEC_gui_one_click_wallet.md §6), on
//! made-up mount tables and a made-up `/sys`.

use std::path::Path;

use mnemonic_gui::seed_place::{classify, SeedPlace};

/// The mounts of a small machine; the second field is the parent.
const MOUNTS: &str = "\
20 1 254:1 / / rw,relatime shared:1 - ext4 /dev/vda1 rw
21 20 0:25 / /run rw,nosuid shared:5 - tmpfs tmpfs rw,size=401232k,mode=755
30 21 0:40 / /run/seedbox/ram rw,relatime - tmpfs tmpfs rw,size=65536k,mode=700
31 21 253:0 / /run/seed rw,nosuid,nodev,noexec - ext4 /dev/mapper/seedbox rw
32 20 0:41 / /mnt/noswap rw - tmpfs tmpfs rw,noswap
33 20 0:42 / /mnt/plain rw master:2 shared:9 - tmpfs tmpfs rw,size=1024k
34 20 0:43 / /mnt/ramfs rw - ramfs ramfs rw
35 20 253:1 / /mnt/luks rw - ext4 /dev/mapper/luks rw
36 20 253:2 / /mnt/verity rw - ext4 /dev/mapper/verity rw
37 20 253:3 / /mnt/ondisk rw - ext4 /dev/mapper/ondisk rw
38 20 253:4 / /mnt/deleted rw - ext4 /dev/mapper/deleted rw
39 20 0:44 / /mnt/a\\040ram rw - tmpfs tmpfs rw
40 20 253:5 / /mnt/space rw - ext4 /dev/mapper/space rw
41 20 0:45 / /mnt/over rw - tmpfs tmpfs rw
42 41 254:2 / /mnt/over rw - ext4 /dev/vda2 rw
43 20 253:6 / /mnt/onover rw - ext4 /dev/mapper/onover rw
";

fn put(sys: &Path, rel: &str, text: &str) {
    let path = sys.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A mapping `mm` with `uuid` over `slave`, whose file is `backing`.
fn mapping(sys: &Path, mm: &str, uuid: &str, slave: &str, backing: Option<&str>) {
    put(sys, &format!("dev/block/{mm}/dm/uuid"), &format!("{uuid}\n"));
    std::fs::create_dir_all(sys.join(format!("dev/block/{mm}/slaves/{slave}"))).unwrap();
    if let Some(file) = backing {
        put(sys, &format!("block/{slave}/loop/backing_file"), &format!("{file}\n"));
    }
}

fn sys() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let s = dir.path();
    mapping(s, "253:0", "CRYPT-PLAIN-seedbox", "loop0", Some("/run/seedbox/ram/box"));
    mapping(s, "253:1", "CRYPT-LUKS2-0123-luks", "vda3", None);
    mapping(s, "253:2", "CRYPT-VERITY-0123-v", "loop1", Some("/run/seedbox/ram/v"));
    mapping(s, "253:3", "CRYPT-PLAIN-ondisk", "loop2", Some("/var/box"));
    mapping(s, "253:4", "CRYPT-PLAIN-deleted", "loop3", Some("/run/seedbox/ram/box (deleted)"));
    mapping(s, "253:5", "CRYPT-LUKS1-space", "loop4", Some("/mnt/a ram/box"));
    mapping(s, "253:6", "CRYPT-PLAIN-onover", "loop5", Some("/mnt/over/box"));
    dir
}

#[test]
fn places() {
    use SeedPlace::{Elsewhere, EncryptedRam, NoSwapRam, PlainRam};
    let dir = sys();
    for (name, id, want) in [
        ("the help text's folder", 31, EncryptedRam),
        ("tmpfs with noswap", 32, NoSwapRam),
        ("plain tmpfs", 33, PlainRam),
        ("ramfs", 34, NoSwapRam),
        ("ext4 on a disk", 20, Elsewhere),
        ("LUKS on a disk", 35, Elsewhere),
        ("a verity device over a loop on tmpfs", 36, Elsewhere),
        ("dm-crypt over a loop whose file is on ext4", 37, Elsewhere),
        ("a deleted backing file", 38, Elsewhere),
        ("a mount point with a space", 40, EncryptedRam),
        ("two mounts on one point: the last holds the file", 43, Elsewhere),
        ("an unknown id", 99, Elsewhere),
    ] {
        assert_eq!(classify(MOUNTS, id, dir.path()), want, "{name}");
    }
}

#[test]
fn two_slaves_are_not_the_help_texts_folder() {
    let dir = sys();
    std::fs::create_dir_all(dir.path().join("dev/block/253:0/slaves/loop9")).unwrap();
    assert_eq!(classify(MOUNTS, 31, dir.path()), SeedPlace::Elsewhere);
}

#[test]
fn only_the_unsafe_places_warn() {
    assert_eq!(SeedPlace::EncryptedRam.warning(), None);
    assert_eq!(SeedPlace::NoSwapRam.warning(), None);
    assert_eq!(
        SeedPlace::PlainRam.warning(),
        Some("Warning: the seed file is in RAM, but not encrypted. When memory runs short, Linux may write it to the disk. The ? button says how to make a safe place.")
    );
    assert_eq!(
        SeedPlace::Elsewhere.warning(),
        Some("Warning: the seed file is not in an encrypted RAM folder. It may stay readable on a disk, even after you delete it. The ? button says how to make a safe place.")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn look_at_a_path() {
    use mnemonic_gui::seed_place::{look, SeedStatus};
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("seed.txt");
    let mode = |m| std::fs::set_permissions(&file, std::fs::Permissions::from_mode(m)).unwrap();
    assert_eq!(look(&file), SeedStatus::Missing);
    std::fs::write(&file, "words\n").unwrap();
    mode(0o644);
    let others = format!(
        "Other users of this computer can read or change {0}. To mend that, run \"chmod 600 {0}\".",
        file.display()
    );
    assert_eq!(look(&file), SeedStatus::Refused(others));
    mode(0o600);
    assert!(matches!(look(&file), SeedStatus::Ready(_)));
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&file, &link).unwrap();
    assert_eq!(
        look(&link),
        SeedStatus::Refused("The seed file was refused: that is a symbolic link or junction; choose the file itself.".into())
    );
    assert_eq!(
        look(dir.path()),
        SeedStatus::Refused("The seed file was refused: that is not a regular file.".into())
    );
}
