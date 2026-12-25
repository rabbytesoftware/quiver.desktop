use std::io;
use std::path::Path;

#[cfg(target_os = "macos")]
const DOWNLOADED_BY_A_BROWSER: &str = "0081";

#[cfg(target_os = "macos")]
pub(super) fn mark_as_from_the_web(file: &Path) -> io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt as _;
    use std::time::SystemTime;

    let file = CString::new(file.as_os_str().as_bytes())?;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let mark = format!("{DOWNLOADED_BY_A_BROWSER};{:08x};Quiver;", now.as_secs());
    let marked = unsafe {
        libc::setxattr(
            file.as_ptr(),
            c"com.apple.quarantine".as_ptr(),
            mark.as_ptr().cast(),
            mark.len(),
            0,
            0,
        )
    };
    if marked != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(windows)]
pub(super) fn mark_as_from_the_web(file: &Path) -> io::Result<()> {
    let mut stream = file.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    std::fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n")
}

#[cfg(test)]
#[cfg(target_os = "macos")]
mod tests {
    use std::process::Command;

    use super::*;

    #[test]
    fn a_file_carries_the_mark_of_the_system() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("a file.txt");
        std::fs::write(&file, "text").unwrap();
        mark_as_from_the_web(&file).unwrap();
        let read = Command::new("/usr/bin/xattr")
            .args(["-p", "com.apple.quarantine"])
            .arg(&file)
            .output()
            .unwrap();
        let mark = String::from_utf8(read.stdout).unwrap();
        assert!(mark.starts_with("0081;"), "{mark}");
        assert!(mark.trim_end().ends_with(";Quiver;"), "{mark}");
    }
}

#[cfg(test)]
#[cfg(windows)]
mod tests {
    use super::*;

    #[test]
    fn a_file_carries_the_mark_of_the_system() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("a file.txt");
        std::fs::write(&file, "text").unwrap();
        mark_as_from_the_web(&file).unwrap();
        let mark = std::fs::read_to_string(home.path().join("a file.txt:Zone.Identifier"));
        assert_eq!(mark.unwrap(), "[ZoneTransfer]\r\nZoneId=3\r\n");
        assert_eq!(std::fs::read_to_string(file).unwrap(), "text");
    }
}
