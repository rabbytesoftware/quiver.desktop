#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformFamily {
    Linux,
    MacOs,
    Windows,
}

impl PlatformFamily {
    pub const ALL: [Self; 3] = [Self::Linux, Self::MacOs, Self::Windows];

    pub fn builds(
        self,
        platform: &str,
    ) -> bool {
        platform.split('/').next() == Some(self.wire_name())
    }

    pub(crate) fn wire_name(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::MacOs => "darwin",
            Self::Windows => "windows",
        }
    }
}
