#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Actions,
    Console,
    Pictures,
    Forms,
    Navigation,
    Overlays,
    Progress,
    Sidebar,
    Theme,
    Tiles,
}

impl Page {
    pub const ALL: [(Page, &'static str); 10] = [
        (Page::Actions, "actions"),
        (Page::Console, "console"),
        (Page::Pictures, "pictures"),
        (Page::Forms, "forms"),
        (Page::Navigation, "navigation"),
        (Page::Overlays, "overlays"),
        (Page::Progress, "progress"),
        (Page::Sidebar, "sidebar"),
        (Page::Theme, "theme"),
        (Page::Tiles, "tiles"),
    ];

    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(page, _)| *page == self)
            .map_or("", |(_, name)| name)
    }

    pub fn from_env() -> Page {
        let want = std::env::var("QUIVER_GALLERY_PAGE").unwrap_or_default();
        Self::ALL
            .iter()
            .find(|(_, n)| *n == want)
            .map(|(p, _)| *p)
            .unwrap_or(Page::Actions)
    }
}
