use gpui::prelude::*;
use gpui::{div, App, Pixels, TextStyle, Window};

use crate::pictures::icon::Icon;
use crate::text::baseline::baseline_of;
use crate::text::hosted::forge_icon::ForgeIcon;

const LETTERS: &str = "H";
const HEIGHT: f32 = 1.2;
const GAP: f32 = 1.0 / 3.0;

#[derive(IntoElement)]
pub(super) struct ForgeMark {
    pub icon: ForgeIcon,
    pub style: TextStyle,
    pub size: Pixels,
    pub line_height: Pixels,
}

impl ForgeMark {
    fn height(&self) -> Pixels {
        self.size * HEIGHT
    }

    pub(super) fn width(&self) -> Pixels {
        let height = self.height();
        self.icon.drawing().width_when_drawn(height) + height * GAP
    }

    fn middle_of_the_capitals(
        &self,
        window: &Window,
    ) -> Pixels {
        let text = window.text_system();
        let runs = [self.style.to_run(LETTERS.len())];
        let line = text.shape_line(LETTERS.into(), self.size, &runs, None);
        let font = text.resolve_font(&self.style.font());
        baseline_of(&line, self.line_height) - text.cap_height(font, self.size) / 2.0
    }
}

impl RenderOnce for ForgeMark {
    fn render(
        self,
        window: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let (drawing, height) = (self.icon.drawing(), self.height());
        let side = drawing.side_when_drawn(height);
        let above = self.middle_of_the_capitals(window) - height / 2.0;
        let icon = Icon::new(self.icon.name())
            .size(side)
            .color(self.style.color);
        div()
            .debug_selector(|| "forge-mark".into())
            .relative()
            .flex_none()
            .w(self.width())
            .h(self.line_height)
            .child(
                div()
                    .debug_selector(|| "forge-icon".into())
                    .absolute()
                    .left(-drawing.left_in(side))
                    .top(above - drawing.top_in(side))
                    .child(icon),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size, AvailableSpace, FontWeight, TestAppContext};

    use super::*;

    const SIZE: f32 = 10.5;
    const LINE: f32 = 14.0;
    const LAID_ON_A_PIXEL: f32 = 0.5;

    #[gpui::test]
    fn the_icon_is_larger_than_the_capitals_and_in_their_middle_at_every_weight(
        cx: &mut TestAppContext
    ) {
        let cx = cx.add_empty_window();
        for icon in [ForgeIcon::GitHub, ForgeIcon::GitLab] {
            for weight in [FontWeight::NORMAL, FontWeight::SEMIBOLD] {
                let mark = move || ForgeMark {
                    icon,
                    style: TextStyle {
                        font_weight: weight,
                        ..TextStyle::default()
                    },
                    size: px(SIZE),
                    line_height: px(LINE),
                };
                let middle = cx.update(|window, _| mark().middle_of_the_capitals(window));
                let room = size(px(100.0), px(100.0)).map(AvailableSpace::Definite);
                cx.draw(point(px(0.0), px(0.0)), room, |_, _| div().child(mark()));
                let placed = cx.debug_bounds("forge-icon").unwrap();
                let (drawing, side) = (icon.drawing(), placed.size.width);
                let height = side * (drawing.height / 256.0);
                let top = placed.origin.y + drawing.top_in(side);
                let left = placed.origin.x + drawing.left_in(side);
                let found = [height, top + height / 2.0, left].map(f32::from);
                let wanted = [SIZE * 1.2, f32::from(middle), 0.0];
                let off = found.iter().zip(wanted).map(|(is, was)| (is - was).abs());
                assert!(
                    off.fold(0.0, f32::max) < LAID_ON_A_PIXEL,
                    "{found:?} {wanted:?}"
                );
                let line = cx.debug_bounds("forge-mark").unwrap();
                assert_eq!(line.size.height, px(LINE), "{icon:?}");
            }
        }
    }
}
