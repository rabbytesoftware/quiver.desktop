use crate::model::Route;

#[derive(Debug, PartialEq)]
pub(super) struct WayBack {
    pub to: Route,
    pub icon: Option<String>,
}

impl WayBack {
    pub(super) fn above(page: &Route) -> Self {
        match page {
            Route::Extensions { app, .. } => Self {
                to: Route::arrow(app.namespace.clone()),
                icon: app.icon.clone(),
            },
            _ => Self {
                to: Route::Home,
                icon: None,
            },
        }
    }
}
