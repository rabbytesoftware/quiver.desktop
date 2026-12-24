use gpui::{App, Entity, Subscription, Window};
use quiver_state::settings::TypedValue;
use quiver_ui::InputState;

pub struct TypedField {
    pub held: TypedValue,
    sent: Option<String>,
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
            sent: None,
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
        let is_told = self.sent.is_some() && is_answered;
        let is_new = self.held.text != value.text;
        self.held = value.clone();
        if is_told || is_new {
            self.sent = None;
            self.show_held(window, cx);
        }
    }

    pub fn unsent(
        &self,
        cx: &App,
    ) -> Option<String> {
        let typed = self.input.read(cx).value();
        let typed = typed.trim();
        let last = self.sent.as_ref().unwrap_or(&self.held.text);
        (typed != last).then(|| typed.to_owned())
    }

    pub fn begin_send(
        &mut self,
        typed: String,
    ) {
        self.sent = Some(typed);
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
