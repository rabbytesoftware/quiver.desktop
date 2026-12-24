use super::{ArrowRow, DropMark, FolderRow, SidebarList, SidebarRow};
use crate::library::placement::{Dragged, Landing};

fn last_row_of(arrow: &ArrowRow) -> &str {
    let last = match arrow.is_folded {
        true => None,
        false => arrow.extensions.last(),
    };
    &last.unwrap_or(arrow).entry.namespace
}

fn last_row_in(folder: &FolderRow) -> &str {
    let last = match folder.is_open {
        true => folder.arrows.last(),
        false => None,
    };
    last.map_or(&folder.id, last_row_of)
}

impl SidebarRow {
    fn key(&self) -> &str {
        match self {
            Self::Arrow(arrow) => &arrow.entry.namespace,
            Self::Folder(folder) => &folder.id,
        }
    }

    fn last_row(&self) -> &str {
        match self {
            Self::Arrow(arrow) => last_row_of(arrow),
            Self::Folder(folder) => last_row_in(folder),
        }
    }
}

impl SidebarList {
    fn folders(&self) -> impl Iterator<Item = &FolderRow> {
        self.rows.iter().filter_map(|row| match row {
            SidebarRow::Folder(folder) => Some(folder),
            SidebarRow::Arrow(_) => None,
        })
    }

    fn top_row(
        &self,
        key: &str,
    ) -> Option<&SidebarRow> {
        self.rows.iter().find(|row| row.key() == key)
    }

    fn foldered_row(
        &self,
        arrow: &str,
    ) -> Option<&ArrowRow> {
        self.folders()
            .filter(|folder| folder.is_open)
            .flat_map(|folder| &folder.arrows)
            .find(|row| row.entry.namespace == arrow)
    }

    pub fn holds(
        &self,
        dragged: &Dragged,
    ) -> bool {
        match dragged {
            Dragged::Folder(id) => self.folders().any(|folder| &folder.id == id),
            Dragged::Arrow(arrow) => {
                let mut inside = self.folders().flat_map(|folder| &folder.arrows);
                self.top_row(arrow).is_some() || inside.any(|row| &row.entry.namespace == arrow)
            }
        }
    }

    pub fn mark_of(
        &self,
        dragged: &Dragged,
        landing: &Landing,
    ) -> Option<DropMark> {
        match landing {
            Landing::End => Some(DropMark::AfterTheRows),
            Landing::Into(id) => {
                let is_there = self.folders().any(|folder| &folder.id == id);
                is_there.then(|| DropMark::Into(id.clone()))
            }
            Landing::Before(over) => {
                self.last_row_beside(dragged, over)?;
                Some(DropMark::Above(over.clone()))
            }
            Landing::After(over) => {
                let last = self.last_row_beside(dragged, over)?;
                Some(DropMark::Below(last.to_owned()))
            }
        }
    }

    fn last_row_beside(
        &self,
        dragged: &Dragged,
        over: &str,
    ) -> Option<&str> {
        if let Some(row) = self.top_row(over) {
            return Some(row.last_row());
        }
        match dragged {
            Dragged::Folder(_) => None,
            Dragged::Arrow(_) => self.foldered_row(over).map(last_row_of),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::entry;

    fn arrow(
        namespace: &str,
        extensions: &[&str],
    ) -> ArrowRow {
        ArrowRow {
            entry: entry(namespace, namespace),
            folder: None,
            app: None,
            type_label: None,
            extensions: extensions.iter().map(|name| arrow(name, &[])).collect(),
            is_folded: false,
            has_state: true,
        }
    }

    fn folder(
        id: &str,
        is_open: bool,
        arrows: Vec<ArrowRow>,
    ) -> SidebarRow {
        SidebarRow::Folder(FolderRow {
            id: id.into(),
            name: id.into(),
            is_open,
            arrows,
        })
    }

    fn list() -> SidebarList {
        let folded = ArrowRow {
            is_folded: true,
            ..arrow("folded", &["y"])
        };
        SidebarList {
            rows: vec![
                SidebarRow::Arrow(Box::new(arrow("app", &["x"]))),
                folder("open", true, vec![arrow("a", &[]), arrow("b", &["z"])]),
                folder("closed", false, vec![arrow("c", &[])]),
                folder("empty", true, Vec::new()),
                SidebarRow::Arrow(Box::new(folded)),
            ],
            is_unreachable: false,
        }
    }

    fn above(row: &str) -> Option<DropMark> {
        Some(DropMark::Above(row.into()))
    }

    fn below(row: &str) -> Option<DropMark> {
        Some(DropMark::Below(row.into()))
    }

    #[test]
    fn the_mark_is_after_everything_a_row_holds() {
        let dragged = Dragged::Arrow("new".into());
        for (landing, expected) in [
            (Landing::End, Some(DropMark::AfterTheRows)),
            (Landing::Before("app".into()), above("app")),
            (Landing::After("app".into()), below("x")),
            (Landing::After("open".into()), below("z")),
            (Landing::After("closed".into()), below("closed")),
            (Landing::After("empty".into()), below("empty")),
            (Landing::After("folded".into()), below("folded")),
            (Landing::Before("b".into()), above("b")),
            (Landing::After("a".into()), below("a")),
            (
                Landing::Into("closed".into()),
                Some(DropMark::Into("closed".into())),
            ),
        ] {
            assert_eq!(list().mark_of(&dragged, &landing), expected, "{landing:?}");
        }
    }

    #[test]
    fn what_is_gone_or_hidden_has_no_mark() {
        let dragged = Dragged::Arrow("new".into());
        for landing in [
            Landing::Before("gone".into()),
            Landing::After("gone".into()),
            Landing::Into("gone".into()),
            Landing::After("c".into()),
        ] {
            assert_eq!(list().mark_of(&dragged, &landing), None, "{landing:?}");
        }
    }

    #[test]
    fn a_folder_is_marked_only_among_the_top_rows() {
        let dragged = Dragged::Folder("empty".into());
        for (landing, expected) in [
            (Landing::Before("app".into()), above("app")),
            (Landing::After("a".into()), None),
        ] {
            assert_eq!(list().mark_of(&dragged, &landing), expected, "{landing:?}");
        }
    }

    #[test]
    fn the_list_holds_what_is_in_a_closed_folder_too() {
        for (dragged, expected) in [
            (Dragged::Arrow("app".into()), true),
            (Dragged::Arrow("c".into()), true),
            (Dragged::Arrow("x".into()), false),
            (Dragged::Arrow("gone".into()), false),
            (Dragged::Folder("closed".into()), true),
            (Dragged::Folder("app".into()), false),
        ] {
            assert_eq!(list().holds(&dragged), expected, "{dragged:?}");
        }
    }
}
