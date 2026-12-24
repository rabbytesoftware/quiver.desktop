use gpui::Context;
use quiver_state::i18n::en::{app, library};
use quiver_state::i18n::Key;
use quiver_state::observable::Store;
use quiver_ui::ToastKind;

use crate::model::AppModel;

fn tell_once(
    unreadable: &Store<bool>,
    words: Key,
    cx: &Context<AppModel>,
) {
    let (unreadable, mut changes) = (unreadable.clone(), unreadable.subscribe());
    cx.spawn(async move |model, cx| {
        while !unreadable.snapshot() {
            if changes.changed().await.is_err() {
                return;
            }
        }
        let told = model.update(cx, |model, cx| {
            model.pin_toast(ToastKind::Error, model.t(words), cx);
        });
        if told.is_err() {
            log::debug!("the app closed before a toast was shown");
        }
    })
    .detach();
}

impl AppModel {
    pub fn tell_what_was_unreadable(
        &self,
        cx: &Context<Self>,
    ) {
        let services = &self.services;
        tell_once(
            services.saved.unreadable(),
            app::SAVED_SETTINGS_UNREADABLE,
            cx,
        );
        tell_once(services.library.unreadable(), library::UNREADABLE, cx);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use gpui::TestAppContext;
    use quiver_state::library::LibraryStore;
    use quiver_state::persistence::{InMemoryKeyValueStore, KeyValueStore};
    use quiver_state::saved_settings::{MemorySecrets, MemorySettingsFile, SavedSettings};

    use super::*;
    use crate::demo::testing::demo_services;

    const HOST: &str = "local";
    const A_LONG_TIME: Duration = Duration::from_secs(60);

    fn damaged_settings() -> SavedSettings {
        let file = MemorySettingsFile::default();
        file.lock().insert(HOST.into(), "broken".into());
        SavedSettings::new(Arc::new(file), Arc::new(MemorySecrets::default()))
    }

    fn damaged_library() -> LibraryStore {
        let saved = InMemoryKeyValueStore::new();
        saved.set(HOST, "{not a tree").unwrap();
        LibraryStore::new(Arc::new(saved))
    }

    #[gpui::test]
    async fn each_file_that_could_not_be_read_is_told_once_and_in_turn(cx: &mut TestAppContext) {
        let mut services = demo_services(cx).await;
        let library = damaged_library();
        let wired = Arc::get_mut(&mut services).unwrap();
        wired.saved = damaged_settings();
        wired.library = library.clone();
        let app = cx.update(|cx| AppModel::install(cx, services, true));
        app.update(cx, |app, cx| app.tell_what_was_unreadable(cx));
        cx.run_until_parked();
        library.enter(HOST);
        cx.run_until_parked();
        library.enter(HOST);
        for line in [
            Some("Saved settings couldn't be read"),
            Some("Saved library couldn't be read"),
            None,
        ] {
            let shown = app.read_with(cx, |app, _| app.toast());
            assert_eq!(shown, line.map(|line| (ToastKind::Error, line.into())));
            cx.executor().advance_clock(A_LONG_TIME);
            cx.run_until_parked();
            assert_eq!(app.read_with(cx, |app, _| app.toast()), shown);
            app.update(cx, AppModel::close_pinned_toast);
        }
    }
}
