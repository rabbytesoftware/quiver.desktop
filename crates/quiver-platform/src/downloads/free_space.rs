use std::io;
use std::path::Path;

#[cfg(unix)]
pub(super) fn free_space(folder: &Path) -> io::Result<u64> {
    use std::ffi::CString;
    use std::mem::MaybeUninit;
    use std::os::unix::ffi::OsStrExt as _;

    let folder = CString::new(folder.as_os_str().as_bytes())?;
    let mut disk = MaybeUninit::<libc::statvfs>::uninit();
    if unsafe { libc::statvfs(folder.as_ptr(), disk.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let disk = unsafe { disk.assume_init() };
    Ok(bytes(disk.f_bavail, disk.f_frsize))
}

#[cfg(unix)]
fn bytes(
    blocks: impl Into<u64>,
    of_one: impl Into<u64>,
) -> u64 {
    blocks.into().saturating_mul(of_one.into())
}

#[cfg(windows)]
pub(super) fn free_space(folder: &Path) -> io::Result<u64> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let mut free = 0;
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(folder), Some(&mut free), None, None) }?;
    Ok(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_has_the_space_of_its_disk_and_a_missing_one_none() {
        let home = tempfile::tempdir().unwrap();
        assert!(free_space(home.path()).unwrap() > 0);
        assert!(free_space(&home.path().join("missing")).is_err());
    }
}
