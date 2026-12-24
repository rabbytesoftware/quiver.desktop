use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context};
use quiver_theme::gradient::SidebarSide;

use super::layout::{gid, row, section};
use super::state::Gallery;
use crate::{
    ActiveQuiver, AppFrame, ArrowIcon, BuildReadout, DropLine, HostIcon, HostRail, HostStatus,
    HostTab, Icon, IconName, ModeBar, ModeTab, NoticeRow, RowButton, RowField, RowFold, RowLook,
    RowTree, SidebarGrip, SidebarMeasure, SidebarPlace, SmallButton, SmallButtonLook, TreeRow,
};

const WIDTHS: [f32; 3] = [244.0, 294.0, 430.0];
const TREE_WIDTH: f32 = 310.0;
const TREE_HEIGHT: f32 = 200.0;
const LONG_TREE: usize = 12;
const TAIL: f32 = 28.0;
const RAIL_HEIGHT: f32 = 420.0;
const FRAME_WIDTH: f32 = 520.0;
const FRAME_HEIGHT: f32 = 220.0;
const FRAME_SIDEBAR: f32 = 200.0;
const FRAME_INSET: f32 = 8.0;
const FRAMES: [(&str, SidebarSide, SidebarPlace); 4] = [
    ("Docked left", SidebarSide::Left, SidebarPlace::Docked),
    ("Docked right", SidebarSide::Right, SidebarPlace::Docked),
    ("Hidden", SidebarSide::Left, SidebarPlace::Hidden),
    ("Peeking", SidebarSide::Left, SidebarPlace::Peeking),
];
const LOOKS: [(&str, RowLook); 8] = [
    ("Plain", RowLook::Plain),
    ("Open", RowLook::Open),
    ("Selected", RowLook::Selected),
    ("Nesting", RowLook::Nesting),
    ("Editing", RowLook::Editing),
    ("Carried", RowLook::Carried),
    ("Empty slot", RowLook::EmptySlot),
    ("Lit slot", RowLook::LitSlot),
];

pub(super) fn page(
    gallery: &Gallery,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    let bars = WIDTHS.map(|width| mode_bar(gallery, width, cx));
    let rails = [SidebarSide::Left, SidebarSide::Right].map(|side| rail(side, cx));
    vec![
        section("App frame", frames(cx), cx),
        section(
            "Build readout",
            vec![row("core, app", vec![builds()], cx)],
            cx,
        ),
        section("Mode bar", bars.into(), cx),
        section("Tree row", vec![row("looks", vec![looks(cx)], cx)], cx),
        section(
            "Tree",
            vec![row("folder, notice", vec![tree(gallery, cx)], cx)],
            cx,
        ),
        section(
            "Row tree",
            vec![row(
                "scrolls to the focus",
                vec![scrolling(gallery, cx)],
                cx,
            )],
            cx,
        ),
        section("Host rail", vec![row("left, right", rails.into(), cx)], cx),
        section(
            "Host icon",
            vec![row("ready, starting, offline", host_icons(), cx)],
            cx,
        ),
    ]
}

fn frames(cx: &Context<Gallery>) -> Vec<AnyElement> {
    FRAMES
        .map(|(name, side, place)| row(name, vec![frame(name, side, place, cx)], cx))
        .into()
}

fn frame(
    name: &str,
    side: SidebarSide,
    place: SidebarPlace,
    cx: &Context<Gallery>,
) -> AnyElement {
    let grip = SidebarGrip::new(
        gid(format!("g-grip-{name}")),
        "Resize",
        |_, _, _| {},
        |_, _, _| {},
    );
    let measure = SidebarMeasure {
        width: FRAME_SIDEBAR,
        inset: FRAME_INSET,
    };
    let sidebar = TreeRow::new(gid(format!("g-framed-{name}")), arrow_icon(), "PostgreSQL");
    let frame = AppFrame::new(
        gid(format!("g-frame-{name}")),
        measure,
        sidebar,
        grip,
        div(),
    )
    .side(side)
    .place(place);
    div()
        .w(px(FRAME_WIDTH))
        .h(px(FRAME_HEIGHT))
        .overflow_hidden()
        .bg(cx.quiver().palette.ground)
        .child(frame)
        .into_any_element()
}

fn builds() -> AnyElement {
    BuildReadout::new("g-builds", "Daemon console")
        .line("core", "nightly 10-04 14:02")
        .line("app", "dev")
        .into_any_element()
}

fn mode_bar(
    gallery: &Gallery,
    width: f32,
    cx: &Context<Gallery>,
) -> AnyElement {
    let tabs = vec![
        ModeTab::new(
            "g-discover",
            "Discover",
            IconName::Compass,
            IconName::CompassFill,
        ),
        ModeTab::new("g-library", "Library", IconName::Books, IconName::BooksFill),
        ModeTab::new(
            "g-downloads",
            "Downloads",
            IconName::ArrowLineDown,
            IconName::ArrowLineDownFill,
        )
        .progress(Some(0.4)),
    ];
    let pick = cx.processor(|this, index, _, cx| {
        this.place = index;
        cx.notify();
    });
    let bar = ModeBar::new(gid(format!("g-modes-{width}")), width, tabs, pick)
        .selected(Some(gallery.place));
    row(
        format!("{width} wide"),
        vec![div()
            .bg(cx.quiver().palette.ground)
            .child(bar)
            .into_any_element()],
        cx,
    )
}

fn looks(cx: &Context<Gallery>) -> AnyElement {
    let rows = LOOKS.map(|(name, look)| {
        TreeRow::new(gid(format!("g-row-{name}")), arrow_icon(), name)
            .look(look)
            .note(Some("127.0.0.1:5432".into()))
    });
    on_the_ground(cx)
        .children(rows)
        .child(
            TreeRow::new("g-row-dimmed", arrow_icon(), "Dimmed")
                .dimmed(true)
                .note(Some("Not installed".into())),
        )
        .child(TreeRow::new("g-row-dragged", arrow_icon(), "Dragged").dragged(true))
        .child(TreeRow::new("g-row-marked", arrow_icon(), "Marked above").marked_above(true))
        .into_any_element()
}

fn tree(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> AnyElement {
    let is_open = gallery.folder_open;
    let caret =
        RowButton::caret("g-caret", "Open", is_open).on_click(cx.listener(|this, _, _, cx| {
            this.folder_open = !this.folder_open;
            cx.notify();
        }));
    let remove = SmallButton::new("g-remove", "Remove folder", |_, _| {})
        .icon(IconName::Trash)
        .look(SmallButtonLook::Danger);
    let inside = ["PostgreSQL", "Redis"].map(|name| {
        TreeRow::new(gid(format!("g-kid-{name}")), arrow_icon(), name).into_any_element()
    });
    let field = RowField::new("g-editing.name", "Folder name", &gallery.folder_name);
    let tail = div()
        .relative()
        .h(px(TAIL))
        .child(DropLine::after_the_last_row());
    on_the_ground(cx)
        .child(
            TreeRow::new("g-folder", Icon::new(IconName::Folder), "Databases")
                .look(RowLook::Open)
                .trailing(caret),
        )
        .child(RowFold::new("g-fold", is_open, inside.len(), inside.into()))
        .child(
            TreeRow::new("g-editing", Icon::new(IconName::FolderOpen), field)
                .look(RowLook::Editing)
                .trailing(remove),
        )
        .child(
            NoticeRow::new("Can't reach quiver.core.").action(SmallButton::new(
                "g-retry",
                "Retry",
                |_, _| {},
            )),
        )
        .child(tail)
        .into_any_element()
}

fn scrolling(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> AnyElement {
    let rows = (1..=LONG_TREE).map(|number| {
        let name = format!("Arrow {number}");
        TreeRow::new(gid(format!("g-long-{number}")), arrow_icon(), name).into_any_element()
    });
    let tree = RowTree::new("g-long", &gallery.tree_scroll, rows.collect());
    on_the_ground(cx)
        .h(px(TREE_HEIGHT))
        .child(tree)
        .into_any_element()
}

fn on_the_ground(cx: &Context<Gallery>) -> gpui::Div {
    let palette = cx.quiver().palette;
    div().flex().flex_col().w(px(TREE_WIDTH)).bg(palette.ground)
}

fn arrow_icon() -> ArrowIcon {
    ArrowIcon::new("P", 255.0).size(18.0).radius(4.0)
}

fn rail(
    side: SidebarSide,
    cx: &Context<Gallery>,
) -> AnyElement {
    let tabs = vec![
        HostTab::new("g-host-here", "This computer", IconName::Desktop)
            .status(HostStatus::Ready)
            .selected(true),
        HostTab::new("g-host-nas", "nas", IconName::HardDrives).status(HostStatus::Starting),
        HostTab::new("g-host-vps", "vps", IconName::Cloud).status(HostStatus::Offline),
        HostTab::new("g-host-add", "Add host", IconName::Plus),
    ];
    let id = gid(format!("g-rail-{side:?}"));
    div()
        .h(px(RAIL_HEIGHT))
        .bg(cx.quiver().palette.ground)
        .child(HostRail::new(id, side, "Back", |_, _, _| {}).tabs(tabs))
        .into_any_element()
}

fn host_icons() -> Vec<AnyElement> {
    [HostStatus::Ready, HostStatus::Starting, HostStatus::Offline]
        .map(|status| HostIcon::new(IconName::Desktop, status).into_any_element())
        .into()
}
