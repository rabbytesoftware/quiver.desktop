use gpui::{App, Global, WeakEntity};

use super::{CarriedArrow, CarriedRow};

pub(super) struct InTheAir(pub(super) WeakEntity<CarriedRow>);

impl Global for InTheAir {}

impl InTheAir {
    pub(super) fn arrow(cx: &App) -> Option<CarriedArrow> {
        let row = cx.try_global::<Self>()?.0.upgrade()?;
        Some(row.read(cx).arrow.clone())
    }
}
