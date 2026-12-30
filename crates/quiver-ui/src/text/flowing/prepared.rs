use std::rc::Rc;

use gpui::Hitbox;

use crate::text::flowing::laid_text::LaidText;

pub(super) struct Prepared {
    pub text: Rc<LaidText>,
    pub whole: Hitbox,
    pub links: Vec<Hitbox>,
}
