use std::collections::HashMap;

use gpui::{App, AppContext, Context, Entity, EntityId, SharedString};
use quiver_state::theme::{ArtCache, ArtColors, NamedArt, ShownArt};
use quiver_theme::Tint;
use quiver_ui::{ArtTints, AskedTint};

#[derive(Default)]
pub struct ArtReader {
    cache: ArtCache,
    askers: HashMap<SharedString, Vec<EntityId>>,
}

impl ArtReader {
    pub fn install(cx: &mut App) -> Entity<Self> {
        let reader = cx.new(|_| Self::default());
        let answering = reader.clone();
        ArtTints::install(move |asked, cx| Self::answer(&answering, &asked, cx), cx);
        reader
    }

    pub(super) fn answer(
        reader: &Entity<Self>,
        asked: &AskedTint,
        cx: &mut App,
    ) -> Tint {
        if let Some(icon) = &asked.icon {
            reader.update(cx, |reader, cx| reader.look_at_icon(icon, asked.asker, cx));
        }
        reader
            .read(cx)
            .cache
            .drawn(asked.hue, asked.icon.as_ref().map(AsRef::as_ref))
    }

    fn look_at_icon(
        &mut self,
        icon: &SharedString,
        asker: EntityId,
        cx: &mut Context<Self>,
    ) {
        if !self.cache.is_waiting(icon) {
            return;
        }
        let askers = self.askers.entry(icon.clone()).or_default();
        if !askers.contains(&asker) {
            askers.push(asker);
        }
        if !self.cache.is_asked(icon) {
            self.cache.mark_asked(icon);
            self.read(icon.clone(), cx);
        }
    }

    pub fn look_at(
        &mut self,
        named: &NamedArt,
        cx: &mut Context<Self>,
    ) {
        self.cache.remember_opened(named);
        for picture in self.cache.unread(named) {
            self.cache.mark_asked(&picture);
            self.read(picture.into(), cx);
        }
    }

    pub fn shown(
        &self,
        named: &NamedArt,
    ) -> Option<ShownArt> {
        self.cache.shown(named)
    }

    pub fn forget_failed(&mut self) {
        self.cache.forget_failed();
    }

    fn tell_who_asked(
        &mut self,
        picture: &SharedString,
        cx: &mut App,
    ) {
        for asker in self.askers.remove(picture).unwrap_or_default() {
            cx.notify(asker);
        }
    }

    fn read(
        &self,
        picture: SharedString,
        cx: &mut Context<Self>,
    ) {
        let measuring = quiver_ui::measured(picture.clone(), ArtColors::of, cx);
        cx.spawn(async move |reader, cx| {
            let measured = measuring.await;
            let kept = reader.update(cx, |reader, cx| {
                reader.cache.keep(&picture, measured);
                reader.tell_who_asked(&picture, cx);
                cx.notify();
            });
            if kept.is_err() {
                log::debug!("the window closed before {picture} was measured");
            }
        })
        .detach();
    }
}
