//! The "installed / available / check / update" rows of quiver.core and of this app. Both update like
//! any other arrow (an ARROW.md lifecycle run by Core), so the same card drives them; the desktop's
//! carries the `QUIVER_RELEASE_*` variables of its own release asset.

use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{ActionFailure, StartAnswer, StartRequest};
use quiver_state::arrow_details::status::{problem_message, LastRunFacts};
use quiver_state::arrow_details::{last_run_facts, RunState};
use quiver_state::domain::{ArrowEntry, QUIVER_CORE_NAMESPACE};
use quiver_state::i18n::en::{arrow, settings as keys};
use quiver_state::namespace::bare_namespace;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::queries::mutations::Mutations;
use quiver_state::settings::core_update::{build_core_update, CoreUpdateInput, CoreUpdateNote};
use quiver_ui::ActiveQuiver;

use super::engine_actions::to_failure;
use super::rows::{probed, row, small_button};
use crate::bridge::spawn_action;
use crate::views::settings::SettingsView;
use crate::views::starting;

#[derive(Default)]
pub struct UpdateCard {
    available: Option<String>,
    update_pending: bool,
    recheck_pending: bool,
    update_error: Option<ActionFailure>,
    recheck_error: Option<ActionFailure>,
    /// The arrow's last run, from its detail: an update Core accepted can still fail afterwards (a checksum
    /// that does not match, a build rolled back), and only that run says why.
    last_run: Option<LastRunFacts>,
    /// The (state, version) the last run was read for: a new one is read when either changes.
    last_run_for: Option<(RunState, String)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Core,
}

impl Which {
    fn namespace(self) -> &'static str {
        match self {
            Self::Core => QUIVER_CORE_NAMESPACE,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Core => "settings.core",
        }
    }
}

fn row_of(
    entries: &[ArrowEntry],
    which: Which,
) -> String {
    entries
        .iter()
        .find(|entry| bare_namespace(&entry.namespace) == which.namespace())
        .map_or_else(
            || which.namespace().to_owned(),
            |entry| entry.namespace.clone(),
        )
}

impl SettingsView {
    fn read_last_run(
        &mut self,
        which: Which,
        identity: String,
        key: (RunState, String),
        cx: &mut Context<Self>,
    ) {
        if self.card(which).last_run_for.as_ref() == Some(&key) {
            return;
        }
        self.card(which).last_run_for = Some(key);
        let (api, handle) = {
            let m = self.app.read(cx);
            (m.services.api.clone(), m.handle().clone())
        };
        spawn_action(
            cx,
            &handle,
            async move { fetch_arrow_detail(api.as_ref(), &identity).await },
            move |this: &mut Self, result, cx| {
                if let Ok(detail) = result {
                    this.card(which).last_run = detail.last_return.as_ref().map(last_run_facts);
                    cx.notify();
                }
            },
        );
    }

    fn card(
        &mut self,
        which: Which,
    ) -> &mut UpdateCard {
        match which {
            Which::Core => &mut self.core,
        }
    }

    pub(in crate::views::settings) fn recheck(
        &mut self,
        which: Which,
        cx: &mut Context<Self>,
    ) {
        let card = self.card(which);
        card.recheck_pending = true;
        card.update_error = None;
        card.recheck_error = None;
        let (mutations, handle) = self.mutations(cx);
        spawn_action(
            cx,
            &handle,
            async move { mutations.recheck_arrow(which.namespace()).await },
            move |this: &mut Self, result, cx| {
                let card = this.card(which);
                card.recheck_pending = false;
                match result {
                    Ok(found) => {
                        card.available = found
                            .available
                            .map(|a| a.reference)
                            .filter(|r| !r.is_empty());
                    }
                    Err(err) => card.recheck_error = Some(to_failure(err)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    pub(in crate::views::settings) fn run_update(
        &mut self,
        which: Which,
        cx: &mut Context<Self>,
    ) {
        let card = self.card(which);
        card.update_pending = true;
        card.update_error = None;
        card.recheck_error = None;
        let model = self.app.read(cx);
        let services = &model.services;
        let request = StartRequest::new(
            &services.host.id(),
            &row_of(&services.arrows.entries(), which),
            Action::Update,
        );
        let (starts, handle) = (services.starts.clone(), model.handle().clone());
        let sent = request.clone();
        let work = async move { starts.start(&sent).await };
        spawn_action(cx, &handle, work, move |this: &mut Self, answer, cx| {
            this.update_answered(which, request, answer, cx);
        });
        cx.notify();
    }

    fn update_answered(
        &mut self,
        which: Which,
        request: StartRequest,
        answer: quiver_state::Result<StartAnswer>,
        cx: &mut Context<Self>,
    ) {
        let card = self.card(which);
        card.update_pending = false;
        match answer {
            Ok(StartAnswer::UpToDate) => card.available = None,
            Ok(StartAnswer::ReleaseFailed(failure)) => {
                card.update_error = Some(ActionFailure {
                    status: None,
                    message: failure.detail,
                });
            }
            Ok(other) => self.app.update(cx, |model, cx| {
                starting::answered(model, request, other, cx)
            }),
            Err(err) => card.update_error = Some(to_failure(err)),
        }
        cx.notify();
    }

    fn mutations(
        &self,
        cx: &Context<Self>,
    ) -> (Mutations, tokio::runtime::Handle) {
        let m = self.app.read(cx);
        (
            Mutations::new(m.services.api.clone(), m.services.queries.clone()),
            m.handle().clone(),
        )
    }
}

/// The three rows of one component.
pub fn update_rows(
    view: &mut SettingsView,
    which: Which,
    cx: &mut Context<SettingsView>,
) -> Vec<AnyElement> {
    let p = cx.quiver().palette;
    let entry = view
        .app
        .read(cx)
        .services
        .arrows
        .entries()
        .into_iter()
        .find(|a| bare_namespace(&a.namespace) == which.namespace());
    let Some(found) = &entry else {
        return Vec::new();
    };
    let state = RunState::from(found.state);
    view.read_last_run(
        which,
        found.namespace.clone(),
        (state, found.version.clone()),
        cx,
    );
    let app = view.app.read(cx);
    let t = |key| app.t(key);
    let card = match which {
        Which::Core => &view.core,
    };
    let resolved = entry
        .as_ref()
        .map(|a| a.version.clone())
        .unwrap_or_default();
    let rows = build_core_update(&CoreUpdateInput {
        resolved_ref: &resolved,
        available_ref: card.available.as_deref(),
        state: entry
            .as_ref()
            .map_or(RunState::Absent, |a| RunState::from(a.state)),
        update_pending: card.update_pending,
        recheck_pending: card.recheck_pending,
        update_error: card.update_error.as_ref(),
        recheck_error: card.recheck_error.as_ref(),
        problem: problem_message(state, card.last_run.as_ref()).as_ref(),
    });
    let description = match &rows.note {
        CoreUpdateNote::Failure(message) => Some(message.clone()),
        CoreUpdateNote::Restarts => Some(match which {
            Which::Core => t(keys::ENGINE_SELF_UPDATE_RESTARTS),
        }),
        CoreUpdateNote::FailedRun(detail) => detail.clone(),
        CoreUpdateNote::None => None,
    };
    let id = which.id();
    let this = cx.entity();
    let mut controls = Vec::new();
    if rows.show_retry {
        let this = this.clone();
        let is_update = rows.retry_is_update;
        controls.push(small_button(
            &format!("{id}.retry"),
            t(arrow::UPDATE_RETRY),
            quiver_ui::ButtonVariant::Outline,
            true,
            move |_, cx| {
                this.update(cx, |v, cx| {
                    if is_update {
                        v.run_update(which, cx)
                    } else {
                        v.recheck(which, cx)
                    }
                })
            },
        ));
    }
    {
        let this = this.clone();
        controls.push(small_button(
            &format!("{id}.check"),
            t(keys::ENGINE_SELF_UPDATE_CHECK),
            quiver_ui::ButtonVariant::Outline,
            rows.check_enabled,
            move |_, cx| this.update(cx, |v, cx| v.recheck(which, cx)),
        ));
    }
    if rows.show_update {
        let updating = !rows.update_enabled;
        controls.push(small_button(
            &format!("{id}.update"),
            t(if updating {
                arrow::ACTION_UPDATING
            } else {
                arrow::ACTION_UPDATE
            }),
            quiver_ui::ButtonVariant::Default,
            rows.update_enabled,
            move |_, cx| this.update(cx, |v, cx| v.run_update(which, cx)),
        ));
    }
    // The value is what the e2e driver reads: the row's own probe carries the label, not the text.
    let value = |name: &str, text: String| {
        probed(
            div()
                .text_size(px(13.))
                .text_color(p.foreground)
                .child(text.clone()),
            format!("{id}.{name}.value"),
            quiver_ui::inspect::Kind::Text,
            text.into(),
            String::new(),
        )
    };
    vec![
        row(
            &p,
            &format!("{id}.installed"),
            t(keys::ENGINE_SELF_UPDATE_INSTALLED),
            None,
            vec![value(
                "installed",
                rows.installed
                    .unwrap_or_else(|| t(keys::ENGINE_SELF_UPDATE_UNKNOWN)),
            )],
        ),
        row(
            &p,
            &format!("{id}.available"),
            t(keys::ENGINE_SELF_UPDATE_AVAILABLE),
            None,
            vec![value(
                "available",
                rows.available
                    .unwrap_or_else(|| t(keys::ENGINE_SELF_UPDATE_CURRENT)),
            )],
        ),
        row(
            &p,
            &format!("{id}.actions"),
            t(keys::ENGINE_SELF_UPDATE_CHECK),
            description.map(Into::into),
            controls,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext, TestAppContext};
    use quiver_state::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
    use quiver_state::core_api::Method;
    use quiver_state::namespace::encode_uri_component;
    use quiver_state::persistence::ArrowCatalogRecord;
    use quiver_state::settings::SettingsTab;
    use quiver_state::Error;
    use serde_json::json;

    use super::*;
    use crate::views::starting::testing::core_app;

    fn failure(message: &str) -> ActionFailure {
        ActionFailure {
            status: None,
            message: message.into(),
        }
    }

    #[gpui::test]
    async fn the_update_is_sent_for_the_version_in_the_library(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        let installed = format!("{QUIVER_CORE_NAMESPACE}@stable");
        let encoded = encode_uri_component(&installed);
        let row = json!({
            "namespace": installed, "name": "Quiver Core", "state": "ready", "user_installed": true
        });
        core.route(Method::Get, &format!("/v0/arrow/{encoded}"), row);
        core.route(
            Method::Get,
            &format!("/v0/arrow/{encoded}/manifest"),
            json!({"namespace": QUIVER_CORE_NAMESPACE, "name": "Quiver Core", "targets": {}}),
        );
        app.update(cx, |model, _| {
            model.services.arrows.show_rows(&[ArrowCatalogRecord {
                namespace: installed.clone(),
                ..ArrowCatalogRecord::default()
            }]);
        });
        let view = cx.new(|cx| SettingsView::new(app, SettingsTab::Engine, cx));
        view.update(cx, |view, cx| view.run_update(Which::Core, cx));
        core.wait_call(Method::Post, &format!("/v0/runtime/{encoded}/update"))
            .await;
    }

    #[gpui::test]
    fn the_card_shows_what_came_of_its_update(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        let view = cx.new(|cx| SettingsView::new(app, SettingsTab::Engine, cx));
        let newer = Some("v2".to_owned());
        let unresolved = ReleaseFailure {
            kind: ReleaseResolveErrorKind::NoAsset,
            detail: "no build for this computer".into(),
        };
        for (answer, available, update_error) in [
            (Ok(StartAnswer::Sent), newer.clone(), None),
            (Ok(StartAnswer::UpToDate), None, None),
            (
                Ok(StartAnswer::ReleaseFailed(unresolved)),
                newer.clone(),
                Some(failure("no build for this computer")),
            ),
            (
                Err(Error::HostChanged),
                newer.clone(),
                Some(to_failure(Error::HostChanged)),
            ),
        ] {
            let request = StartRequest::new("local", QUIVER_CORE_NAMESPACE, Action::Update);
            view.update(cx, |view, cx| {
                view.core = UpdateCard {
                    available: newer.clone(),
                    update_pending: true,
                    ..UpdateCard::default()
                };
                view.update_answered(Which::Core, request, answer, cx);
                let card = &view.core;
                assert_eq!(
                    (
                        card.available.clone(),
                        card.update_pending,
                        card.update_error.clone()
                    ),
                    (available, false, update_error)
                );
            });
        }
    }
}
