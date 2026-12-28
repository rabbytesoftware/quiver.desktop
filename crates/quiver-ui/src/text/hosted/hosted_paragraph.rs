use gpui::prelude::*;
use gpui::{div, App, Window};

use crate::text::hosted::forge_icon::ForgeIcon;
use crate::text::hosted::forge_mark::ForgeMark;
use crate::text::tracked_text::TrackedText;
use crate::text::wrapped_text::wrapping_box;

#[derive(IntoElement)]
pub struct HostedParagraph {
    pub(super) icon: Option<ForgeIcon>,
    pub(super) text: TrackedText,
}

impl HostedParagraph {
    pub(crate) fn rows_at(
        &self,
        width: f32,
        window: &Window,
    ) -> usize {
        self.beside_the_mark(window).rows_at(width, window)
    }

    pub(crate) fn max_lines(
        mut self,
        lines: usize,
    ) -> Self {
        self.text = self.text.max_lines(lines);
        self
    }

    fn mark(
        &self,
        window: &Window,
    ) -> Option<ForgeMark> {
        let look = self.text.look(window);
        Some(ForgeMark {
            icon: self.icon?,
            style: look.style,
            size: look.size,
            line_height: look.line_height,
        })
    }

    fn beside_the_mark(
        &self,
        window: &Window,
    ) -> TrackedText {
        let mark = self.mark(window).map(|mark| mark.width(window));
        self.text.clone().indented(mark.unwrap_or_default())
    }
}

impl RenderOnce for HostedParagraph {
    fn render(
        self,
        window: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let mark = self.mark(window);
        let mark = mark.map(|mark| div().absolute().top_0().left_0().child(mark));
        wrapping_box()
            .relative()
            .children(mark)
            .child(self.beside_the_mark(window))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size, white, AvailableSpace, TestAppContext};

    use super::*;
    use crate::text::hosted::hosted_text::HostedText;

    const NAME: &str = "acme/a-game-with-a-very-long-name@stable";
    const LINE: f32 = 14.0;

    fn paragraph(words: HostedText) -> HostedParagraph {
        words.written(|text| TrackedText::new(text, 10.0, LINE, 0.0, white()).wrap())
    }

    #[gpui::test]
    fn the_rows_it_counts_are_the_rows_it_takes(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        for width in [1000.0, 160.0, 80.0] {
            let words = || HostedText::on(ForgeIcon::GitLab, NAME);
            let rows = cx.update(|window, _| paragraph(words()).rows_at(width, window));
            let room = size(px(width), px(200.0)).map(AvailableSpace::Definite);
            cx.draw(point(px(0.0), px(0.0)), room, |_, _| {
                div()
                    .debug_selector(|| "paragraph".into())
                    .child(paragraph(words()))
            });
            let place = cx.debug_bounds("paragraph").unwrap();
            assert_eq!(place.size.height, px(LINE * rows as f32), "{width}");
            let mark = cx.debug_bounds("forge-mark").unwrap();
            assert_eq!(mark.size.height, px(LINE), "{width}");
        }
    }

    #[gpui::test]
    fn an_icon_narrows_the_first_row_alone(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        let (bare, hosted) = cx.update(|window, _| {
            let widths = |words: HostedText| {
                let text = paragraph(words).beside_the_mark(window);
                let shaped = text.shaped(&text.look(window), window);
                let rows = shaped.rows(Some(px(160.0)));
                let widths = rows.iter().map(|row| shaped.width_of(row));
                widths.collect::<Vec<_>>()
            };
            let hosted = HostedText::on(ForgeIcon::GitHub, NAME);
            (widths(NAME.into()), widths(hosted))
        });
        assert!(bare.len() > 1 && hosted.len() == bare.len());
        assert!(hosted[0] > bare[0], "{hosted:?} {bare:?}");
        assert_eq!(hosted[1..], bare[1..]);
    }
}
