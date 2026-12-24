use gpui::{App, AppContext, Entity, TestAppContext, VisualTestContext, Window};
use quiver_state::domain::local_connection;
use quiver_ui::{focus_next, focus_previous, install_menu};

use super::actions::{ADD_MODAL, REMOVE_MODAL};
use super::testing::{app_with_lab, remote, LAB, NAS};
use super::RemoteView;
use crate::model::AppModel;
use crate::views::showing::{click, PicksFromTheMenu};
use crate::views::starting::testing::{press_key, wait_for, PageAndModals};

type Step = fn(&mut Window, &mut App);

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
    press_key(window, "enter");
    let asked = app.read_with(window, |app, _| app.modals.ids().count());
    assert_eq!(asked, 0, "the place of what is gone does nothing");
}

#[gpui::test]
async fn after_a_removal_the_keyboard_stays_and_tab_leads_to_the_hosts_beside_it(
    cx: &mut TestAppContext
) {
    let cases: [(usize, &str, &str, Step); 2] = [
        (PLACE_OF_LAB, LAB, NAS, focus_next),
        (PLACE_OF_NAS, NAS, LAB, focus_previous),
    ];
    for (place, removed, beside, step) in cases {
        let (app, backend) = app_with_lab(cx);
        cx.update(|cx| install_menu(cx, PicksFromTheMenu("Remove")));
        let view = cx.new(|cx| RemoteView::new(app.clone(), cx));
        let window = PageAndModals::in_a_window(view, app.clone(), cx);
        (0..place).for_each(|_| window.update(focus_next));

        remove_by_keyboard(&app, &[beside], window).await;
        window.update(step);
        remove_by_keyboard(&app, &[], window).await;
        for id in [removed, beside] {
            let asked = format!("remove_connection {id}");
            assert_eq!(backend.call_count(&asked), 1, "{asked}");
        }
        window.update(focus_next);
        press_key(window, "enter");
        assert!(app.read_with(window, |app, _| app.modals.is_open(ADD_MODAL)));
    }
}
