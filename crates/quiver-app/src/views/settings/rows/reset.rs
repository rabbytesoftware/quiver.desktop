use std::rc::Rc;

use gpui::{App, Window};

pub type ResetFn = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct Reset {
    pub is_possible: bool,
    pub act: ResetFn,
}
