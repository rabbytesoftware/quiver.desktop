#[cfg(test)]
pub(crate) mod testing;
mod words;

use gpui::{App, Context, Entity, Window};
use quiver_state::refused::{RefusedPress, WayOn};
use quiver_ui::{
    ask_in_alert, has_an_alert, observe_alerts, tell_in_alert, AlertAnswer, AlertSight,
};

use crate::model::AppModel;
use crate::views::starting::go_on;
use words::{notice_of, question_of};

pub fn tell_refusals_here<V: 'static>(
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut Context<V>,
) {
    app.update(cx, |model, _| model.refusals_are_told_in_a_window());
    cx.observe_in(app, window, |_, app, window, cx| {
        tell_the_next(&app, window, cx);
    })
    .detach();
    let app = app.clone();
    observe_alerts(window, cx, move |_, window, cx| {
        tell_the_next(&app, window, cx);
    })
    .detach();
}

fn tell_the_next(
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    if has_an_alert(window.window_handle().window_id(), cx) {
        return;
    }
    let Some(press) = app.update(cx, |model, _| model.begin_the_next_refusal()) else {
        return;
    };
    match press.way_on.clone() {
        Some(way_on) => ask(app, press, way_on, window, cx),
        None => tell(app, press, window, cx),
    }
}

fn tell(
    app: &Entity<AppModel>,
    press: RefusedPress,
    window: &mut Window,
    cx: &mut App,
) {
    let notice = notice_of(&press, &app.read(cx).translator);
    let app = app.clone();
    let on_sight = move |sight, window: &mut Window, cx: &mut App| {
        if sight == AlertSight::NotShown {
            app.update(cx, |model, cx| model.pin_refusal(&press, cx));
        }
        ended(&app, window, cx);
    };
    tell_in_alert(notice, on_sight, window, cx);
}

fn ask(
    app: &Entity<AppModel>,
    press: RefusedPress,
    way_on: WayOn,
    window: &mut Window,
    cx: &mut App,
) {
    let question = question_of(&press, &way_on, &app.read(cx).translator);
    let app = app.clone();
    let on_answer = move |answer, window: &mut Window, cx: &mut App| {
        match answer {
            AlertAnswer::Go => go_on(&app, &press, way_on, cx),
            AlertAnswer::NotShown => app.update(cx, |model, cx| model.pin_refusal(&press, cx)),
            AlertAnswer::Cancel => {}
        }
        ended(&app, window, cx);
    };
    ask_in_alert(question, on_answer, window, cx);
}

fn ended(
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    app.update(cx, |model, _| model.refusal_was_told());
    tell_the_next(app, window, cx);
}

#[cfg(test)]
mod tests;
