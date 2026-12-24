mod asking_page;

use gpui::{Entity, TestAppContext, VisualTestContext};

use self::asking_page::AskingPage;
use crate::{open, tap};

fn on_the_opener(cx: &mut TestAppContext) -> (Entity<AskingPage>, &mut VisualTestContext) {
    on_the_opener_of(AskingPage::default(), cx)
}

fn on_the_opener_of(
    page: AskingPage,
    cx: &mut TestAppContext,
) -> (Entity<AskingPage>, &mut VisualTestContext) {
    let (page, cx) = open(cx, |_, _| page);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.update(|window, _| window.focus_next());
    cx.update(|window, _| window.focus_next());
    assert_eq!(pressed_with(&page, cx, ["enter"]), ["opener"]);
    (page, cx)
}

fn change(
    page: &Entity<AskingPage>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut AskingPage),
) {
    page.update(cx, |page, cx| {
        change(page);
        cx.notify();
    });
    cx.run_until_parked();
}

fn pressed_with<const KEYS: usize>(
    page: &Entity<AskingPage>,
    cx: &mut VisualTestContext,
    keys: [&str; KEYS],
) -> Vec<&'static str> {
    page.update(cx, |page, _| page.pressed.clear());
    cx.run_until_parked();
    for key in keys {
        tap(cx, key);
        cx.run_until_parked();
    }
    page.read_with(cx, |page, _| page.pressed.clone())
}

#[gpui::test]
fn the_smallest_place_that_is_left_has_the_keyboard(cx: &mut TestAppContext) {
    let steps: [fn(&mut AskingPage, &'static str); 2] = [
        |page, gone| page.gone.push(gone),
        |page, _| page.open.clear(),
    ];
    for (gone, next) in [("opener", "beside"), ("row", "first")] {
        for order in [[0, 1], [1, 0]] {
            let (page, cx) = on_the_opener(cx);
            change(&page, cx, |page| page.open.push("lower"));
            for step in order {
                change(&page, cx, |page| steps[step](page, gone));
            }
            let nothing: [&str; 0] = [];
            assert_eq!(pressed_with(&page, cx, ["enter", "enter"]), nothing);
            let beside = pressed_with(&page, cx, ["tab", "enter"]);
            assert_eq!(beside, [next], "{gone} {order:?}");
        }
    }
}

#[gpui::test]
fn an_opener_that_goes_before_its_dialog_is_drawn_leaves_its_place(cx: &mut TestAppContext) {
    let (page, cx) = on_the_opener(cx);
    change(&page, cx, |page| {
        page.gone.push("opener");
        page.open.push("lower");
    });
    change(&page, cx, |page| page.open.clear());
    let pressed = pressed_with(&page, cx, ["enter", "enter", "tab", "enter"]);
    assert_eq!(pressed, ["beside"]);
}

#[gpui::test]
fn an_opener_that_is_still_there_gets_the_keyboard_back(cx: &mut TestAppContext) {
    let (page, cx) = on_the_opener(cx);
    change(&page, cx, |page| page.open.push("lower"));
    change(&page, cx, |page| page.open.clear());
    assert_eq!(pressed_with(&page, cx, ["enter"]), ["opener"]);
}

#[gpui::test]
fn a_dialog_over_a_dialog_leaves_the_keyboard_in_the_lower_one(cx: &mut TestAppContext) {
    let (page, cx) = on_the_opener(cx);
    change(&page, cx, |page| page.open.push("lower"));
    let on_the_lower_opener = pressed_with(&page, cx, ["tab", "tab", "enter"]);
    assert_eq!(on_the_lower_opener, ["lower opener"]);
    change(&page, cx, |page| page.open.push("upper"));
    change(&page, cx, |page| page.gone = vec!["lower opener", "opener"]);
    change(&page, cx, |page| page.open = vec!["lower"]);
    let pressed = pressed_with(&page, cx, ["enter", "enter", "tab", "enter", "escape"]);
    assert_eq!(pressed, ["lower first", "lower"]);
    change(&page, cx, |page| page.open.clear());
    let pressed = pressed_with(&page, cx, ["enter", "enter", "tab", "enter"]);
    assert_eq!(pressed, ["beside"]);
}

#[gpui::test]
fn a_disabled_opener_has_the_keyboard_again_when_it_is_enabled(cx: &mut TestAppContext) {
    let (page, cx) = on_the_opener(cx);
    change(&page, cx, |page| page.open.push("lower"));
    change(&page, cx, |page| page.disabled = Some("opener"));
    change(&page, cx, |page| page.open.clear());
    let nothing: [&str; 0] = [];
    assert_eq!(pressed_with(&page, cx, ["enter", "enter"]), nothing);
    change(&page, cx, |page| page.disabled = None);
    assert_eq!(pressed_with(&page, cx, ["enter"]), ["opener"]);
}

#[gpui::test]
fn a_dialog_in_the_page_leaves_the_place_around_its_opener_too(cx: &mut TestAppContext) {
    for gone in ["opener", "row"] {
        let asking = AskingPage {
            dialogs_are_in_the_page: true,
            ..AskingPage::default()
        };
        let (page, cx) = on_the_opener_of(asking, cx);
        change(&page, cx, |page| page.open.push("lower"));
        change(&page, cx, |page| {
            page.gone.push(gone);
            page.open.clear();
        });
        let next = match gone {
            "row" => "first",
            _ => "beside",
        };
        let pressed = pressed_with(&page, cx, ["enter", "enter", "tab", "enter"]);
        assert_eq!(pressed, [next]);
    }
}
