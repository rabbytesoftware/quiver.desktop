use gpui::Styled;

pub trait CutShort: Styled + Sized {
    fn cut_short(self) -> Self {
        self.overflow_hidden().text_ellipsis().line_clamp(1)
    }
}

impl<T: Styled> CutShort for T {}

#[cfg(test)]
mod tests {
    use gpui::prelude::*;
    use gpui::{div, px, Context, StyledText, TestAppContext, TextLayout, Window};

    use super::*;

    const NAME: &str = "A long name of an arrow";

    struct Row {
        width: f32,
        layout: TextLayout,
    }

    impl Render for Row {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let name = StyledText::new(NAME);
            self.layout = name.layout().clone();
            let label = div().flex().flex_col().flex_1().min_w_0();
            let label = label.child(div().cut_short().child(name));
            div()
                .flex()
                .w(px(self.width))
                .text_size(px(10.0))
                .child(label)
        }
    }

    fn shown(
        width: f32,
        cx: &mut TestAppContext,
    ) -> String {
        let (row, cx) = cx.add_window_view(|_, _| Row {
            width,
            layout: TextLayout::default(),
        });
        row.read_with(cx, |row, _| row.layout.text())
    }

    #[gpui::test]
    fn a_name_without_room_ends_in_an_ellipsis(cx: &mut TestAppContext) {
        assert_eq!(shown(400.0, cx), NAME);
        let cut = shown(60.0, cx);
        let begun = cut.strip_suffix('…').expect("it ends in an ellipsis");
        assert!(NAME.starts_with(begun), "{cut}");
    }
}
