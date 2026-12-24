use gpui::Context;
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::theme::{NamedArt, PageArt};

use super::{inspect_dialog, settings_dialog, ArrowPageView};
use crate::model::{ArrowDialog, Route};

impl ArrowPageView {
    pub(super) fn open_settings(
        &mut self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) {
        settings_dialog::open(&self.arrow, &mut self.settings, section, cx);
    }

    pub(super) fn open_the_asked_dialog(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(meta) = arrow.page().map(|page| page.meta.clone()) else {
            return;
        };
        let asked = arrow.asked().to_owned();
        let dialog = self.app.update(cx, |app, _| app.take_dialog(&asked));
        match dialog {
            Some(ArrowDialog::Settings) if meta.has_settings => {
                self.open_settings(SettingsSection::General, cx);
            }
            Some(ArrowDialog::Variables) if meta.has_settings => {
                self.open_settings(SettingsSection::Variables, cx);
            }
            Some(ArrowDialog::Inspect) if meta.can_inspect => {
                inspect_dialog::open(&self.arrow, cx);
            }
            Some(_) | None => {}
        }
    }

    pub(super) fn show_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        let asked = arrow.asked().to_owned();
        let hero = arrow.page().map(|page| page.hero.clone());
        let Some(hero) = hero else {
            return;
        };
        let art = NamedArt::Opened(PageArt {
            namespace: asked.clone(),
            banner: hero.banner,
            icon: hero.icon,
        });
        let page = Route::arrow(asked);
        self.app.update(cx, |app, cx| app.name_art(page, art, cx));
    }
}
