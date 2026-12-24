use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use quiver_state::domain::local_connection;
use quiver_ui::install_menu;

use super::actions::{ADD_MODAL, REMOVE_MODAL};
use super::testing::{app_with_lab, remote, LAB, NAS};
use super::RemoteView;
use crate::model::AppModel;
use crate::views::showing::{click, PicksFromTheMenu};
use crate::views::starting::testing::{press_key, wait_for, PageAndModals};

const PLACE_OF_LAB: usize = 2;
const PLACE_OF_NAS: usize = 3;

async fn remove_by_keyboard(
    app: &Entity<AppModel>,
    left: &[&str],
    window: &mut VisualTestContext,
) {
    press_key(window, "enter");
    let is_asked = |app: &AppModel| app.modals.is_open(REMOVE_MODAL);
    assert!(app.read_with(window, |app, _| is_asked(app)));
    click(window, "remote-remove-confirm");
    wait_for(app, window, |app| !is_asked(app)).await;
    let left = left.iter().map(|id| remote(id, id));
    let hosts = [local_connection()].into_iter().chain(left).collect();
    app.read_with(window, |app, _| {
        app.services.connections.set_from_event(hosts, "local");
    });
    window.run_until_parked();
}

#[gpui::test]
async fn after_a_removal_the_keyboard_is_on_the_next_host_or_the_one_before_or_add(
    cx: &mut TestAppContext
) {
    for (place, removed, next) in [(PLACE_OF_LAB, LAB, NAS), (PLACE_OF_NAS, NAS, LAB)] {
        let (app, backend) = app_with_lab(cx);
        cx.update(|cx| install_menu(cx, PicksFromTheMenu("Remove")));
        let view = cx.new(|cx| RemoteView::new(app.clone(), cx));
        let window = PageAndModals::in_a_window(view, app.clone(), cx);
        (0..place).for_each(|_| window.update(|window, _| window.focus_next()));

        remove_by_keyboard(&app, &[next], window).await;
        remove_by_keyboard(&app, &[], window).await;
        for id in [removed, next] {
            let asked = format!("remove_connection {id}");
            assert_eq!(backend.call_count(&asked), 1, "{asked}");
        }
        press_key(window, "enter");
        assert!(app.read_with(window, |app, _| app.modals.is_open(ADD_MODAL)));
    }
}
