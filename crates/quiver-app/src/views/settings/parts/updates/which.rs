use quiver_state::domain::QUIVER_CORE_NAMESPACE;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Core,
}

impl Which {
    pub(super) fn namespace(self) -> &'static str {
        match self {
            Self::Core => QUIVER_CORE_NAMESPACE,
        }
    }

    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Core => "settings.core",
        }
    }
}
