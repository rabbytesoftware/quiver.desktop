use super::RowJob;
use crate::arrow_details::StatusGlyph;
use crate::domain::ArrowEntry;
use crate::library::placement::DropTarget;
use crate::namespace::bare_namespace;
use crate::tile::runs_a_method_at_rest;

const TOP_OF_A_ROW: f32 = 0.0;
const UNDER_A_ROW: f32 = 1.0;
const REPOSITORY_SEGMENT: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct ArrowRow {
    pub entry: ArrowEntry,
    pub folder: Option<String>,
    pub app: Option<String>,
    pub type_label: Option<String>,
    pub extensions: Vec<ArrowRow>,
    pub is_folded: bool,
    pub has_state: bool,
    pub job: Option<RowJob>,
}

impl ArrowRow {
    pub fn rows(&self) -> usize {
        match self.is_folded {
            true => 1,
            false => 1 + self.extensions.len(),
        }
    }

    pub fn is_draggable(&self) -> bool {
        self.app.is_none()
    }

    pub fn is_dim(&self) -> bool {
        let state = self.entry.state;
        self.job.is_none() && self.has_state && !state.is_installed() && !state.is_busy()
    }

    pub fn glyph(&self) -> StatusGlyph {
        if let Some(job) = &self.job {
            return job.glyph();
        }
        match runs_a_method_at_rest(&self.entry) {
            true => StatusGlyph::Busy,
            false => StatusGlyph::of(self.entry.state),
        }
    }

    pub fn drop_target(&self) -> DropTarget {
        let row = self.app.as_ref().unwrap_or(&self.entry.namespace).clone();
        match self.folder {
            Some(_) => DropTarget::FolderedRow(row),
            None => DropTarget::TopRow(row),
        }
    }

    pub fn earliest_landing(&self) -> f32 {
        match self.app {
            Some(_) => UNDER_A_ROW,
            None => TOP_OF_A_ROW,
        }
    }

    pub fn second_line(&self) -> String {
        let bare = bare_namespace(&self.entry.namespace);
        let about = self
            .type_label
            .as_deref()
            .or_else(|| bare.split('/').nth(REPOSITORY_SEGMENT))
            .unwrap_or(bare);
        match self.entry.version.as_str() {
            "" => about.to_owned(),
            version => format!("{about} · {version}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveRun, ArrowState, DownloadVerb};
    use crate::downloads::{CardJob, CardStage, DownloadFacts};
    use crate::library::fixtures::entry;

    fn row(namespace: &str) -> ArrowRow {
        ArrowRow {
            entry: entry(namespace, "Name"),
            folder: None,
            app: None,
            type_label: None,
            extensions: Vec::new(),
            is_folded: false,
            has_state: true,
            job: None,
        }
    }

    #[test]
    fn the_second_line_says_what_it_is_and_its_version() {
        let extension = ArrowRow {
            type_label: Some("Theme".into()),
            ..row("github.com/acme/dark@stable")
        };
        let mut unresolved = row("github.com/acme/blender@stable");
        unresolved.entry.version = String::new();
        for (row, expected) in [
            (row("github.com/acme/blender@stable"), "blender · v1"),
            (row("local"), "local · v1"),
            (extension, "Theme · v1"),
            (unresolved, "blender"),
        ] {
            assert_eq!(row.second_line(), expected);
        }
    }

    #[test]
    fn a_row_is_dim_only_once_its_state_is_known() {
        let mut row = row("a");
        row.entry.state = ArrowState::Absent;
        assert!(row.is_dim());
        row.has_state = false;
        assert!(!row.is_dim());
    }

    #[test]
    fn a_folded_row_counts_alone() {
        let app = |is_folded| ArrowRow {
            extensions: vec![row("x"), row("y")],
            is_folded,
            ..row("app")
        };
        assert_eq!([app(false), app(true)].map(|row| row.rows()), [3, 1]);
    }

    #[test]
    fn a_row_is_dim_until_its_arrow_is_installed_or_on_its_way() {
        for (state, expected) in [
            (ArrowState::Absent, true),
            (ArrowState::Removed, true),
            (ArrowState::Ready, false),
            (ArrowState::Installing, false),
        ] {
            let mut row = row("a");
            row.entry.state = state;
            assert_eq!(row.is_dim(), expected, "{state:?}");
        }
    }

    #[test]
    fn a_method_at_rest_is_busy_like_any_other_work() {
        let run = || Some(ActiveRun::default());
        for (state, active_run, expected) in [
            (ArrowState::Ready, None, StatusGlyph::Ready),
            (ArrowState::Ready, run(), StatusGlyph::Busy),
            (ArrowState::Outdated, None, StatusGlyph::UpdateAvailable),
            (ArrowState::Outdated, run(), StatusGlyph::Busy),
            (ArrowState::Running, run(), StatusGlyph::Running),
        ] {
            let mut row = row("a");
            (row.entry.state, row.entry.active_run) = (state, active_run);
            assert_eq!(row.glyph(), expected, "{state:?}");
        }
    }

    fn job(stage: CardStage) -> Option<RowJob> {
        Some(RowJob {
            card: CardJob {
                stage,
                verb: DownloadVerb::Update,
                waits_for: None,
            },
            facts: DownloadFacts::default(),
        })
    }

    #[test]
    fn a_job_goes_before_the_state_and_is_never_dim() {
        for (stage, expected) in [
            (CardStage::Downloading, StatusGlyph::Downloading),
            (CardStage::Paused, StatusGlyph::DownloadAtRest),
            (CardStage::Waiting, StatusGlyph::DownloadAtRest),
            (CardStage::Installing, StatusGlyph::Busy),
        ] {
            for state in [ArrowState::Absent, ArrowState::Outdated] {
                let mut row = row("a");
                (row.entry.state, row.job) = (state, job(stage));
                let told = (row.glyph(), row.is_dim());
                assert_eq!(told, (expected, false), "{stage:?} {state:?}");
            }
        }
    }

    #[test]
    fn a_drop_on_an_extension_lands_after_its_app() {
        let foldered = ArrowRow {
            folder: Some("f".into()),
            ..row("a")
        };
        let extension = ArrowRow {
            app: Some("app".into()),
            ..row("x")
        };
        for (row, target, draggable, earliest) in [
            (row("a"), DropTarget::TopRow("a".into()), true, 0.0),
            (foldered, DropTarget::FolderedRow("a".into()), true, 0.0),
            (extension, DropTarget::TopRow("app".into()), false, 1.0),
        ] {
            let told = (
                row.drop_target(),
                row.is_draggable(),
                row.earliest_landing(),
            );
            assert_eq!(told, (target, draggable, earliest));
        }
    }
}
