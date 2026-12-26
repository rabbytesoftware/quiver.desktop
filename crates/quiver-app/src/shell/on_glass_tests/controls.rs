use gpui::prelude::*;
use gpui::{div, AnyElement, Context, Div, Entity, Fill, Stateful, Window};
use quiver_ui::{HostTab, IconName, InputState, ModeBar, SearchInput, TreeRow};

const BAR: f32 = 280.0;

pub(super) struct Controls {
    search: Entity<InputState>,
    pub(super) backgrounds: Vec<Fill>,
}

impl Controls {
    pub(super) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            search: cx.new(|cx| InputState::new(window, cx)),
            backgrounds: Vec::new(),
        }
    }
}

fn background_of(control: &mut AnyElement) -> Fill {
    let drawn = match control.downcast_mut::<Stateful<Div>>() {
        Some(control) => control.style().background.clone(),
        None => {
            let control = control.downcast_mut::<Div>().expect("a box");
            control.style().background.clone()
        }
    };
    drawn.expect("a background")
}

impl Render for Controls {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let host = |name: &'static str| HostTab::new(name, name, IconName::Gear);
        let mut controls = [
            SearchInput::new("search", &self.search)
                .render(window, cx)
                .into_any_element(),
            ModeBar::new("modes", BAR, Vec::new(), |_, _, _| {})
                .render(window, cx)
                .into_any_element(),
            TreeRow::new("row", div(), "Row")
                .render(window, cx)
                .into_any_element(),
            host("shown")
                .selected(true)
                .render(window, cx)
                .into_any_element(),
            host("other").render(window, cx).into_any_element(),
        ];
        self.backgrounds = controls.iter_mut().map(background_of).collect();
        let named = ["search", "modes", "row", "shown", "other"].into_iter();
        let places = named.zip(controls).map(|(name, control)| {
            div()
                .debug_selector(move || format!("{name}-place"))
                .child(control)
        });
        div().children(places)
    }
}
