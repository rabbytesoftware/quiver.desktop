use gpui::prelude::*;
use gpui::{Div, Stateful};

use crate::surfaces::tooltips::tip::Tip;

pub trait TipExt: Sized {
    fn tip(
        self,
        tip: Tip,
    ) -> Self;
}

impl TipExt for Stateful<Div> {
    fn tip(
        self,
        tip: Tip,
    ) -> Self {
        self.child(tip.probe()).tooltip(tip.builder())
    }
}
