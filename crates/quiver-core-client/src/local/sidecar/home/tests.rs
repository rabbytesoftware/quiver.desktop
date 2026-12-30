use super::*;
use std::fs;
use std::sync::Mutex;
use tempfile::TempDir;

#[test]
fn resolve_binary_path_prefers_installed_core_when_present() {
    let home = TempDir::new().unwrap();
    let self_dir = home.path().join("self");
    fs::create_dir_all(&self_dir).unwrap();
    let installed_bin = self_dir.join(if cfg!(windows) {
        "quiver.exe"
    } else {
        "quiver"
    });
    fs::write(&installed_bin, b"fake binary").unwrap();

    let resolved = resolve_binary_path(home.path());

    assert_eq!(resolved, Some(installed_bin));
}

#[test]
fn resolve_binary_path_none_when_not_installed() {
    let home = TempDir::new().unwrap();

    let resolved = resolve_binary_path(home.path());

    assert_eq!(resolved, None);
}

fn quiver_home_env_lock() -> &'static Mutex<()> {
    static LOCK: std::sync::OnceLock<Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

#[test]
fn quiver_home_dir_prefers_the_env_var_override_when_set() {
    let _guard = quiver_home_env_lock()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    unsafe {
        std::env::set_var("QUIVER_HOME", "/tmp/quiver-home-dir-override-test");
    }

    let resolved = quiver_home_dir();

    unsafe {
        std::env::remove_var("QUIVER_HOME");
    }
    assert_eq!(
        resolved,
        PathBuf::from("/tmp/quiver-home-dir-override-test")
    );
}

#[test]
fn quiver_home_dir_falls_back_to_the_platform_default_when_unset() {
    let _guard = quiver_home_env_lock()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    unsafe {
        std::env::remove_var("QUIVER_HOME");
    }

    let resolved = quiver_home_dir();

    #[cfg(unix)]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
        assert_eq!(resolved, PathBuf::from(home).join(".quiver"));
    }
    #[cfg(windows)]
    {
        let user = std::env::var("USERNAME").unwrap_or_else(|_| "unknown".into());
        assert_eq!(
            resolved,
            PathBuf::from(format!(r"C:\Users\{user}\Documents\.quiver"))
        );
    }
}

#[test]
fn quiver_home_dir_falls_back_further_when_the_platform_env_var_is_also_unset() {
    let _guard = quiver_home_env_lock()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    unsafe {
        std::env::remove_var("QUIVER_HOME");
    }

    #[cfg(unix)]
    {
        let prior = std::env::var("HOME").ok();
        unsafe {
            std::env::remove_var("HOME");
        }

        let resolved = quiver_home_dir();

        unsafe {
            match &prior {
                Some(value) => std::env::set_var("HOME", value),
                None => std::env::remove_var("HOME"),
            }
        }
        assert_eq!(resolved, PathBuf::from("/tmp/.quiver"));
    }
    #[cfg(windows)]
    {
        let prior = std::env::var("USERNAME").ok();
        unsafe {
            std::env::remove_var("USERNAME");
        }

        let resolved = quiver_home_dir();

        unsafe {
            match &prior {
                Some(value) => std::env::set_var("USERNAME", value),
                None => std::env::remove_var("USERNAME"),
            }
        }
        assert_eq!(
            resolved,
            PathBuf::from(r"C:\Users\unknown\Documents\.quiver")
        );
    }
}

#[test]
fn effective_home_prefers_dev_home_over_a_real_self_installed_core() {
    let _guard = quiver_home_env_lock()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    let bin_name = if cfg!(windows) {
        "quiver.exe"
    } else {
        "quiver"
    };

    let dev_home = TempDir::new().unwrap();
    let dev_self_dir = dev_home.path().join("self");
    fs::create_dir_all(&dev_self_dir).unwrap();
    let dev_installed_bin = dev_self_dir.join(bin_name);
    fs::write(&dev_installed_bin, b"dev-scoped binary").unwrap();

    let real_home = TempDir::new().unwrap();
    let real_self_dir = real_home.path().join("self");
    fs::create_dir_all(&real_self_dir).unwrap();
    fs::write(real_self_dir.join(bin_name), b"real production binary").unwrap();
    unsafe {
        std::env::set_var("QUIVER_HOME", real_home.path());
    }

    let effective = effective_home(Some(dev_home.path()));

    unsafe {
        std::env::remove_var("QUIVER_HOME");
    }

    assert_eq!(
        effective,
        dev_home.path(),
        "a dev build must resolve the self-install check against its own \
			 checkout-scoped home, never the real one -- even when the real \
			 home also has a self-installed binary"
    );

    let resolved = resolve_binary_path(&effective);
    assert_eq!(
        resolved,
        Some(dev_installed_bin),
        "spawn must prefer the binary self-installed into the checkout's \
			 own home, not the real, unrelated production install"
    );
}

#[test]
fn effective_home_falls_back_to_quiver_home_dir_when_dev_home_is_none() {
    let _guard = quiver_home_env_lock()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    unsafe {
        std::env::set_var("QUIVER_HOME", "/tmp/quiver-effective-home-fallback-test");
    }

    let effective = effective_home(None);

    unsafe {
        std::env::remove_var("QUIVER_HOME");
    }

    assert_eq!(
        effective,
        PathBuf::from("/tmp/quiver-effective-home-fallback-test")
    );
}
