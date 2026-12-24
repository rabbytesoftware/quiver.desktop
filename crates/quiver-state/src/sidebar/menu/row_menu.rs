use super::{ArrowMenu, MenuLine};
use crate::arrow_details::banner::custom_methods;
use crate::arrow_details::{facts_from_detail, ArrowFacts};
use crate::domain::ArrowDetail;
use crate::library::tree::LibraryTree;
use crate::sidebar::ArrowRow;
use crate::tile::Interface;

impl ArrowRow {
    pub fn menu(
        &self,
        detail: Option<&ArrowDetail>,
        platform: &str,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        let menu = ArrowMenu {
            facts: &self.facts(detail, platform),
            methods: &self.methods(detail, platform),
            interface: Interface::from(&self.entry),
        };
        menu.of_row(tree)
    }

    pub fn facts(
        &self,
        detail: Option<&ArrowDetail>,
        platform: &str,
    ) -> ArrowFacts {
        let known = detail.map(|detail| facts_from_detail(detail, platform));
        ArrowFacts {
            namespace: self.entry.namespace.clone(),
            name: self.entry.name.clone(),
            state: self.entry.state.into(),
            user_installed: true,
            ..known.unwrap_or_default()
        }
    }

    fn methods(
        &self,
        detail: Option<&ArrowDetail>,
        platform: &str,
    ) -> Vec<String> {
        let Some(detail) = detail else {
            return Vec::new();
        };
        custom_methods(detail, platform)
            .into_iter()
            .filter(|method| method.is_available_in(self.entry.state))
            .map(|method| method.name)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::ArrowActionKind;
    use crate::domain::{
        ArrowLifecycle, ArrowRequirement, ArrowState, ArrowStepDefinition, ArrowTarget, MethodKind,
        OfferedMethod, StepBase,
    };
    use crate::i18n::en::{arrow, sidebar as text};
    use crate::library::fixtures::plain;
    use crate::library::tree::fixtures::tree;
    use crate::sidebar::{MenuCommand, MenuLabel};

    const PLATFORM: &str = "linux-x86_64";

    fn row(state: ArrowState) -> ArrowRow {
        let mut entry = plain("github.com/acme/app@v1");
        entry.state = state;
        ArrowRow {
            entry,
            folder: None,
            app: None,
            type_label: None,
            extensions: Vec::new(),
            is_folded: false,
        }
    }

    fn commands(lines: Vec<MenuLine>) -> Vec<MenuCommand> {
        lines
            .into_iter()
            .filter_map(|line| match line {
                MenuLine::Item(item) => Some(item.command),
                _ => None,
            })
            .collect()
    }

    fn that_starts() -> ArrowTarget {
        let base = StepBase {
            title: "Serve".into(),
            exit_on_failure: None,
        };
        ArrowTarget {
            platform: PLATFORM.into(),
            requirement: ArrowRequirement::default(),
            lifecycle: ArrowLifecycle {
                execute: vec![ArrowStepDefinition::Expose { base }],
                ..ArrowLifecycle::default()
            },
            methods: Vec::new(),
        }
    }

    fn detail() -> ArrowDetail {
        let method = |name: &str, state| OfferedMethod {
            name: name.into(),
            kind: MethodKind::Custom,
            available_in: vec![state],
            ..OfferedMethod::default()
        };
        ArrowDetail {
            namespace: "github.com/acme/app".into(),
            methods: Some(vec![
                method("backup", ArrowState::Ready),
                method("log-out", ArrowState::Running),
            ]),
            targets: vec![that_starts()],
            ..ArrowDetail::default()
        }
    }

    #[test]
    fn a_ready_row_starts_and_runs_the_methods_of_its_state() {
        let row = row(ArrowState::Ready);
        assert_eq!(
            commands(row.menu(Some(&detail()), PLATFORM, &tree(vec![]))),
            [
                MenuCommand::Run(ArrowActionKind::Execute),
                MenuCommand::RunMethod("backup".into()),
                MenuCommand::ArrowSettings,
                MenuCommand::Inspect,
            ]
        );
    }

    #[test]
    fn a_row_whose_detail_did_not_come_still_has_what_its_state_allows() {
        let lines = row(ArrowState::Running).menu(None, PLATFORM, &tree(vec![]));
        assert_eq!(
            lines.first(),
            Some(&MenuLine::Item(crate::sidebar::MenuItem {
                label: MenuLabel::Text(arrow::ACTION_STOP),
                command: MenuCommand::Run(ArrowActionKind::Stop),
                is_checked: false,
            }))
        );
        assert_eq!(
            lines.last(),
            Some(&MenuLine::Item(crate::sidebar::MenuItem {
                label: MenuLabel::Text(text::MENU_SETTINGS),
                command: MenuCommand::ArrowSettings,
                is_checked: false,
            }))
        );
    }
}
