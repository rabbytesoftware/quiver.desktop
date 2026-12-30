use gpui::{App, Entity};
use quiver_state::refused::{RefusedPress, WayOn};

use super::start;
use crate::model::{AppModel, ArrowDialog};
use crate::views::arrow_page::SETTINGS;

pub fn go_on(
    app: &Entity<AppModel>,
    press: &RefusedPress,
    way_on: WayOn,
    cx: &mut App,
) {
    let model = app.read(cx);
    if model.services.host.id() != way_on.host() {
        let left = RefusedPress::on_another_host(press.title.clone(), &model.translator);
        return app.update(cx, |model, cx| model.refuse(left, cx));
    }
    match way_on {
        WayOn::Anyway(request) => start(app, request, cx),
        WayOn::Configure { arrow, .. } => app.update(cx, |model, cx| {
            model.close_modal(SETTINGS, cx);
            model.open_arrow(&arrow, Some(ArrowDialog::Variables), cx);
        }),
    }
}
