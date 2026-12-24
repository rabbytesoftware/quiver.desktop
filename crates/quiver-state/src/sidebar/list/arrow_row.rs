use super::RowChildren;
use crate::arrow_details::{RunState, StatusGlyph};
use crate::domain::ArrowEntry;
use crate::library::placement::DropTarget;
use crate::namespace::bare_namespace;

const REPOSITORY_SEGMENT: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct ArrowRow {
    pub entry: ArrowEntry,
    pub depth: usize,
    pub folder: Option<String>,
    pub app: Option<String>,
    pub type_label: Option<String>,
    pub children: RowChildren,
}

impl ArrowRow {
    pub fn is_draggable(&self) -> bool {
        self.app.is_none()
    }

    pub fn is_dim(&self) -> bool {
        matches!(
            RunState::from(self.entry.state),
            RunState::Absent | RunState::Removed
        )
    }

    pub fn glyph(&self) -> StatusGlyph {
        StatusGlyph::for_state(self.entry.state.into(), true, false)
    }

    pub fn drop_target(&self) -> DropTarget {
        let row = self.app.as_ref().unwrap_or(&self.entry.namespace).clone();
        match self.folder {
            Some(_) => DropTarget::FolderedRow(row),
            None => DropTarget::TopRow(row),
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
    use crate::domain::ArrowState;
    use crate::library::fixtures::entry;

    fn row(namespace: &str) -> ArrowRow {
        ArrowRow {
            entry: entry(namespace, "Name"),
            depth: 0,
            folder: None,
            app: None,
            type_label: None,
            children: RowChildren::None,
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
    fn a_row_whose_arrow_is_not_on_disk_is_dim() {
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
    fn a_drop_on_an_extension_counts_for_the_row_of_its_app() {
        let foldered = ArrowRow {
            folder: Some("f".into()),
            ..row("a")
        };
        let extension = ArrowRow {
            app: Some("app".into()),
            ..row("x")
        };
        for (row, target, draggable) in [
            (row("a"), DropTarget::TopRow("a".into()), true),
            (foldered, DropTarget::FolderedRow("a".into()), true),
            (extension, DropTarget::TopRow("app".into()), false),
        ] {
            assert_eq!((row.drop_target(), row.is_draggable()), (target, draggable));
        }
    }
}
