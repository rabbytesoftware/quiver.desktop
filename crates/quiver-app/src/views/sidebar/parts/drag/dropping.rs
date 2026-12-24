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
            return self.edit_library(|tree| tree.toggle_folder(&folder.id), cx);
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

    fn hold_at(
        &mut self,
        at: Point<Pixels>,
    ) {
        if let Some(held) = self.drag.held.as_mut() {
            held.move_to(at);
        }
    }

    fn is_lifted(&self) -> bool {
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
        if !held.is_some_and(|held| self.is_over_the_list(held.at)) {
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
        add_to_library(&self.app, &arrow.host, &arrow.namespace, on_added, cx);
    }

    fn card_added(
        &mut self,
        arrow: &CarriedArrow,
        landing: Landing,
        cx: &mut Context<Self>,
    ) {
        self.tell(keys::ADDED, arrow, cx);
        self.drag.awaited.push(AwaitedLanding {
            host: arrow.host.clone(),
            arrow: arrow.namespace.clone(),
            landing,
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
        &mut self,
        cx: &Context<Self>,
    ) {
        let host = self.library.host().to_owned();
        let services = &self.app.read(cx).services;
        self.drag.awaited.retain(|awaited| {
            if awaited.host != host || !services.library.is_of(&host) {
                return true;
            }
            let row = services.arrows.row_of_card(&awaited.arrow);
            let placed = row.filter(|row| {
                let tree = services.library.store();
                tree.read(|tree| tree.holds(&row.namespace))
            });
            let Some(row) = placed else {
                return true;
            };
            services
                .library
                .edit_of(&host, |tree| awaited.put_into(tree, &row.namespace));
            false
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
