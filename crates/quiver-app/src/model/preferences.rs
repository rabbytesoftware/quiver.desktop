use gpui::Context;
use quiver_state::console::build_info::{BuildDescriptor, BuildIndicatorSetting, DesktopStamp};
use quiver_state::i18n::{detect_locale, LocalePreference, Translator};
use quiver_state::settings::preferences::{
    load_build_indicator, save_build_indicator, save_lists_unfit, save_locale,
    save_show_self_components,
};

use super::AppModel;
use crate::services::AppServices;

const SECOND_MS: i64 = 1000;
const FORCED_LOCALE: &str = "QUIVER_LOCALE";

pub fn desktop_build(services: &AppServices) -> BuildDescriptor {
    let info = services.release.build_info();
    let built_at = info
        .stamp
        .built_at
        .and_then(|seconds| i64::try_from(seconds).ok());
    BuildDescriptor::from(DesktopStamp {
        channel: info.channel.clone(),
        label: info.stamp.label.clone(),
        built_at_ms: built_at.map(|seconds| seconds * SECOND_MS),
    })
}

pub fn build_indicator(model: &AppModel) -> BuildIndicatorSetting {
    let channel = desktop_build(&model.services).channel;
    load_build_indicator(model.services.key_value.as_ref(), channel)
}

impl AppModel {
    pub fn speak(
        &mut self,
        preference: LocalePreference,
        cx: &mut Context<Self>,
    ) {
        save_locale(self.services.key_value.as_ref(), preference);
        let forced = std::env::var(FORCED_LOCALE).ok();
        let locale = preference.resolve(detect_locale(&[]), forced.as_deref());
        self.translator = Translator::new(locale);
        cx.notify();
    }

    pub fn show_own_arrows(
        &mut self,
        is_shown: bool,
        cx: &mut Context<Self>,
    ) {
        self.show_self_components = is_shown;
        save_show_self_components(self.services.key_value.as_ref(), is_shown);
        cx.notify();
    }

    pub fn lists_unfit(&self) -> bool {
        self.lists_unfit
    }

    pub fn list_unfit(
        &mut self,
        is_listed: bool,
        cx: &mut Context<Self>,
    ) {
        self.lists_unfit = is_listed;
        save_lists_unfit(self.services.key_value.as_ref(), is_listed);
        cx.notify();
    }

    pub fn lists_only_for(&self) -> Option<String> {
        if self.lists_unfit {
            return None;
        }
        self.services.host.platform()
    }

    pub fn show_builds(
        &mut self,
        is_shown: bool,
        cx: &mut Context<Self>,
    ) {
        let mut indicator = build_indicator(self);
        indicator.set(is_shown);
        self.keep_indicator(&indicator, cx);
    }

    pub fn reset_builds(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let mut indicator = build_indicator(self);
        indicator.reset();
        self.keep_indicator(&indicator, cx);
    }

    fn keep_indicator(
        &self,
        indicator: &BuildIndicatorSetting,
        cx: &mut Context<Self>,
    ) {
        save_build_indicator(self.services.key_value.as_ref(), indicator);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, TestAppContext};

    use super::*;
    use crate::demo::testing::demo_app;

    #[gpui::test]
    async fn what_was_chosen_to_be_listed_is_still_chosen_after_a_restart(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        for is_listed in [false, true] {
            let services = app.update(cx, |app, cx| {
                app.list_unfit(is_listed, cx);
                app.services.clone()
            });
            let restarted = cx.new(|_| AppModel::new(services, true));
            let kept = restarted.read_with(cx, |app, _| app.lists_unfit());
            assert_eq!(kept, is_listed);
        }
    }
}
