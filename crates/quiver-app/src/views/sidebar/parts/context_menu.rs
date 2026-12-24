use gpui::{Context, IntoElement, Pixels, Point};
use quiver_platform::platform_key;
use quiver_state::arrow_details::{facts_from_detail, ArrowFacts, RunState};
use quiver_state::i18n::en::arrow;
use quiver_state::i18n::Translator;
use quiver_state::namespace::bare_namespace;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::sidebar::{arrow_menu_items, ArrowMenuItem};
use quiver_ui::{ContextMenu, MenuItem};

use super::super::Sidebar;
use crate::model::{AppModel, Route};
use crate::services::native_menu::{popup, MenuAnchor, MenuEntry, Picked};
use crate::views::starting;

const DETAIL_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Clone)]
pub struct RowMenu {
    pub namespace: String,
    pub items: Vec<ArrowMenuItem>,
    pub position: Point<Pixels>,
}

fn menu_label(
    item: &ArrowMenuItem,
    tr: &Translator,
) -> String {
    let label = tr.t(item.label);
    match item.via_details {
        true => format!("{label}…"),
        false => label,
    }
}

fn choose(
    app: &gpui::Entity<AppModel>,
    namespace: &str,
    item: Option<&ArrowMenuItem>,
    cx: &mut gpui::App,
) {
    match item {
        Some(item) if !item.via_details => starting::run(app, namespace, item.kind, cx),
        _ => {
            let route = Route::Arrow {
                namespace: bare_namespace(namespace).to_owned(),
            };
            app.update(cx, |m, cx| m.navigate(route, cx));
        }
    }
}

impl Sidebar {
    pub(in crate::views::sidebar) fn open_row_menu(
        &mut self,
        namespace: String,
        position: Point<Pixels>,
        anchor: MenuAnchor,
        cx: &mut Context<Self>,
    ) {
        if self.menu_busy {
            return;
        }
        let model = self.app.read(cx);
        let Some(entry) = model
            .services
            .arrows
            .entries()
            .into_iter()
            .find(|a| a.namespace == namespace)
        else {
            return;
        };
        self.menu_busy = true;
        let tr = model.translator;
        let fallback = ArrowFacts {
            namespace: entry.namespace.clone(),
            name: entry.name.clone(),
            state: RunState::from(entry.state),
            user_installed: true,
            resolved_ref: entry.version.clone(),
            ..ArrowFacts::default()
        };
        let demo = model
            .demo
            .then(|| crate::views::arrow_details::demo::detail(&entry));
        let api = model.services.api.clone();
        let full = entry.namespace.clone();
        let detail = model.handle().spawn(async move {
            if let Some(detail) = demo {
                return Some(detail);
            }
            tokio::time::timeout(DETAIL_WAIT, fetch_arrow_detail(api.as_ref(), &full))
                .await
                .ok()?
                .ok()
        });
        let app = self.app.clone();
        cx.spawn(async move |this, cx| {
            let facts = match detail.await {
                Ok(Some(detail)) => facts_from_detail(&detail, &platform_key()),
                _ => fallback,
            };
            let items = arrow_menu_items(&facts);
            let mut entries = vec![
                MenuEntry::Item(tr.t(arrow::MENU_DETAILS)),
                MenuEntry::Separator,
            ];
            entries.extend(
                items
                    .iter()
                    .map(|item| MenuEntry::Item(menu_label(item, &tr))),
            );
            let picked = popup(anchor, entries, cx).await;
            this.update(cx, |sidebar, cx| {
                sidebar.menu_busy = false;
                match picked {
                    Picked::Item(0) => choose(&app, &namespace, None, cx),
                    Picked::Item(ix) => choose(&app, &namespace, items.get(ix - 2), cx),
                    Picked::Dismissed => {}
                    Picked::Unavailable if cfg!(target_os = "linux") => {
                        sidebar.context = Some(RowMenu {
                            namespace,
                            items,
                            position,
                        });
                        cx.notify();
                    }
                    Picked::Unavailable => {
                        log::warn!("the native context menu could not be shown for {namespace}");
                    }
                }
            })
            .ok();
        })
        .detach();
    }
}

pub fn context_menu(
    sidebar: &Sidebar,
    cx: &mut Context<Sidebar>,
) -> Option<impl IntoElement> {
    let RowMenu {
        namespace,
        items,
        position,
    } = sidebar.context.clone()?;
    let app = sidebar.app.clone();
    let this = cx.entity();
    let tr = app.read(cx).translator;
    let details = {
        let (app, namespace) = (app.clone(), namespace.clone());
        MenuItem::new(tr.t(arrow::MENU_DETAILS))
            .on_select(move |_, cx| choose(&app, &namespace, None, cx))
    };
    let mut menu = ContextMenu::new("sidebar-row-menu", position)
        .probes("sidebar.menu")
        .on_dismiss(move |_, cx| {
            this.update(cx, |s, cx| {
                s.context = None;
                cx.notify();
            })
        })
        .item(details)
        .separator();
    for item in items {
        let label = menu_label(&item, &tr);
        let (app, namespace) = (app.clone(), namespace.clone());
        menu = menu.item(
            MenuItem::new(label).on_select(move |_, cx| choose(&app, &namespace, Some(&item), cx)),
        );
    }
    Some(menu)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::arrow_details::ArrowActionKind;
    use quiver_state::core_api::Method;

    use super::*;
    use crate::views::starting::testing::{core_app, GAME, STOP_GAME};

    fn stop(via_details: bool) -> ArrowMenuItem {
        ArrowMenuItem {
            kind: ArrowActionKind::Stop,
            label: arrow::ACTION_STOP,
            via_details,
        }
    }

    #[gpui::test]
    async fn an_item_runs_on_the_version_of_its_own_row(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        cx.update(|cx| choose(&app, GAME, Some(&stop(false)), cx));
        core.wait_call(Method::Post, STOP_GAME).await;
        assert_eq!(
            app.read_with(cx, |model, _| model.route().clone()),
            Route::Home
        );
    }

    #[gpui::test]
    fn details_and_an_item_that_needs_input_open_the_page(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        for item in [None, Some(stop(true))] {
            app.update(cx, |model, cx| model.navigate(Route::Home, cx));
            cx.update(|cx| choose(&app, GAME, item.as_ref(), cx));
            assert_eq!(
                app.read_with(cx, |model, _| model.route().clone()),
                Route::Arrow {
                    namespace: bare_namespace(GAME).to_owned()
                }
            );
        }
        assert_eq!(core.calls(), []);
    }
}
