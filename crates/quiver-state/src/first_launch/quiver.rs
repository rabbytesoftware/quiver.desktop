use super::own_arrow::OwnArrow;
use super::{FirstLaunch, INSTALL_STEPS, QUIVER_BANNER, QUIVER_ICON};
use crate::arrow_details::banner::{Action, ActionRow, ProgressBlock};
use crate::arrow_details::page::MetaRow;
use crate::arrow_details::steps::StepTitle;
use crate::domain::{ArrowDetail, ArrowEntry, ArrowMedia, ArrowState, QUIVER_DESKTOP_NAMESPACE};
use crate::downloads::JobStep;
use crate::i18n::{
    en::{design, home as text},
    Translator,
};
use crate::namespace::address_of;
use crate::sidebar::RowLine;

impl FirstLaunch {
    pub fn entry(
        self,
        tr: &Translator,
    ) -> ArrowEntry {
        ArrowEntry {
            namespace: QUIVER_DESKTOP_NAMESPACE.into(),
            name: tr.t(text::FIRST_LAUNCH_NAME),
            description: tr.t(text::FIRST_LAUNCH_ABOUT),
            icon: Some(QUIVER_ICON.into()),
            banner: Some(QUIVER_BANNER.into()),
            state: match self {
                Self::Waiting => ArrowState::Absent,
                Self::Installing { .. } => ArrowState::Installing,
                Self::Over => ArrowState::Ready,
            },
            ..ArrowEntry::default()
        }
    }

    pub fn detail(
        self,
        tr: &Translator,
    ) -> ArrowDetail {
        let entry = self.entry(tr);
        let own = OwnArrow::shipped();
        ArrowDetail {
            namespace: entry.namespace,
            name: entry.name,
            description: entry.description,
            state: entry.state,
            media: ArrowMedia {
                icon: entry.icon,
                banner: entry.banner,
            },
            resolved_ref: tr.t(text::FIRST_LAUNCH_VERSION),
            readme: Some(own.readme),
            tags: own.tags,
            license: own.license,
            url: own.url,
            maintainers: own.maintainers,
            variables: own.variables,
            targets: own.targets,
            ..ArrowDetail::default()
        }
    }

    pub fn row_line(
        self,
        tr: &Translator,
    ) -> RowLine {
        let Self::Installing { steps_done } = self else {
            let version = tr.t(text::FIRST_LAUNCH_VERSION);
            return RowLine::Address(address_of(QUIVER_DESKTOP_NAMESPACE, &version));
        };
        RowLine::Words(step_after(steps_done, tr).title.read(tr))
    }

    pub fn action_row(
        self,
        tr: &Translator,
    ) -> ActionRow {
        ActionRow {
            main: (self == Self::Waiting).then_some(Action::Install),
            block: self.progress(tr),
            ..ActionRow::default()
        }
    }

    pub fn meta_row(
        self,
        whole: MetaRow,
    ) -> MetaRow {
        MetaRow {
            has_settings: whole.has_settings && self != Self::Waiting,
            can_inspect: false,
            ..whole
        }
    }

    fn progress(
        self,
        tr: &Translator,
    ) -> Option<ProgressBlock> {
        let Self::Installing { steps_done } = self else {
            return None;
        };
        let step = step_after(steps_done, tr);
        let line = step.text(tr);
        Some(ProgressBlock {
            verb: tr.t(design::VERB_INSTALLING),
            details: line.clone(),
            line,
            share: Some(steps_done as f32 / step.total as f32),
            ..ProgressBlock::default()
        })
    }
}

fn step_after(
    steps_done: usize,
    tr: &Translator,
) -> JobStep {
    let total = INSTALL_STEPS.len();
    let index = steps_done.min(total - 1);
    JobStep {
        number: index + 1,
        total,
        title: StepTitle::Own(tr.t(INSTALL_STEPS[index])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;

    #[test]
    fn the_page_offers_the_install_and_then_shows_its_steps() {
        let tr = Translator::new(Locale::En);
        let step = |line: &str, share| ActionRow {
            block: Some(ProgressBlock {
                verb: "Installing".into(),
                line: line.into(),
                details: line.into(),
                share: Some(share),
                ..ProgressBlock::default()
            }),
            ..ActionRow::default()
        };
        let install = ActionRow {
            main: Some(Action::Install),
            ..ActionRow::default()
        };
        for (now, expected) in [
            (FirstLaunch::Waiting, install),
            (
                FirstLaunch::Installing { steps_done: 0 },
                step("1/4 - Fetch release", 0.0),
            ),
            (
                FirstLaunch::Installing { steps_done: 1 },
                step("2/4 - Verify checksum", 0.25),
            ),
            (
                FirstLaunch::Installing { steps_done: 3 },
                step("4/4 - Register", 0.75),
            ),
            (
                FirstLaunch::Installing { steps_done: 4 },
                step("4/4 - Register", 1.0),
            ),
            (FirstLaunch::Over, ActionRow::default()),
        ] {
            assert_eq!(now.action_row(&tr), expected, "{now:?}");
        }
    }

    #[test]
    fn settings_come_with_the_install_and_nothing_can_be_inspected() {
        let whole = MetaRow {
            tags: vec!["quiver".into()],
            has_settings: true,
            can_inspect: true,
            ..MetaRow::default()
        };
        for (now, has_settings) in [
            (FirstLaunch::Waiting, false),
            (FirstLaunch::Installing { steps_done: 0 }, true),
        ] {
            let expected = MetaRow {
                has_settings,
                can_inspect: false,
                ..whole.clone()
            };
            assert_eq!(now.meta_row(whole.clone()), expected, "{now:?}");
        }
    }

    #[test]
    fn the_row_and_the_page_show_the_same_arrow() {
        let tr = Translator::new(Locale::En);
        let now = FirstLaunch::Installing { steps_done: 0 };
        let expected = ArrowEntry {
            namespace: "github.com/rabbytesoftware/quiver.desktop".into(),
            name: "Quiver".into(),
            description: "A truly decentralized, cross-platform, open-source application store."
                .into(),
            icon: Some(QUIVER_ICON.into()),
            banner: Some(QUIVER_BANNER.into()),
            state: ArrowState::Installing,
            ..ArrowEntry::default()
        };
        let detail = now.detail(&tr);
        assert_eq!(now.entry(&tr), expected);
        assert_eq!(
            (
                detail.namespace,
                detail.name,
                detail.description,
                detail.state
            ),
            (
                expected.namespace,
                expected.name,
                expected.description,
                expected.state
            )
        );
    }

    #[test]
    fn its_row_says_the_step_and_else_its_address() {
        let tr = Translator::new(Locale::En);
        let address = "github.com/rabbytesoftware/quiver.desktop@latest";
        let step = |index: usize| RowLine::Words(tr.t(INSTALL_STEPS[index]));
        for (now, expected) in [
            (FirstLaunch::Waiting, RowLine::Address(address.into())),
            (FirstLaunch::Installing { steps_done: 0 }, step(0)),
            (FirstLaunch::Installing { steps_done: 4 }, step(3)),
            (FirstLaunch::Over, RowLine::Address(address.into())),
        ] {
            assert_eq!(now.row_line(&tr), expected, "{now:?}");
        }
    }
}
