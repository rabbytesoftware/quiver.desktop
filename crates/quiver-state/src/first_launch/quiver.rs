use super::{FirstLaunch, INSTALL_STEPS, QUIVER_BANNER, QUIVER_ICON};
use crate::arrow_details::banner::{Action, ActionRow, ProgressBlock};
use crate::domain::{ArrowDetail, ArrowEntry, ArrowMedia, ArrowState, QUIVER_DESKTOP_NAMESPACE};
use crate::i18n::{
    en::{design, home as text},
    Translator,
};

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
        ArrowDetail {
            namespace: entry.namespace,
            name: entry.name,
            description: entry.description,
            state: entry.state,
            media: ArrowMedia {
                icon: entry.icon,
                banner: entry.banner,
            },
            ..ArrowDetail::default()
        }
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

    fn progress(
        self,
        tr: &Translator,
    ) -> Option<ProgressBlock> {
        let Self::Installing { steps_done } = self else {
            return None;
        };
        let step = INSTALL_STEPS.get(steps_done).or(INSTALL_STEPS.last())?;
        Some(ProgressBlock {
            verb: tr.t(design::VERB_INSTALLING),
            line: tr.t(*step),
            details: tr.t(*step),
            share: Some(steps_done as f32 / INSTALL_STEPS.len() as f32),
            ..ProgressBlock::default()
        })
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
                step("Fetch release", 0.0),
            ),
            (
                FirstLaunch::Installing { steps_done: 3 },
                step("Register", 0.75),
            ),
            (
                FirstLaunch::Installing { steps_done: 4 },
                step("Register", 1.0),
            ),
            (FirstLaunch::Over, ActionRow::default()),
        ] {
            assert_eq!(now.action_row(&tr), expected, "{now:?}");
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
}
