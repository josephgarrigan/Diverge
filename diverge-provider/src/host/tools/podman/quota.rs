//! The disk caps of the containers the provider runs, lifted when
//! they are done with.
//!
//! A container's disk is capped with `--storage-opt size=…`. Where
//! podman's storage is XFS with project quotas, its storage library
//! (`containers/storage`) gives each new layer directory a project id
//! and puts the cap on that id, and it never takes a cap off: when
//! the directory is removed, the id keeps its cap. The next podman to
//! make a directory gives it the lowest id above every one still in
//! use, which is often an id a removed container had, and asks for no
//! cap when it has none to set — a container made with no size named —
//! so the old cap stays, and that container runs out of space with the
//! disk nearly empty.
//!
//! The rules:
//!
//! 1. **A cap is lifted before its container is removed**, by
//!    [`lift_caps`]: while the container's directory is there, podman
//!    gives its id to nothing new. Two podmans started at the same
//!    moment can give one id to two layers, and then share its cap: it
//!    is lifted only once no other layer holds the id, by whichever of
//!    them is removed last.
//!    [`lift_caps`] does it.
//! 2. **At the provider's start, every cap left on an id of this
//!    store's that no layer holds is lifted**, by [`sweep_caps`]: what an
//!    earlier life, or a provider before this rule, left. Nothing else
//!    makes layers then.
//! 3. **Only this store's ids**: the range `containers/storage`
//!    allots it, from its overlay directory. Another store's, or a
//!    project an administrator set up on the same filesystem, is never
//!    touched. [`sweep_caps`] does it.
//! 4. **Where there are no project quotas, nothing happens**: another
//!    filesystem, XFS without them, or a host with a machine, whose
//!    storage is inside it. Every failure is quiet, as the removal
//!    beside it is: a cap that will not lift is no reason to keep a
//!    container.

/// The caps of the named containers lifted, each container still
/// there: rule 1. Call it before removing them.
pub async fn lift_caps(names: &[&str]) {
    #[cfg(target_os = "linux")]
    linux::lift(names).await;
    #[cfg(not(target_os = "linux"))]
    let _ = names;
}

/// Every cap left on an id of this store's that no layer holds,
/// lifted: rule 2. Call it at the start, before anything makes a
/// layer.
pub async fn sweep_caps() {
    #[cfg(target_os = "linux")]
    linux::sweep().await;
}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashSet;
    use std::ffi::CString;
    use std::fs::File;
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::MetadataExt as _;
    use std::os::unix::io::AsRawFd as _;
    use std::path::{Path, PathBuf};

    use crate::host::tools::podman::command;
    use crate::host::tools::capture;

    /// How many ids `containers/storage` allots each store:
    /// `projectIDsAllocatedPerQuotaHome`.
    const PER_STORE: u64 = 10000;

    /// `FS_IOC_FSGETXATTR`: `_IOR('X', 31, struct fsxattr)`.
    const FS_IOC_FSGETXATTR: libc::c_ulong = 0x801C_581F;

    /// `QCMD(Q_XSETPQLIM, PRJQUOTA)`.
    const SET_LIMITS: libc::c_int = (0x5804 << 8) | 2;
    /// `QCMD(Q_XGETNEXTQUOTA, PRJQUOTA)`.
    const NEXT_QUOTA: libc::c_int = (0x5809 << 8) | 2;

    /// `FS_DQUOT_VERSION`.
    const VERSION: i8 = 1;
    /// `FS_PROJ_QUOTA`.
    const PROJECT: i8 = 2;
    /// `FS_DQ_ISOFT | FS_DQ_IHARD | FS_DQ_BSOFT | FS_DQ_BHARD`: every
    /// limit `containers/storage` sets.
    const LIMITS: u16 = 0b1111;

    /// `struct fsxattr`.
    #[repr(C)]
    #[derive(Default)]
    struct FsXattr {
        xflags: u32,
        extsize: u32,
        nextents: u32,
        projid: u32,
        cowextsize: u32,
        pad: [u8; 8],
    }

    /// `struct fs_disk_quota`.
    #[repr(C)]
    #[derive(Default)]
    struct DiskQuota {
        version: i8,
        flags: i8,
        fieldmask: u16,
        id: u32,
        blk_hardlimit: u64,
        blk_softlimit: u64,
        ino_hardlimit: u64,
        ino_softlimit: u64,
        bcount: u64,
        icount: u64,
        itimer: i32,
        btimer: i32,
        iwarns: u16,
        bwarns: u16,
        itimer_hi: i8,
        btimer_hi: i8,
        rtbtimer_hi: i8,
        padding2: i8,
        rtb_hardlimit: u64,
        rtb_softlimit: u64,
        rtbcount: u64,
        rtbtimer: i32,
        rtbwarns: u16,
        padding3: i16,
        padding4: [u8; 8],
    }

    /// The store's overlay directory, where every layer's directory
    /// is: `<root>/overlay`.
    fn home() -> Option<PathBuf> {
        command::STORAGE.get().map(|storage| storage.join("overlay"))
    }

    /// The device `containers/storage` makes beside its layers for
    /// its own quota calls, as a C string: there only where it found
    /// project quotas.
    fn device(home: &Path) -> Option<CString> {
        let path = home.join("backingFsBlockDev");
        std::fs::symlink_metadata(&path).ok()?;
        CString::new(path.as_os_str().as_bytes()).ok()
    }

    /// The project id of a directory, or `None` where there is none
    /// to read: not XFS, or not there.
    fn project(dir: &Path) -> Option<u32> {
        let file = File::open(dir).ok()?;
        let mut attributes = FsXattr::default();
        // SAFETY: the descriptor is open for the call, and the ioctl
        // writes one `struct fsxattr`, which `attributes` is.
        let done = unsafe { libc::ioctl(file.as_raw_fd(), FS_IOC_FSGETXATTR as _, &mut attributes as *mut FsXattr) };
        (done == 0).then_some(attributes.projid)
    }

    /// The first id of the store's range, as `containers/storage`
    /// computes it in `NewControl`: the overlay directory's own
    /// project id, or, where it has none, one drawn from its inode
    /// (`generateUniqueProjectID`). Its layers' ids are above it.
    fn first(home: &Path) -> Option<u32> {
        match project(home)? {
            0 => Some(drawn(std::fs::metadata(home).ok()?.ino())),
            id => Some(id),
        }
    }

    /// `generateUniqueProjectID`'s id for an inode.
    pub(super) fn drawn(inode: u64) -> u32 {
        (PER_STORE + inode.wrapping_mul(PER_STORE) % (u64::from(u32::MAX) - PER_STORE)) as u32
    }

    /// Whether an id is one of the store's layers': above the first,
    /// and within the range allotted it.
    pub(super) fn ours(first: u32, id: u32) -> bool {
        id > first && u64::from(id) <= u64::from(first) + PER_STORE
    }

    /// Every limit on the id set to none.
    fn unlimit(device: &CString, id: u32) -> bool {
        let mut quota = DiskQuota { version: VERSION, flags: PROJECT, fieldmask: LIMITS, id, ..DiskQuota::default() };
        // SAFETY: the device's name lives for the call, and the call
        // reads one `struct fs_disk_quota`, which `quota` is.
        let done = unsafe { libc::quotactl(SET_LIMITS, device.as_ptr(), id as libc::c_int, (&mut quota as *mut DiskQuota).cast()) };
        done == 0
    }

    /// The first id from `from` up that has a quota record, with
    /// whether it holds a limit; `None` past the last.
    fn next(device: &CString, from: u32) -> Option<(u32, bool)> {
        let mut quota = DiskQuota::default();
        // SAFETY: as in `unlimit`; the call writes one
        // `struct fs_disk_quota`.
        let done = unsafe { libc::quotactl(NEXT_QUOTA, device.as_ptr(), from as libc::c_int, (&mut quota as *mut DiskQuota).cast()) };
        if done != 0 {
            return None;
        }
        let limited = quota.blk_hardlimit != 0 || quota.blk_softlimit != 0 || quota.ino_hardlimit != 0 || quota.ino_softlimit != 0;
        Some((quota.id, limited))
    }

    /// Whether a layer other than `layer` holds the id: rule 1's
    /// shared id. Where the store cannot be read, it is taken to.
    fn held_elsewhere(home: &Path, layer: &Path, id: u32) -> bool {
        let Ok(entries) = std::fs::read_dir(home) else { return true };
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path() != layer && entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .any(|entry| project(&entry.path()) == Some(id))
    }

    /// Rule 1.
    pub async fn lift(names: &[&str]) {
        let Some(home) = home() else { return };
        let Some(device) = device(&home) else { return };
        let Some(first) = first(&home) else { return };
        for name in names {
            let Ok(upper) = capture("podman", command(["container", "inspect", "--format", "{{.GraphDriver.Data.UpperDir}}", name])).await else {
                continue;
            };
            let Some(layer) = Path::new(upper.trim()).parent().map(Path::to_path_buf) else { continue };
            if layer.parent() != Some(home.as_path()) {
                continue;
            }
            if let Some(id) = project(&layer)
                && ours(first, id)
                && !held_elsewhere(&home, &layer, id)
            {
                unlimit(&device, id);
            }
        }
    }

    /// Rule 2.
    pub async fn sweep() {
        let _ = tokio::task::spawn_blocking(|| {
            let home = home()?;
            let device = device(&home)?;
            let first = first(&home)?;
            let held: HashSet<u32> = std::fs::read_dir(&home)
                .ok()?
                .filter_map(Result::ok)
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                .filter_map(|entry| project(&entry.path()))
                .collect();
            let mut from = first.checked_add(1)?;
            while let Some((id, limited)) = next(&device, from) {
                if !ours(first, id) {
                    break;
                }
                if limited && !held.contains(&id) {
                    unlimit(&device, id);
                }
                from = id.checked_add(1)?;
            }
            Some(())
        })
        .await;
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::linux::{drawn, ours};

    #[test]
    fn the_range_is_the_one_containers_storage_draws() {
        // An overlay directory of inode 132, as on a store seen with
        // layers at 1330001 and up.
        assert_eq!(drawn(132), 1_330_000);
        // The arithmetic wraps as Go's does, and stays below 2^32.
        assert!(drawn(u64::MAX) >= 10000);
    }

    #[test]
    fn only_the_stores_own_ids() {
        assert!(!ours(1_330_000, 1_330_000));
        assert!(ours(1_330_000, 1_330_001));
        assert!(ours(1_330_000, 1_340_000));
        assert!(!ours(1_330_000, 1_340_001));
        assert!(!ours(1_330_000, 5));
    }
}
