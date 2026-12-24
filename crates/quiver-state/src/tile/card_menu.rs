use super::TileInput;
use crate::arrow_details::banner::available_methods;
use crate::arrow_details::{facts_from_detail, ArrowFacts};
use crate::domain::{is_quiver_own_component, ArrowDetail};
use crate::sidebar::{ArrowMenu, MenuCommand, MenuLine};

impl TileInput {
    pub fn menu(
        &self,
        detail: Option<&ArrowDetail>,
    ) -> Vec<MenuLine> {
        if !self.user_installed {
            return ArrowMenu::of_found_card(!is_quiver_own_component(&self.namespace));
        }
        let platform = self.host_platform.as_deref().unwrap_or_default();
        let facts = detail.map_or_else(
            || self.facts(),
            |detail| facts_from_detail(detail, platform),
        );
        let methods = detail.map_or_else(Vec::new, |detail| available_methods(detail, platform));
        let menu = ArrowMenu {
            facts: &facts,
            methods: &methods,
            interface: self.interface,
        };
        carried_out(menu.of_card())
    }

    fn facts(&self) -> ArrowFacts {
        ArrowFacts {
            namespace: self.namespace.clone(),
            state: self.state.unwrap_or_default(),
            user_installed: true,
            ..ArrowFacts::default()
        }
    }
}

fn carried_out(lines: Vec<MenuLine>) -> Vec<MenuLine> {
    let groups = lines.split(|line| *line == MenuLine::Separator);
    MenuLine::separated(groups.map(|group| {
        let kept = group.iter().filter(|line| is_carried_out(line));
        kept.cloned().collect()
    }))
}

fn is_carried_out(line: &MenuLine) -> bool {
    let MenuLine::Item(item) = line else {
        return false;
    };
    matches!(
        item.command,
        MenuCommand::OpenPage | MenuCommand::Run(_) | MenuCommand::RunMethod(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::{ArrowActionKind, RunState};
    use crate::domain::{ArrowState, MethodKind, OfferedMethod};

    const GAME: &str = "github.com/a/game@stable";

    fn card(
        state: RunState,
        user_installed: bool,
    ) -> TileInput {
        TileInput {
            state: Some(state),
            user_installed,
            ..TileInput::arrow(GAME, "Game")
        }
    }

    fn commands(lines: &[MenuLine]) -> Vec<Option<MenuCommand>> {
        let command = |line: &MenuLine| match line {
            MenuLine::Item(item) => Some(item.command.clone()),
            _ => None,
        };
        lines.iter().map(command).collect()
    }

    #[test]
    fn a_card_offers_only_what_it_can_carry_out() {
        use ArrowActionKind::{AddToLibrary, Install};
        let detail = ArrowDetail {
            namespace: GAME.into(),
            state: ArrowState::Ready,
            user_installed: true,
            methods: Some(vec![OfferedMethod {
                name: "backup".into(),
                kind: MethodKind::Custom,
                available_in: vec![ArrowState::Ready],
                ..OfferedMethod::default()
            }]),
            ..ArrowDetail::default()
        };
        let open = || Some(MenuCommand::OpenPage);
        let run = |kind| Some(MenuCommand::Run(kind));
        for (card, detail, expected) in [
            (
                card(RunState::Absent, false),
                None,
                vec![open(), None, run(Install), None, run(AddToLibrary)],
            ),
            (card(RunState::Ready, true), None, vec![open()]),
            (
                card(RunState::Ready, true),
                Some(&detail),
                vec![open(), None, Some(MenuCommand::RunMethod("backup".into()))],
            ),
        ] {
            assert_eq!(commands(&card.menu(detail)), expected);
        }
    }
}
