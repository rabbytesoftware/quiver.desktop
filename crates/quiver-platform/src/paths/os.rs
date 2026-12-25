#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    MacOs,
    Windows,
}

impl Os {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::{AppPaths, PathEnv, APP_IDENTIFIER};
    use super::*;
    use crate::Error;

    #[test]
    fn the_linux_desktop_entry_and_icons_are_named_by_the_app_identifier() {
        let entry = include_str!("../../../../installer/linux/com.rabbytesoftware.quiver.desktop");
        assert_eq!(APP_IDENTIFIER, "com.rabbytesoftware.quiver");
        assert!(entry.lines().any(|l| l == format!("Icon={APP_IDENTIFIER}")));
        assert!(entry
            .lines()
            .any(|l| l == format!("StartupWMClass={APP_IDENTIFIER}")));
        let largest = include_bytes!(
            "../../../../installer/icons/hicolor/512x512/apps/com.rabbytesoftware.quiver.png"
        );
        assert!(largest.starts_with(b"\x89PNG"));
    }

    fn env(os: Os) -> PathEnv {
        PathEnv {
            os,
            home: Some("/home/u".into()),
            xdg_data_home: None,
            xdg_state_home: None,
            appdata: Some(r"C:\Users\u\AppData\Roaming".into()),
            local_appdata: Some(r"C:\Users\u\AppData\Local".into()),
        }
    }

    #[test]
    fn the_identifier_stays_or_every_data_folder_is_lost() {
        assert_eq!(APP_IDENTIFIER, "com.rabbytesoftware.quiver");
    }

    #[test]
    fn linux_follows_xdg_with_home_fallbacks() {
        let p = AppPaths::from_env(&env(Os::Linux)).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new("/home/u/.local/share/com.rabbytesoftware.quiver")
        );
        assert_eq!(
            p.log_dir(),
            Path::new("/home/u/.local/state/com.rabbytesoftware.quiver")
        );

        let mut e = env(Os::Linux);
        e.xdg_data_home = Some("/x/data".into());
        e.xdg_state_home = Some("/x/state".into());
        let p = AppPaths::from_env(&e).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new("/x/data/com.rabbytesoftware.quiver")
        );
        assert_eq!(
            p.log_dir(),
            Path::new("/x/state/com.rabbytesoftware.quiver")
        );
    }

    #[test]
    fn a_state_folder_that_is_relative_is_ignored() {
        let mut e = env(Os::Linux);
        e.xdg_state_home = Some("state".into());
        assert_eq!(
            AppPaths::from_env(&e).unwrap().log_dir(),
            Path::new("/home/u/.local/state/com.rabbytesoftware.quiver")
        );
    }

    #[test]
    fn macos_uses_library_directories() {
        let p = AppPaths::from_env(&env(Os::MacOs)).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new("/home/u/Library/Application Support/com.rabbytesoftware.quiver")
        );
        assert_eq!(
            p.log_dir(),
            Path::new("/home/u/Library/Logs/com.rabbytesoftware.quiver")
        );
    }

    #[test]
    fn windows_uses_roaming_for_data_and_local_for_logs() {
        let p = AppPaths::from_env(&env(Os::Windows)).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new(r"C:\Users\u\AppData\Roaming").join(APP_IDENTIFIER)
        );
        assert_eq!(
            p.log_dir(),
            Path::new(r"C:\Users\u\AppData\Local")
                .join(APP_IDENTIFIER)
                .join("logs")
        );
    }

    #[test]
    fn a_missing_home_is_an_error_where_it_is_needed() {
        let mut e = env(Os::Linux);
        e.home = None;
        assert!(matches!(AppPaths::from_env(&e), Err(Error::NoHome)));
    }
}
