use gpui::Context;
use quiver_state::i18n::en::library;
use quiver_ui::ToastKind;

use crate::model::AppModel;

impl AppModel {
    pub fn tell_every_unsaved_edit(
        &self,
        cx: &Context<Self>,
    ) {
        let mut edits = self.services.library.unsaved_edits().subscribe();
        cx.spawn(async move |model, cx| {
            while edits.changed().await.is_ok() {
                let told = model.update(cx, |model, cx| {
                    model.show_toast(ToastKind::Error, model.t(library::NOT_SAVED), cx);
                });
                if told.is_err() {
                    return;
                }
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use gpui::TestAppContext;
    use quiver_state::library::LibraryStore;

    use super::*;
    use crate::demo::testing::demo_services;
    use crate::services::saved_files::LibraryFile;

    const HOST: &str = "local";
    const A_TOAST: Duration = Duration::from_millis(2600);

    #[gpui::test]
    fn every_edit_of_a_library_that_cannot_be_saved_is_told(cx: &mut TestAppContext) {
        let runtime = Box::leak(Box::new(tokio::runtime::Runtime::new().unwrap()));
        let folder = tempfile::tempdir().unwrap();
        let library = LibraryStore::new(Arc::new(LibraryFile::open(folder.path())));
        library.enter(HOST);
        let mut services = demo_services(runtime, cx);
        Arc::get_mut(&mut services).unwrap().library = library.clone();
        let app = cx.update(|cx| AppModel::install(cx, services, true));
        app.update(cx, |app, cx| app.tell_every_unsaved_edit(cx));
        for folder in ["Games", "Films"] {
            library.edit(|tree| tree.add_folder(folder, folder));
            cx.run_until_parked();
            let shown = app.read_with(cx, |app, _| app.toast());
            let line = "Library couldn't be saved";
            assert_eq!(shown, Some((ToastKind::Error, line.into())));
            app.update(cx, |app, cx| app.toast_is_shown(cx));
            cx.executor().advance_clock(A_TOAST);
            cx.run_until_parked();
            assert_eq!(app.read_with(cx, |app, _| app.toast()), None);
        }
    }
}
