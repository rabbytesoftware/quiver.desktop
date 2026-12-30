use gpui::prelude::*;
use gpui::{div, App, SharedString, Window};

use crate::text::cut_text::{line_height, CutText};
use crate::text::hosted::forge_icon::ForgeIcon;
use crate::text::hosted::forge_mark::ForgeMark;

#[derive(IntoElement)]
pub struct HostedLine {
    pub(super) icon: Option<ForgeIcon>,
    pub(super) text: SharedString,
}

impl RenderOnce for HostedLine {
    fn render(
        self,
        window: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let text = CutText::new(self.text);
        let Some(icon) = self.icon else {
            return text.into_any_element();
        };
        let style = window.text_style();
        let mark = ForgeMark {
            icon,
            size: style.font_size.to_pixels(window.rem_size()),
            line_height: line_height(&style, window),
            style,
        };
        div()
            .flex()
            .min_w_0()
            .child(mark)
            .child(text)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        point, px, size, AvailableSpace, Bounds, Pixels, TestAppContext, VisualTestContext,
    };

    use super::*;
    use crate::text::hosted::hosted_text::HostedText;

    const NAME: &str = "acme/a-game-with-a-very-long-name@stable";

    fn places(
        width: f32,
        cx: &mut VisualTestContext,
    ) -> [Bounds<Pixels>; 2] {
        let room = size(px(width), px(100.0)).map(AvailableSpace::Definite);
        cx.draw(point(px(0.0), px(0.0)), room, |_, _| {
            let line = HostedText::on(ForgeIcon::GitHub, NAME).on_one_line();
            div().debug_selector(|| "line".into()).w_full().child(line)
        });
        ["forge-mark", "line"].map(|part| cx.debug_bounds(part).expect(part))
    }

    #[gpui::test]
    fn the_icon_keeps_its_size_when_the_text_is_cut(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        let [whole, line] = places(1000.0, cx);
        assert!(whole.size.width > px(0.0));
        for width in [100.0, 40.0] {
            let [mark, cut] = places(width, cx);
            assert_eq!(mark, whole, "{width}");
            let expected = size(px(width), line.size.height);
            assert_eq!(cut.size, expected, "{width}");
        }
    }
}
