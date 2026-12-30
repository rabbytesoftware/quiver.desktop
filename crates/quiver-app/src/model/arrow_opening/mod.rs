mod arrow_dialog;
mod asked_dialog;

use gpui::Context;
use quiver_state::arrow_details::reading::identity_of;

use super::app_model::AppModel;
use super::route::Route;

pub use arrow_dialog::ArrowDialog;
pub(super) use asked_dialog::AskedDialog;

impl AppModel {
    fn identity(
        &self,
        namespace: &str,
    ) -> String {
        identity_of(&self.services.arrows, namespace)
    }

    pub fn open_arrow(
        &mut self,
        namespace: &str,
        dialog: Option<ArrowDialog>,
        cx: &mut Context<Self>,
    ) {
        let identity = self.identity(namespace);
        let shown = self.route().arrow_namespace();
        if shown.map(|shown| self.identity(shown)).as_ref() != Some(&identity) {
            self.navigate(Route::arrow(namespace), cx);
        }
        self.asked_dialog = dialog.map(|dialog| AskedDialog {
            host: self.services.host.id(),
            identity,
            dialog,
        });
        cx.notify();
    }

    pub fn take_dialog(
        &mut self,
        namespace: &str,
    ) -> Option<ArrowDialog> {
        let (host, identity) = (self.services.host.id(), self.identity(namespace));
        let asked = self
            .asked_dialog
            .take_if(|asked| asked.host == host && asked.identity == identity);
        asked.map(|asked| asked.dialog)
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::views::starting::testing::{core_app, keep, GAME};

    const BARE: &str = "github.com/acme/game";
    const NIGHTLY: &str = "github.com/acme/game@nightly";
    const SETTINGS: Option<ArrowDialog> = Some(ArrowDialog::Settings);

    #[gpui::test]
    async fn the_page_of_the_version_that_is_named_opens(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        app.update(cx, |model, cx| {
            for (kept, from, named, expected) in [
                (&[GAME, NIGHTLY][..], Route::Home, NIGHTLY, NIGHTLY),
                (&[GAME, NIGHTLY], Route::arrow(GAME), NIGHTLY, NIGHTLY),
                (&[GAME, NIGHTLY], Route::arrow(GAME), GAME, GAME),
                (&[GAME], Route::arrow(BARE), GAME, BARE),
            ] {
                let rows: Vec<_> = kept.iter().map(|kept| (*kept, None)).collect();
                keep(model, &rows);
                model.navigate(from.clone(), cx);
                model.open_arrow(named, None, cx);
                assert_eq!(model.route(), &Route::arrow(expected), "{from:?} {named}");
            }
        });
    }

    #[gpui::test]
    async fn a_dialog_is_given_once_and_to_its_own_arrow_only(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        app.update(cx, |model, cx| {
            keep(model, &[(GAME, None), (NIGHTLY, None)]);
            for from in [Route::Home, Route::arrow(GAME)] {
                model.navigate(from, cx);
                model.open_arrow(GAME, SETTINGS, cx);
                assert_eq!(model.take_dialog(NIGHTLY), None);
                assert_eq!(model.take_dialog(GAME), SETTINGS);
                assert_eq!(model.take_dialog(GAME), None);
            }
        });
    }

    #[gpui::test]
    async fn a_dialog_is_forgotten_when_its_page_is_left(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        app.update(cx, |model, cx| {
            let leaves: [fn(&mut AppModel, &mut Context<AppModel>); 4] = [
                |model, cx| model.back(cx),
                |model, cx| model.navigate(Route::Library, cx),
                |model, cx| model.replace(Route::Library, cx),
                |model, cx| model.open_arrow(GAME, None, cx),
            ];
            for leave in leaves {
                model.navigate(Route::Home, cx);
                model.open_arrow(GAME, SETTINGS, cx);
                leave(model, cx);
                assert_eq!(model.take_dialog(GAME), None);
            }
        });
    }

    #[gpui::test]
    async fn a_dialog_asked_on_one_host_does_not_open_on_another(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        app.update(cx, |model, cx| {
            model.open_arrow(GAME, SETTINGS, cx);
            model.services.host.enter("studio");
            assert_eq!(model.take_dialog(GAME), None);
        });
    }
}
