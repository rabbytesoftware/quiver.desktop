use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context};

use super::layout::{row, section};
use super::state::Gallery;
use crate::{
    tooltip, BackLink, CutText, Icon, IconButton, IconName, PageHeader, PathPart, RuledLabel,
    ScrollArea, SearchInput, SectionHeader, TabItem, Tabs, Toast, ToastKind,
};
use crate::{ActiveQuiver, ArrowIcon};

const SEARCH_WIDTH: f32 = 294.0;
const NAME_WIDTH: f32 = 120.0;
const SCROLLED_LINES: usize = 40;

pub(super) fn page(
    gallery: &mut Gallery,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    let tabs = Tabs::new("g-tabs")
        .selected(gallery.tab)
        .tab(TabItem::new("All").count(12))
        .tab(TabItem::new("Themes").count(4))
        .tab(TabItem::new("Plugins").count(8))
        .on_change(cx.processor(|this, index, _, cx| {
            this.tab = index;
            cx.notify();
        }));
    let tip = IconButton::new("g-tip", IconName::Gear).tooltip(tooltip("Settings"));
    let mut sections = vec![
        section(
            "Tabs",
            vec![row("counted", vec![tabs.into_any_element()], cx)],
            cx,
        ),
        section(
            "Tooltip",
            vec![row("on hover", vec![tip.into_any_element()], cx)],
            cx,
        ),
        section(
            "Toast",
            vec![row(
                "after an action",
                vec![
                    Toast::new(ToastKind::Success, "Brave is installed.").into_any_element(),
                    Toast::new(ToastKind::Error, "Couldn't start Brave").into_any_element(),
                    Toast::new(ToastKind::Error, "Saved settings couldn't be read")
                        .on_close("gallery.toast.close", "Close", &gallery.toast, |_, _, _| {})
                        .into_any_element(),
                ],
                cx,
            )],
            cx,
        ),
        section(
            "SearchInput",
            vec![row(
                "plain, inside an arrow, on a page",
                searches(gallery),
                cx,
            )],
            cx,
        ),
        section(
            "ScrollArea",
            vec![row("scrolled", vec![scrolled(cx)], cx)],
            cx,
        ),
        section("Headers", headers(), cx),
        section("CutText", vec![row("fits, cut", names(), cx)], cx),
    ];
    sections.extend(super::lists::filters(cx));
    sections
}

fn names() -> Vec<AnyElement> {
    ["Brave", "A very long name of an arrow"]
        .map(|name| {
            let name = CutText::new(name);
            div().w(px(NAME_WIDTH)).child(name).into_any_element()
        })
        .into()
}

fn searches(gallery: &Gallery) -> Vec<AnyElement> {
    let path = vec![PathPart::new(ArrowIcon::new("B", 30.0).size(14.0), "Brave")];
    let plain = SearchInput::new("g-search", &gallery.search);
    let inside = SearchInput::new("g-search-inside", &gallery.search).path(path);
    let on_page = SearchInput::new("g-search-page", &gallery.search).on_page();
    [plain, inside, on_page]
        .map(|search| div().w(px(SEARCH_WIDTH)).child(search).into_any_element())
        .into()
}

fn scrolled(cx: &Context<Gallery>) -> AnyElement {
    let card = cx.quiver().palette.card;
    let lines = (1..=SCROLLED_LINES).map(|line| div().child(format!("Line {line}")));
    div()
        .w(px(260.))
        .h(px(140.))
        .bg(card)
        .child(ScrollArea::new("g-scroll-area").child(div().p(px(12.)).children(lines)))
        .into_any_element()
}

fn headers() -> Vec<AnyElement> {
    vec![
        SectionHeader::new("g-section", "Library")
            .link("View all 13", "g.section.link", |_, _, _| {})
            .into_any_element(),
        PageHeader::new("Library").into_any_element(),
        BackLink::new(
            "g-back",
            "Back to",
            Icon::new(IconName::Compass).size(px(BackLink::PAGE_ICON)),
            "Discover",
            |_, _, _| {},
        )
        .into_any_element(),
        RuledLabel::new("From the network").into_any_element(),
    ]
}
