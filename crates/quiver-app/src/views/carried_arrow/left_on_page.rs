use gpui::{App, Entity, Task, Window};
use quiver_state::domain::ArrowDetail;
use quiver_state::sidebar::ArrowNow;

use super::{CarriedArrow, CarriedFrom};
use crate::model::AppModel;
use crate::views::menus::ArrowAsked;
use crate::views::starting::{ask_and_remove, AskedFrom};

impl CarriedArrow {
    pub fn leave_on_page(
        &self,
        app: &Entity<AppModel>,
        window: &Window,
        cx: &App,
    ) -> Option<Task<()>> {
        if self.came_from != CarriedFrom::Sidebar {
            return None;
        }
        let from = AskedFrom::page_of(app.read(cx));
        let (on, asked) = (
            app.clone(),
            ArrowAsked::new(app, &self.host, &self.namespace),
        );
        let ask = move |asked: ArrowAsked,
                        read: Option<ArrowDetail>,
                        window: &mut Window,
                        cx: &mut App| {
            if !asked.is_on_its_host(cx) {
                return;
            }
            let allowed = |now: &ArrowNow<'_>, _: &AppModel| now.detail().zip(now.removal_to_ask());
            let Some((detail, removal)) = asked.look_at(read.as_ref(), allowed, cx) else {
                return;
            };
            ask_and_remove(&on, detail, removal, from, window, cx);
        };
        Some(asked.read_first(ask, window, cx))
    }
}
