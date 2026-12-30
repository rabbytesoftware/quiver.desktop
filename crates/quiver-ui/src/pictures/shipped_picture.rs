#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShippedPicture {
    QuiverBanner,
    QuiverIcon,
}

impl ShippedPicture {
    pub(crate) const ALL: [Self; 2] = [Self::QuiverBanner, Self::QuiverIcon];

    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::QuiverBanner => "pictures/quiver-banner.svg",
            Self::QuiverIcon => "pictures/quiver-icon.svg",
        }
    }

    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            Self::QuiverBanner => include_bytes!("../../../../docs/quiver-banner.svg"),
            Self::QuiverIcon => include_bytes!("../../../../docs/quiver-icon.svg"),
        }
    }
}
