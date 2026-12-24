use gpui::{
    point, px, size, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext,
};
use quiver_state::domain::LOCAL_CONNECTION_ID;
use quiver_state::library::tree::{Folder, TreeNode};
use quiver_state::sidebar::DropMark;

use super::hand::{at, carry, is_at_rest, let_go, mark_in, move_to};
use crate::model::Route;
use crate::views::sidebar::testing::{
    let_it_fold, open, record, tree_of, APP, FOLDER, OLD_FOLDER, OTHER,
};

const APP_ROW: &str = "sidebar.row.github.com/acme/app";
const THEME_ROW: &str = "sidebar.row.github.com/acme/dark";
const OTHER_ROW: &str = "sidebar.row.github.com/acme/other";
const FOLDER_ROW: &str = "sidebar.folder.folder-1";
const LONG: usize = 60;
const FRAMES_TO_THE_END: usize = 400;

fn folder(arrows: &[&str]) -> TreeNode {
    TreeNode::Folder(Folder {
        id: FOLDER.into(),
        name: OLD_FOLDER.into(),
        open: true,
        arrows: arrows.iter().map(|arrow| (*arrow).into()).collect(),
    })
}

#[gpui::test]
fn an_arrow_lands_where_the_mark_is(cx: &mut TestAppContext) {
    let (above, after_fold) = (
        |row: &str| DropMark::Above(row.into()),
        |row: &str| DropMark::AfterFold(row.into()),
    );
    for (over, along, mark, expected) in [
        (
            FOLDER_ROW,
            0.1,
            above(FOLDER),
            vec![TreeNode::arrow(OTHER), folder(&[APP])],
        ),
        (
            FOLDER_ROW,
            0.5,
            DropMark::Into(FOLDER.into()),
            vec![folder(&[APP, OTHER])],
        ),
        (
            FOLDER_ROW,
            0.9,
            after_fold(FOLDER),
            vec![folder(&[APP]), TreeNode::arrow(OTHER)],
        ),
        (APP_ROW, 0.4, above(APP), vec![folder(&[OTHER, APP])]),
        (APP_ROW, 0.6, after_fold(APP), vec![folder(&[APP, OTHER])]),
        (THEME_ROW, 0.1, after_fold(APP), vec![folder(&[APP, OTHER])]),
    ] {
        let mut cx = cx.clone();
        let (app, sidebar, cx) = open(&mut cx);
        let (from, to) = (at(OTHER_ROW, 0.5, cx), at(over, along, cx));
        carry(from, to, cx);
        assert_eq!(mark_in(&sidebar, cx), Some(mark), "{over} {along}");
        let_go(to, cx);
        assert_eq!(tree_of(&app, cx).nodes, expected, "{over} {along}");
        assert!(is_at_rest(&sidebar, cx), "{over} {along}");
        app.read_with(cx, |app, _| {
            let saved = app.services.library.saved_tree(LOCAL_CONNECTION_ID);
            assert_eq!(saved.nodes, expected, "the order survives a restart");
        });
    }
}

#[gpui::test]
fn the_empty_space_below_the_rows_is_the_end(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx);
    let from = at(APP_ROW, 0.5, cx);
    let to = at(OTHER_ROW, 0.5, cx) + point(px(0.0), px(80.0));
    carry(from, to, cx);
    assert_eq!(mark_in(&sidebar, cx), Some(DropMark::AfterTheRows));
    let_go(to, cx);
    assert_eq!(
        tree_of(&app, cx).nodes,
        [folder(&[]), TreeNode::arrow(OTHER), TreeNode::arrow(APP)]
    );
}

#[gpui::test]
fn a_folder_lands_only_among_the_top_rows(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx);
    let before = tree_of(&app, cx);
    let (from, inside) = (at(FOLDER_ROW, 0.5, cx), at(APP_ROW, 0.5, cx));
    carry(from, inside, cx);
    assert_eq!(mark_in(&sidebar, cx), None);
    let_go(inside, cx);
    assert_eq!(tree_of(&app, cx), before);
    let below = at(OTHER_ROW, 0.9, cx);
    carry(from, below, cx);
    assert_eq!(mark_in(&sidebar, cx), Some(DropMark::Below(OTHER.into())));
    let_go(below, cx);
    assert_eq!(
        tree_of(&app, cx).nodes,
        [TreeNode::arrow(OTHER), folder(&[APP])]
    );
}

#[gpui::test]
fn an_extension_stays_with_its_app(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx);
    let before = tree_of(&app, cx);
    let (from, to) = (at(THEME_ROW, 0.5, cx), at(OTHER_ROW, 0.9, cx));
    carry(from, to, cx);
    assert!(is_at_rest(&sidebar, cx));
    let_go(to, cx);
    assert_eq!(tree_of(&app, cx), before);
}

#[gpui::test]
fn a_press_that_hardly_moves_is_still_a_click(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx);
    let before = tree_of(&app, cx);
    let from = at(OTHER_ROW, 0.5, cx);
    let to = from + point(px(4.0), px(0.0));
    carry(from, to, cx);
    let_go(to, cx);
    assert_eq!(tree_of(&app, cx), before);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::arrow(OTHER)));
}

fn flick(
    from: Point<Pixels>,
    to: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    move_to(to, cx);
    let_go(to, cx);
}

#[gpui::test]
fn a_flick_of_one_move_is_a_drag_and_never_a_click(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx);
    let end = at(OTHER_ROW, 0.5, cx) + point(px(0.0), px(80.0));
    flick(at(APP_ROW, 0.5, cx), end, cx);
    assert_eq!(
        tree_of(&app, cx).nodes,
        [folder(&[]), TreeNode::arrow(OTHER), TreeNode::arrow(APP)]
    );
    let_it_fold(cx);
    flick(at(FOLDER_ROW, 0.5, cx), end, cx);
    assert_eq!(
        tree_of(&app, cx).nodes,
        [TreeNode::arrow(OTHER), TreeNode::arrow(APP), folder(&[])]
    );
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::Home));
    assert!(is_at_rest(&sidebar, cx));
}

fn draw_frames(
    count: usize,
    cx: &mut VisualTestContext,
) {
    for _ in 0..count {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

#[gpui::test]
fn near_an_edge_the_list_scrolls_and_the_mark_stays_under_the_pointer(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx);
    cx.simulate_resize(size(px(300.0), px(500.0)));
    let names: Vec<String> = (0..LONG)
        .map(|row| format!("github.com/long/{row}"))
        .collect();
    app.read_with(cx, |app, _| {
        let records: Vec<_> = names.iter().map(|name| record(name, name)).collect();
        app.services.arrows.set_catalog(&records);
        app.services.library.edit(|tree| {
            tree.nodes = names.iter().map(|name| TreeNode::arrow(name)).collect();
        });
    });
    cx.run_until_parked();
    let list = sidebar.read_with(cx, |sidebar, _| sidebar.library.scroll.bounds());
    let bottom = point(list.center().x, list.bottom() - px(2.0));
    let top = point(list.center().x, list.top() + px(2.0));
    carry(at("sidebar.row.github.com/long/0", 0.5, cx), bottom, cx);
    draw_frames(FRAMES_TO_THE_END, cx);
    let scrolled = |cx: &mut VisualTestContext| {
        sidebar.read_with(cx, |sidebar, _| {
            let scroll = &sidebar.library.scroll;
            (scroll.offset().y, -scroll.max_offset().height)
        })
    };
    let (offset, lowest) = scrolled(cx);
    assert_eq!(offset, lowest);
    assert_eq!(mark_in(&sidebar, cx), Some(DropMark::AfterTheRows));
    move_to(top, cx);
    draw_frames(FRAMES_TO_THE_END, cx);
    assert_eq!(scrolled(cx).0, px(0.0));
    let_go(top, cx);
    assert!(is_at_rest(&sidebar, cx));
}
