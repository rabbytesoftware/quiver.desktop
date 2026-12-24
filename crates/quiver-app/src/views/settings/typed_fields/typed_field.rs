use gpui::{App, Entity, Subscription, Window};
use quiver_state::settings::TypedValue;
use quiver_ui::InputState;

pub struct TypedField {
    pub held: TypedValue,
    pub is_sent: bool,
    pub input: Entity<InputState>,
    _hearing: Subscription,
}

impl TypedField {
    pub fn new(
        held: TypedValue,
        input: Entity<InputState>,
        hearing: Subscription,
    ) -> Self {
        Self {
            held,
            is_sent: false,
            input,
            _hearing: hearing,
        }
    }

    pub fn follow(
        &mut self,
        value: &TypedValue,
        is_answered: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let is_told = self.is_sent && is_answered;
        let is_new = self.held.text != value.text;
        self.held = value.clone();
        if is_told || is_new {
            self.is_sent = false;
            self.show_held(window, cx);
        }
    }

    pub fn show_held(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) {
        let text = self.held.text.clone();
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }
}
