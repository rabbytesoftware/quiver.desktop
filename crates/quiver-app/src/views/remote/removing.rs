use gpui::{App, Entity, Window};
use quiver_state::i18n::en::remote as keys;
use quiver_state::i18n::Params;
use quiver_state::remote::HostRow;
use quiver_ui::{ask_first, AlertRequest, AlertRole};

use crate::model::AppModel;

const BETWEEN_SENTENCES: &str = " ";

pub(super) fn ask_to_remove(
    app: &Entity<AppModel>,
    host: &HostRow,
    window: &mut Window,
    cx: &mut App,
) {
    let request = question(app.read(cx), host);
    let (app, id) = (app.clone(), host.id.clone());
    let go = move |_: &mut Window, cx: &mut App| {
        app.update(cx, |app, cx| app.remove_host(id, cx));
    };
    ask_first(request, go, window, cx);
}

fn question(
    app: &AppModel,
    host: &HostRow,
) -> AlertRequest {
    let is_shown = app.crossing.read(|hosts| hosts.shown() == host.id);
    let mut message = vec![app.t(keys::REMOVE_DESCRIPTION)];
    message.extend(is_shown.then(|| app.t(keys::REMOVE_ACTIVE_WARNING)));
    let name = Params::new().with("name", host.name.as_str());
    AlertRequest {
        title: app.translator.t_with(keys::REMOVE_TITLE, &name).into(),
        message: message.join(BETWEEN_SENTENCES).into(),
        cancel: app.t(keys::REMOVE_CANCEL).into(),
        go: app.t(keys::REMOVE_SUBMIT).into(),
        role: AlertRole::Destructive,
    }
}
