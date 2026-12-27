use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, AnyElement, App, SharedString, Window};
use quiver_state::arrow_details::channel::{ChannelFacts, ChannelKind, ChannelSelection};
use quiver_state::i18n::en::arrow_page::arrow_settings::ROLLING;
use quiver_state::i18n::{Params, Translator};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Select, SelectLook, SelectOption};

use super::VersionPicker;

type PickFn = Rc<dyn Fn(VersionPicker, &str, &mut Window, &mut App)>;

pub struct VersionPickers<'a> {
    pub place: &'static str,
    pub look: SelectLook,
    pub picked: &'a ChannelSelection,
    pub on_pick: PickFn,
}

fn channel_label(
    channel: &ChannelFacts,
    tr: &Translator,
) -> String {
    match channel.kind {
        ChannelKind::Ordered => channel.name.clone(),
        ChannelKind::Pointer => {
            let params = Params::new().with("name", channel.name.as_str());
            tr.t_with(ROLLING, &params)
        }
    }
}

impl VersionPickers<'_> {
    fn select(
        &self,
        picker: VersionPicker,
        options: Vec<SelectOption>,
        value: Option<&str>,
    ) -> AnyElement {
        let id = SharedString::from(picker.id_in(self.place));
        let on_pick = self.on_pick.clone();
        let shown = value.unwrap_or_default().to_string();
        let reported = format!("value={shown}");
        let select = Select::new(id.clone())
            .look(self.look)
            .options(options)
            .value(Some(shown.into()))
            .on_change(move |value, window, cx| on_pick(picker, &value, window, cx));
        div()
            .relative()
            .min_w_0()
            .child(select)
            .child(probe(id, Kind::Select, picker.id(), true, reported))
            .into_any_element()
    }

    pub fn channel(
        &self,
        tr: &Translator,
    ) -> AnyElement {
        let channels = self.picked.channels().iter();
        let options = channels
            .map(|channel| SelectOption::new(channel.name.clone(), channel_label(channel, tr)))
            .collect();
        self.select(
            VersionPicker::Channel,
            options,
            self.picked.selected_channel(),
        )
    }

    pub fn version(&self) -> Option<AnyElement> {
        let channel = self.picked.selected_channel_entry()?;
        if channel.kind == ChannelKind::Pointer {
            return None;
        }
        let versions = self.picked.versions().into_iter();
        let options = versions
            .map(|version| SelectOption::new(version.to_owned(), version.to_owned()))
            .collect();
        let version = self.picked.selected_version();
        Some(self.select(VersionPicker::Version, options, version))
    }
}
