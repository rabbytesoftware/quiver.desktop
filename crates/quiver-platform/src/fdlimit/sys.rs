use super::Limits;

#[cfg(unix)]
pub fn get_rlimit() -> Result<Limits, String> {
    let mut lim = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut lim) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(Limits {
        soft: lim.rlim_cur,
        hard: lim.rlim_max,
    })
}

#[cfg(unix)]
pub fn set_rlimit(target: u64) -> Result<(), String> {
    let mut lim = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut lim) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    lim.rlim_cur = target as libc::rlim_t;
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &lim) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn max_files_per_proc() -> u64 {
    const DEFAULT: u64 = 61_440;

    let name = c"kern.maxfilesperproc";
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    let rc = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            std::ptr::addr_of_mut!(value).cast::<libc::c_void>(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc == 0 && value > 0 {
        value as u64
    } else {
        DEFAULT
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn max_files_per_proc() -> u64 {
    u64::MAX
}
