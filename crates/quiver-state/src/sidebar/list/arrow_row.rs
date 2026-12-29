use super::{RowJob, RowLine};
use crate::arrow_details::StatusGlyph;
use crate::domain::ArrowEntry;
use crate::downloads::JobStep;
use crate::i18n::Translator;
use crate::library::placement::DropTarget;
use crate::tile::runs_a_method_at_rest;

const TOP_OF_A_ROW: f32 = 0.0;
const UNDER_A_ROW: f32 = 1.0;

#[derive(Clone, Debug, PartialEq)]
pub struct ArrowRow {
    pub entry: ArrowEntry,
    pub folder: Option<String>,
    pub app: Option<String>,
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

    pub fn line_at_rest(&self) -> RowLine {
        RowLine::Address(self.entry.namespace.clone())
    }

    pub fn line_at_work(
        &self,
        tr: &Translator,
    ) -> Option<RowLine> {
        let Some(job) = &self.job else {
            return self.step(tr);
        };
        let line = job.line(tr).or_else(|| self.step(tr));
        Some(line.unwrap_or_else(|| self.line_at_rest()))
    }

    fn step(
        &self,
        tr: &Translator,
    ) -> Option<RowLine> {
        let run = match self.glyph() {
            StatusGlyph::Busy => &self.entry.active_run,
            _ => &self.entry.beside_run,
        };
        let step = JobStep::of(run.as_ref()?)?;
        Some(RowLine::Words(step.title.read(tr)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_step, ActiveRun, ArrowState, DownloadVerb, StepStatus};
    use crate::downloads::{CardJob, CardStage, DownloadFacts};
    use crate::library::fixtures::entry;
    use crate::tile::{build_tile, TileBadge, TileBadgeKind, TileInput};

    fn row(namespace: &str) -> ArrowRow {
        ArrowRow {
            entry: entry(namespace, "Name"),
            folder: None,
            app: None,
            extensions: Vec::new(),
            is_folded: false,
            has_state: true,
            job: None,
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
    fn a_job_that_waits_for_another_arrow_stands_still_in_the_row_and_on_the_card() {
        for (waits_for, words, glyph) in [
            (
                Some("Java"),
                TileBadge {
                    kind: TileBadgeKind::Job(waiting_card(Some("Java"))),
                    glyph: None,
                },
                StatusGlyph::DownloadAtRest,
            ),
            (
                None,
                TileBadge {
                    kind: TileBadgeKind::Updating,
                    glyph: Some(StatusGlyph::Busy),
                },
                StatusGlyph::Busy,
            ),
        ] {
            let card = waiting_card(waits_for);
            let mut row = working(CardStage::Installing, DownloadFacts::default());
            if let Some(job) = &mut row.job {
                job.card = card.clone();
            }
            let tile = TileInput {
                state: Some(ArrowState::Outdated),
                user_installed: true,
                job: Some(card),
                ..TileInput::arrow("github.com/a/b@stable", "B")
            };
            assert_eq!((row.glyph(), build_tile(&tile).badge), (glyph, Some(words)));
        }
    }

    fn waiting_card(waits_for: Option<&str>) -> CardJob {
        CardJob {
            stage: CardStage::Installing,
            verb: DownloadVerb::Update,
            waits_for: waits_for.map(Into::into),
        }
    }

    fn received(
        received: u64,
        total: Option<u64>,
    ) -> DownloadFacts {
        DownloadFacts {
            received,
            total,
            ..DownloadFacts::default()
        }
    }

    fn working(
        stage: CardStage,
        facts: DownloadFacts,
    ) -> ArrowRow {
        let job = job(stage).map(|job| RowJob { facts, ..job });
        ArrowRow {
            job,
            ..row("github.com/acme/game@stable")
        }
    }

    fn stepping(
        row: ArrowRow,
        titles: &[&str],
    ) -> ArrowRow {
        let step = |title: &&str| example_step(0, title, StepStatus::Running);
        let entry = ArrowEntry {
            active_run: Some(ActiveRun {
                steps: titles.iter().map(step).collect(),
                ..ActiveRun::default()
            }),
            ..row.entry
        };
        ArrowRow { entry, ..row }
    }

    fn at(
        state: ArrowState,
        titles: &[&str],
    ) -> ArrowRow {
        let mut row = stepping(row("a"), titles);
        row.entry.state = state;
        row
    }

    fn beside(mut row: ArrowRow) -> ArrowRow {
        row.entry.beside_run = row.entry.active_run.take();
        row
    }

    #[test]
    fn a_job_says_how_far_it_is_or_what_it_waits_for() {
        let share = |fraction, percent: &str| {
            let percent = percent.to_owned();
            Some(RowLine::Share { fraction, percent })
        };
        let words = |words: &str| Some(RowLine::Words(words.into()));
        let mut held = working(CardStage::Installing, DownloadFacts::default());
        if let Some(job) = &mut held.job {
            job.card.waits_for = Some("Java".into());
        }
        for (row, expected) in [
            (
                working(CardStage::Downloading, received(5, Some(100))),
                share(0.05, "5%"),
            ),
            (
                working(CardStage::Downloading, received(100, Some(100))),
                share(1.0, "100%"),
            ),
            (
                working(CardStage::Paused, received(50, Some(100))),
                share(0.5, "50%"),
            ),
            (
                working(CardStage::Downloading, received(2_000_000, None)),
                words("2.0 MB"),
            ),
            (
                working(CardStage::Paused, received(2_000_000, None)),
                words("2.0 MB"),
            ),
            (
                working(CardStage::Waiting, received(0, Some(100))),
                words("Waiting"),
            ),
            (stepping(held, &["Unpack"]), words("Waiting")),
        ] {
            let found = row.line_at_work(&Translator::default());
            assert_eq!(found, expected, "{:?}", row.job);
        }
    }

    #[test]
    fn what_runs_steps_says_the_title_of_its_step_alone() {
        let words = |words: &str| Some(RowLine::Words(words.into()));
        let installing = || working(CardStage::Installing, DownloadFacts::default());
        let address = RowLine::Address("github.com/acme/game@stable".into());
        for (row, expected) in [
            (
                stepping(installing(), &["Unpack", "Start"]),
                words("Unpack"),
            ),
            (stepping(installing(), &[]), Some(address.clone())),
            (installing(), Some(address)),
            (at(ArrowState::Uninstalling, &["Delete"]), words("Delete")),
            (at(ArrowState::Uninstalling, &[]), None),
            (at(ArrowState::Ready, &["Back up"]), words("Back up")),
            (at(ArrowState::Running, &["Listen"]), None),
            (
                beside(at(ArrowState::Running, &["Back up"])),
                words("Back up"),
            ),
        ] {
            let found = row.line_at_work(&Translator::default());
            assert_eq!(found, expected, "{:?}", row.entry.state);
        }
    }

    #[test]
    fn at_rest_a_row_has_no_line_of_work_and_its_whole_address() {
        let row = row("gitlab.com/acme/tools/game@feat/x");
        assert_eq!(row.line_at_work(&Translator::default()), None);
        let address = "gitlab.com/acme/tools/game@feat/x".to_owned();
        assert_eq!(row.line_at_rest(), RowLine::Address(address));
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
