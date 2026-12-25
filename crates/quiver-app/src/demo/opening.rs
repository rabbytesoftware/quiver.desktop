use std::rc::Rc;

use gpui::{AnyWindowHandle, App, Entity, Window};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::consent::{ConsentArrow, ConsentQuestion};
use quiver_state::domain::{ArrowDetail, ConsentPermission};
use quiver_state::extensions::RemovalQuestion;
use quiver_ui::ToastKind;

use super::arrow::detail;
use crate::arrow_windows::open_window_of;
use crate::model::AppModel;
use crate::views::{consent, removal};

const OPENING: &str = "QUIVER_DEMO_OPEN";
const MESSAGE: &str = "Minecraft Server is installed.";
const FAILURE: &str = "Home Lab could not be reached.";
const UNREADABLE: &str = "Quiver couldn't read what it saved, and began anew.";
const EXTENSIONS: [&str; 2] = ["Pixelmon Assets", "World Edit"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    Consent(String),
    Removal(String),
    OwnWindow(String),
    Success,
    Failure,
    Pinned,
}

impl Opening {
    pub fn from_environment() -> Option<Self> {
        Self::parse(&std::env::var(OPENING).ok()?)
    }

    fn parse(spec: &str) -> Option<Self> {
        let (kind, arrow) = spec.split_once(':').unwrap_or((spec, ""));
        Some(match kind {
            "consent" => Self::Consent(arrow.into()),
            "removal" => Self::Removal(arrow.into()),
            "window" => Self::OwnWindow(arrow.into()),
            "toast" => Self::Success,
            "toast-failed" => Self::Failure,
            "toast-pinned" => Self::Pinned,
            _ => return None,
        })
    }

    pub fn show(
        self,
        app: &Entity<AppModel>,
        main: AnyWindowHandle,
        cx: &mut App,
    ) {
        match self {
            Self::Consent(arrow) => ask_for_consent(app, &arrow, cx),
            Self::Removal(arrow) => {
                let asked = main.update(cx, |_, window, cx| ask_to_remove(app, arrow, window, cx));
                if let Err(error) = asked {
                    log::error!("the demo has no window to ask in: {error}");
                }
            }
            Self::OwnWindow(arrow) => {
                let identity = app.read(cx).services.arrows.row_named(&arrow);
                let identity = identity.map_or(arrow, |row| row.namespace);
                open_window_of(app, &identity, cx);
            }
            Self::Success => app.update(cx, |app, cx| {
                app.show_toast(ToastKind::Success, MESSAGE, cx);
            }),
            Self::Failure => app.update(cx, |app, cx| {
                app.show_toast(ToastKind::Error, FAILURE, cx);
            }),
            Self::Pinned => app.update(cx, |app, cx| {
                app.pin_toast(ToastKind::Error, UNREADABLE, cx);
            }),
        }
    }
}

fn asked_of(detail: &ArrowDetail) -> Vec<ConsentPermission> {
    let names = detail.netbridge.iter().map(|port| port.name.clone());
    vec![ConsentPermission {
        kind: "internet".into(),
        arrow: detail.namespace.clone(),
        ports: names.collect(),
    }]
}

fn ask_for_consent(
    app: &Entity<AppModel>,
    arrow: &str,
    cx: &mut App,
) {
    let model = app.read(cx);
    let Some(row) = model.services.arrows.row_named(arrow) else {
        return log::error!("the demo has no {arrow}");
    };
    let (host, detail, action) = (model.services.host.id(), detail(&row), Action::Start);
    let asked = asked_of(&detail);
    let arrows = [ConsentArrow::of(&detail)];
    let question = ConsentQuestion::new(&detail, &action, &asked, asked.clone(), &arrows);
    let request = StartRequest::new(&host, &detail.namespace, action);
    app.update(cx, |model, cx| {
        consent::open(model, request, question, Rc::new(|_, _| {}), cx);
    });
}

fn ask_to_remove(
    app: &Entity<AppModel>,
    arrow: String,
    window: &mut Window,
    cx: &mut App,
) {
    let question = RemovalQuestion {
        removal: Removal::Uninstall,
        arrow: app.read(cx).services.arrows.name_of(&arrow),
        extensions: EXTENSIONS.map(String::from).into(),
    };
    let asking = removal::Asking {
        arrow,
        question,
        on_yes: Box::new(|_| {}),
    };
    removal::ask(
        app,
        removal::AskedRemoval::default(),
        |_| Some(asking),
        window,
        cx,
    )
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_opens_what_it_stands_for() {
        let arrow = || "github.com/a/b".to_owned();
        for (spec, wanted) in [
            ("consent:github.com/a/b", Some(Opening::Consent(arrow()))),
            ("removal:github.com/a/b", Some(Opening::Removal(arrow()))),
            ("window:github.com/a/b", Some(Opening::OwnWindow(arrow()))),
            ("toast", Some(Opening::Success)),
            ("toast-failed", Some(Opening::Failure)),
            ("toast-pinned", Some(Opening::Pinned)),
            ("nope", None),
        ] {
            assert_eq!(Opening::parse(spec), wanted, "{spec}");
        }
    }
}
