use gpui::{App, Div, SharedString};
use quiver_ui::inspect::Kind;
use quiver_ui::Switch;

use super::reported;

const ON: &str = "checked";
const OFF: &str = "";

pub fn switch(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    is_on: bool,
    change: impl Fn(bool, &mut App) + 'static,
) -> Div {
    let id = id.into();
    let control = Switch::new(id.clone())
        .checked(is_on)
        .on_change(move |is_on, _, cx| change(is_on, cx));
    let state = match is_on {
        true => ON,
        false => OFF,
    };
    reported(control, id, Kind::Switch, label, state)
}
