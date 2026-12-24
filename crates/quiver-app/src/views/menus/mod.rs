mod arrow_asked;
mod asking;
#[cfg(test)]
pub(crate) mod testing;

use gpui::{App, Window};
use quiver_state::i18n::Translator;
use quiver_state::sidebar::{MenuCommand, MenuItem, MenuLine};
use quiver_ui::{open_menu_until_closed, MenuLine as SystemLine, MenuPlace};

pub use arrow_asked::ArrowAsked;
pub use asking::AsksForMenu;

pub fn show(
    place: MenuPlace,
    lines: &[MenuLine],
    translator: &Translator,
    on_close: impl FnOnce(Option<MenuCommand>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let mut commands = commands_of(lines);
    let lines = drawn(lines, translator);
    let on_close = move |picked: Option<usize>, window: &mut Window, cx: &mut App| {
        let command = picked.and_then(|line| commands.get_mut(line)?.take());
        on_close(command, window, cx);
    };
    open_menu_until_closed(place, lines, on_close, window, cx);
}

fn commands_of(lines: &[MenuLine]) -> Vec<Option<MenuCommand>> {
    lines.iter().flat_map(commands_in).collect()
}

fn commands_in(line: &MenuLine) -> Vec<Option<MenuCommand>> {
    match line {
        MenuLine::Item(item) => vec![Some(item.command.clone())],
        MenuLine::Heading(_) | MenuLine::Off(_) | MenuLine::Separator => vec![None],
        MenuLine::Submenu(_, inside) => {
            let mut commands = vec![None];
            commands.extend(commands_of(inside));
            commands
        }
    }
}

fn drawn(
    lines: &[MenuLine],
    translator: &Translator,
) -> Vec<SystemLine> {
    let draw = |line: &MenuLine| match line {
        MenuLine::Heading(label) => SystemLine::Heading(label.read(translator).into()),
        MenuLine::Item(item) => drawn_item(item, translator),
        MenuLine::Off(label) => SystemLine::Off(label.read(translator).into()),
        MenuLine::Separator => SystemLine::Separator,
        MenuLine::Submenu(label, inside) => {
            SystemLine::Submenu(label.read(translator).into(), drawn(inside, translator))
        }
    };
    lines.iter().map(draw).collect()
}

fn drawn_item(
    item: &MenuItem,
    translator: &Translator,
) -> SystemLine {
    SystemLine::choice(item.label.read(translator), item.is_checked)
}

#[cfg(test)]
mod tests {
    use quiver_state::sidebar::{folder_menu, MenuLabel};

    use super::*;

    #[test]
    fn each_command_stands_at_the_number_of_its_line() {
        let inside = folder_menu();
        let lines = [
            MenuLine::Submenu(MenuLabel::Own("a".into()), inside),
            MenuLine::Separator,
        ];
        let drawn = drawn(&lines, &Translator::default());
        assert_eq!(SystemLine::read_down(&drawn).len(), 6);
        assert_eq!(
            commands_of(&lines),
            [
                None,
                Some(MenuCommand::RenameFolder),
                Some(MenuCommand::NewFolder),
                None,
                Some(MenuCommand::RemoveFolder),
                None,
            ]
        );
    }
}
