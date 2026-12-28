use gpui::prelude::*;
use gpui::{App, Context, Div, DragMoveEvent, Pixels, Point, Window};
use quiver_state::extensions::is_listed_alone;
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::i18n::{Key, Params};
use quiver_state::library::placement::{AwaitedLanding, Dragged, Landing};
use quiver_ui::ToastKind;

use super::{Carried, CarriedFolder};
use crate::model::Route;
use crate::views::carried_arrow::{CarriedArrow, CarriedFrom};
use crate::views::sidebar::Sidebar;
use crate::views::starting::add_to_library;

const NAME: &str = "name";

impl Sidebar {
    pub(in crate::views::sidebar) fn takes_what_is_dropped(
        area: Div,
        cx: &Context<Self>,
    ) -> Div {
        let carry_arrow = |sidebar: &mut Self,
                           event: &DragMoveEvent<CarriedArrow>,
                           _: &mut _,
                           cx: &mut Context<Self>| {
            let carried = sidebar.as_listed(event.drag(cx), cx);
            sidebar.carry(&carried, event);
        };
        let carry_folder = |sidebar: &mut Self,
                            event: &DragMoveEvent<CarriedFolder>,
                            _: &mut _,
                            cx: &mut Context<Self>| {
            sidebar.carry(&Carried::from(event.drag(cx)), event);
        };
        area.on_drag_move(cx.listener(carry_arrow))
            .on_drag_move(cx.listener(carry_folder))
            .on_drop(cx.listener(Self::drop_arrow))
            .on_drop(cx.listener(Self::drop_folder))
    }

    fn as_listed(
        &self,
        arrow: &CarriedArrow,
        cx: &Context<Self>,
    ) -> Carried {
        let carried = Carried::from(arrow);
        let arrows = &self.app.read(cx).services.arrows;
        let Some(row) = arrows.row_of_card(&arrow.namespace) else {
            return carried;
        };
        Carried {
            stays_with_its_app: !is_listed_alone(&arrows.entries(), &row),
            dragged: Dragged::Arrow(row.namespace),
            ..carried
        }
    }

    fn drop_folder(
        &mut self,
        folder: &CarriedFolder,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hold_at(window.mouse_position());
        if !self.is_lifted() {
            return self.press_folder(&folder.id, self.drag.pressed_times, window, cx);
        }
        self.put_down(Carried::from(folder), cx);
    }

    fn drop_arrow(
        &mut self,
        arrow: &CarriedArrow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hold_at(window.mouse_position());
        match (arrow.came_from, self.is_lifted()) {
            (CarriedFrom::Page, _) => self.add_card(arrow, cx),
            (CarriedFrom::Sidebar, true) => self.put_down(Carried::from(arrow), cx),
            (CarriedFrom::Sidebar, false) => {
                let page = Route::arrow(&arrow.namespace);
                self.app.update(cx, |app, cx| app.navigate(page, cx));
            }
        }
    }

    pub(super) fn hold_at(
        &mut self,
        at: Point<Pixels>,
    ) {
        if let Some(held) = self.drag.held.as_mut() {
            held.move_to(at);
        }
    }

    pub(super) fn is_lifted(&self) -> bool {
        self.drag.held.as_ref().is_some_and(|held| held.is_lifted)
    }

    fn put_down(
        &mut self,
        carried: Carried,
        cx: &mut Context<Self>,
    ) {
        let Some(landing) = self.landing() else {
            return;
        };
        self.edit_library(
            |tree| {
                if tree.has_place_for(&carried.dragged, &landing) {
                    tree.drop_at(&carried.dragged, &landing);
                }
            },
            cx,
        );
    }

    fn add_card(
        &mut self,
        arrow: &CarriedArrow,
        cx: &mut Context<Self>,
    ) {
        let held = self.drag.held.as_ref();
        let is_over_the_list = held.is_some_and(|held| self.is_over_the_list(held.at));
        if arrow.host != self.library.host() || !is_over_the_list {
            return;
        }
        let arrows = &self.app.read(cx).services.arrows;
        if arrows.row_of_card(&arrow.namespace).is_some() {
            self.put_down(self.as_listed(arrow, cx), cx);
            return self.tell(keys::ALREADY_ADDED, arrow, cx);
        }
        let Some(landing) = self.landing() else {
            return;
        };
        let (view, added) = (cx.entity(), arrow.clone());
        let on_added = move |cx: &mut App| {
            view.update(cx, |sidebar, cx| sidebar.card_added(&added, landing, cx));
        };
        let (host, namespace) = (&arrow.host, &arrow.namespace);
        add_to_library(&self.app, host, namespace, &arrow.name, on_added, cx);
    }

    fn card_added(
        &mut self,
        arrow: &CarriedArrow,
        landing: Landing,
        cx: &mut Context<Self>,
    ) {
        self.tell(keys::ADDED, arrow, cx);
        self.app.update(cx, |app, _| {
            let arrows = &app.services.arrows;
            app.landings.expect(AwaitedLanding {
                host: arrow.host.clone(),
                arrow: arrow.namespace.clone(),
                landing,
                asked_after_read: arrows.reads_begun(),
            });
            arrows.refresh_catalog();
        });
        self.read_library(cx);
    }

    fn tell(
        &self,
        line: Key,
        arrow: &CarriedArrow,
        cx: &mut Context<Self>,
    ) {
        let name = Params::new().with(NAME, arrow.name.as_ref());
        self.app.update(cx, |app, cx| {
            let line = app.translator.t_with(line, &name);
            app.show_toast(ToastKind::Success, line, cx);
        });
    }

    pub(in crate::views::sidebar) fn land_what_came(
        &self,
        cx: &mut Context<Self>,
    ) {
        let host = self.library.host();
        self.app.update(cx, |app, _| {
            let (arrows, library) = (&app.services.arrows, &app.services.library);
            app.landings.land(host, arrows, library);
        });
    }

    pub(in crate::views::sidebar) fn follow_new_rows(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = self.drag.held.as_ref() else {
            return;
        };
        let carried = &held.carried;
        let is_a_row = carried.came_from == CarriedFrom::Sidebar;
        if is_a_row && !self.library.list.holds(&carried.dragged) {
            return self.stop_drag(cx);
        }
        self.drag.has_new_rows = true;
    }
}
