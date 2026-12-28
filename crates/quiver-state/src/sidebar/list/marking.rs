use super::{ArrowRow, DropMark, FolderRow, SidebarList, SidebarRow};
use crate::library::placement::{Dragged, Landing};

fn after_arrow(arrow: &ArrowRow) -> DropMark {
    let key = arrow.entry.namespace.clone();
    match arrow.is_folded || arrow.extensions.is_empty() {
        true => DropMark::Below(key),
        false => DropMark::AfterFold(key),
    }
}

fn after_folder(folder: &FolderRow) -> DropMark {
    let key = folder.id.clone();
    match folder.is_open && !folder.arrows.is_empty() {
        true => DropMark::AfterFold(key),
        false => DropMark::Below(key),
    }
}

impl SidebarRow {
    fn key(&self) -> &str {
        match self {
            Self::Arrow(arrow) => &arrow.entry.namespace,
            Self::Folder(folder) => &folder.id,
        }
    }

    fn mark_after(&self) -> DropMark {
        match self {
            Self::Arrow(arrow) => after_arrow(arrow),
            Self::Folder(folder) => after_folder(folder),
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
                self.mark_after(dragged, over)?;
                Some(DropMark::Above(over.clone()))
            }
            Landing::After(over) => self.mark_after(dragged, over),
        }
    }

    fn mark_after(
        &self,
        dragged: &Dragged,
        over: &str,
    ) -> Option<DropMark> {
        if let Some(row) = self.top_row(over) {
            return Some(row.mark_after());
        }
        match dragged {
            Dragged::Folder(_) => None,
            Dragged::Arrow(_) => self.foldered_row(over).map(after_arrow),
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
            job: None,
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
            is_unread: false,
        }
    }

    fn above(row: &str) -> Option<DropMark> {
        Some(DropMark::Above(row.into()))
    }

    fn below(row: &str) -> Option<DropMark> {
        Some(DropMark::Below(row.into()))
    }

    fn after_fold(row: &str) -> Option<DropMark> {
        Some(DropMark::AfterFold(row.into()))
    }

    #[test]
    fn the_mark_is_after_everything_a_row_holds() {
        let dragged = Dragged::Arrow("new".into());
        for (landing, expected) in [
            (Landing::End, Some(DropMark::AfterTheRows)),
            (Landing::Before("app".into()), above("app")),
            (Landing::After("app".into()), after_fold("app")),
            (Landing::After("open".into()), after_fold("open")),
            (Landing::After("b".into()), after_fold("b")),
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
