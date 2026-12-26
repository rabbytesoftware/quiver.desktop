use gpui::{Entity, Global};

use super::AppModel;

pub(super) struct AppHandle(pub(super) Entity<AppModel>);

impl Global for AppHandle {}
