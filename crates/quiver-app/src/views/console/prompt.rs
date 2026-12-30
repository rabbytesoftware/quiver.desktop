use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Focusable, Window};
use gpui_component::input::Input;
use quiver_state::console::Support;
use quiver_state::i18n::en::console as words;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{on_its_baseline, ActiveQuiver, ConsoleRule};

use super::ConsoleDock;

const HEIGHT: f32 = 42.0;
const PADDING_LEFT: f32 = 18.0;
const PADDING_RIGHT: f32 = 12.0;
const GAP: f32 = 10.0;
const TEXT: f32 = 12.5;
const ENTER: &str = "enter";

impl ConsoleDock {
    pub(super) fn prompt(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let palette = cx.quiver().palette;
        let is_reconnecting = self.controller.is_reconnecting();
        let reconnecting = is_reconnecting.then(|| {
            div()
                .flex_none()
                .text_color(palette.muted_foreground)
                .child(quiver_ui::words(
                    self.app.read(cx).t(words::STREAM_RECONNECTING),
                ))
        });
        div()
            .capture_any_mouse_down(cx.listener(|dock, _, _, cx| dock.select_nothing(cx)))
            .flex_none()
            .h(px(HEIGHT))
            .flex()
            .items_center()
            .gap(px(GAP))
            .pl(px(PADDING_LEFT))
            .pr(px(PADDING_RIGHT))
            .relative()
            .pt(px(ConsoleRule::THICKNESS))
            .font_family(FontFamily::Mono.family())
            .text_size(px(TEXT))
            .text_color(palette.foreground)
            .child(ConsoleRule::on(self.card.clone()))
            .child(self.field(window, cx))
            .children(reconnecting)
            .into_any_element()
    }

    fn field(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let is_focused = self.input.read(cx).focus_handle(cx).is_focused(window);
        let state = match is_focused {
            true => "[focused]",
            false => "",
        };
        let has_console = self.controller.state.support != Support::Unsupported;
        let is_empty = self.input.read(cx).value().is_empty();
        let input = Input::new(&self.input)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .px_0()
            .text_size(px(TEXT))
            .when(is_empty, |input| {
                input.opacity(quiver_ui::Input::HINT_OPACITY)
            });
        let probe = probe("console.input", Kind::Input, "command", has_console, state);
        div()
            .debug_selector(|| "console.input".into())
            .on_key_down(|event, _, cx| {
                if event.keystroke.key == ENTER {
                    cx.stop_propagation();
                }
            })
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .child(on_its_baseline(input, window).w_full())
            .child(probe)
    }
}
