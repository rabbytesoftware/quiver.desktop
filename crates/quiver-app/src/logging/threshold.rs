use log::{LevelFilter, Metadata};

const VARIABLE: &str = "QUIVER_LOG";
const DEBUG: &str = "debug";
const OURS: &str = "quiver";
const OF_OTHERS: LevelFilter = LevelFilter::Warn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Threshold {
    ours: LevelFilter,
}

impl Threshold {
    pub fn from_environment() -> Self {
        Self::named(std::env::var(VARIABLE).ok().as_deref())
    }

    pub fn named(name: Option<&str>) -> Self {
        let ours = match name {
            Some(DEBUG) => LevelFilter::Debug,
            _ => LevelFilter::Info,
        };
        Self { ours }
    }

    pub(super) fn most(self) -> LevelFilter {
        self.ours
    }

    pub(super) fn keeps(
        self,
        metadata: &Metadata,
    ) -> bool {
        let least = match metadata.target().starts_with(OURS) {
            true => self.ours,
            false => OF_OTHERS,
        };
        metadata.level() <= least
    }
}

#[cfg(test)]
mod tests {
    use log::Level;

    use super::*;

    fn kept(
        name: Option<&str>,
        target: &str,
    ) -> Vec<Level> {
        let threshold = Threshold::named(name);
        Level::iter()
            .filter(|level| {
                let metadata = Metadata::builder().level(*level).target(target).build();
                threshold.keeps(&metadata)
            })
            .collect()
    }

    #[test]
    fn quiver_s_own_lines_start_at_info_and_those_of_others_at_warning() {
        let warnings = vec![Level::Error, Level::Warn];
        let infos = vec![Level::Error, Level::Warn, Level::Info];
        let debugs = vec![Level::Error, Level::Warn, Level::Info, Level::Debug];
        for (name, target, wanted) in [
            (None, "quiver_state::library", &infos),
            (None, "quiver", &infos),
            (None, "gpui::window", &warnings),
            (Some("loud"), "quiver_app::app", &infos),
            (Some("debug"), "quiver_app::app", &debugs),
            (Some("debug"), "hyper::client", &warnings),
        ] {
            assert_eq!(&kept(name, target), wanted, "{name:?} {target}");
        }
    }
}
