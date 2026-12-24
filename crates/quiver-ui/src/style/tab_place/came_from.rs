use gpui::{App, Entity, FocusHandle, WeakEntity, WeakFocusHandle, Window};

use crate::style::tab_place::places::places_around;
use crate::style::tab_place::TabPlace;

#[derive(Clone)]
pub struct CameFrom {
    control: WeakFocusHandle,
    places: Vec<WeakEntity<TabPlace>>,
}

impl CameFrom {
    pub fn now(
        window: &Window,
        cx: &App,
    ) -> Option<Self> {
        let control = window.focused(cx)?;
        Some(Self {
            control: control.downgrade(),
            places: places_around(&control, window, cx),
        })
    }

    pub fn what_is_left(
        &self,
        window: &Window,
        cx: &App,
    ) -> Option<FocusHandle> {
        let control = self.control.upgrade();
        if self.places.is_empty() {
            return control;
        }
        let place = self.nearest_place(cx)?;
        let place = place.read(cx);
        let is_there = |control: &FocusHandle| place.around.contains(control, window);
        control
            .filter(is_there)
            .or_else(|| Some(place.holder.clone()))
    }

    pub(crate) fn place(
        &self,
        cx: &App,
    ) -> Option<FocusHandle> {
        let place = self.nearest_place(cx)?;
        Some(place.read(cx).holder.clone())
    }

    fn nearest_place(
        &self,
        cx: &App,
    ) -> Option<Entity<TabPlace>> {
        let mut places = self.places.iter().filter_map(WeakEntity::upgrade);
        places.find(|place| place.read(cx).is_drawn)
    }

    pub(crate) fn has_the_keyboard(
        &self,
        window: &Window,
    ) -> bool {
        let control = self.control.upgrade();
        control.is_some_and(|control| control.is_focused(window))
    }

    pub(crate) fn control_in(
        &self,
        container: &FocusHandle,
        window: &Window,
    ) -> Option<FocusHandle> {
        let control = self.control.upgrade()?;
        container.contains(&control, window).then_some(control)
    }
}
