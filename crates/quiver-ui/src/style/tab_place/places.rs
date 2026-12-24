use std::collections::HashMap;

use gpui::{App, Context, Entity, FocusHandle, Global, WeakEntity, Window, WindowId};

use crate::style::tab_place::TabPlace;

#[derive(Default)]
struct Places(HashMap<WindowId, Vec<WeakEntity<TabPlace>>>);

impl Global for Places {}

pub(crate) fn register(
    place: WeakEntity<TabPlace>,
    window: &Window,
    cx: &mut App,
) {
    let places = &mut cx.default_global::<Places>().0;
    for places in places.values_mut() {
        places.retain(|place| place.upgrade().is_some());
    }
    places.retain(|_, places| !places.is_empty());
    let id = window.window_handle().window_id();
    places.entry(id).or_default().push(place);
}

pub(crate) fn is_a_wider_place(
    holder: &FocusHandle,
    around: &FocusHandle,
    window: &Window,
    cx: &Context<TabPlace>,
) -> bool {
    let id = window.window_handle().window_id();
    let places = cx.try_global::<Places>();
    let places = places.and_then(|places| places.0.get(&id));
    let others = places
        .into_iter()
        .flatten()
        .filter(|place| place.entity_id() != cx.entity_id())
        .filter_map(WeakEntity::upgrade);
    let is_it = |place: Entity<TabPlace>| {
        let place = place.read(cx);
        place.holder == *holder && place.around.contains(around, window)
    };
    others.into_iter().any(is_it)
}

pub(crate) fn places_around(
    control: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Vec<WeakEntity<TabPlace>> {
    let id = window.window_handle().window_id();
    let places = cx.try_global::<Places>();
    let places = places.and_then(|places| places.0.get(&id));
    let mut around: Vec<_> = places
        .into_iter()
        .flatten()
        .filter_map(|place| Some((place.clone(), place.upgrade()?.read(cx).around.clone())))
        .filter(|(_, focus)| focus.contains(control, window))
        .collect();
    let all: Vec<FocusHandle> = around.iter().map(|(_, focus)| focus.clone()).collect();
    around.sort_by_key(|(_, focus)| {
        let inside = all.iter().filter(|other| focus.contains(other, window));
        inside.count()
    });
    around.into_iter().map(|(place, _)| place).collect()
}
