use gpui::prelude::*;
use gpui::{
    point, px, size, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, ShapedLine, SharedString, Style, TextStyle, Window,
};

use crate::text::baseline::shift_to_its_baseline;
use crate::text::digit_runs::runs_of;

const ELLIPSIS: &str = "…";

pub struct CutText {
    text: SharedString,
    kept_end: Option<SharedString>,
}

impl CutText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            kept_end: None,
        }
    }

    pub fn keeping_end(
        mut self,
        end: Option<SharedString>,
    ) -> Self {
        self.kept_end = end;
        self
    }

    pub(crate) fn whole_width(
        &self,
        style: &TextStyle,
        window: &Window,
    ) -> Pixels {
        shaped(self.text.clone(), style, window).width.ceil()
    }

    fn cut_before_its_end(
        &self,
        room: Pixels,
        style: &TextStyle,
        window: &Window,
        cx: &App,
    ) -> Option<ShapedLine> {
        let end = self.kept_end.clone()?;
        let begun = self.text.strip_suffix(end.as_ref())?;
        let left = room - shaped(end.clone(), style, window).width;
        let begun = shaped(begun.to_owned().into(), style, window);
        let begun = cut_to(left, begun, style, window, cx).text;
        let line = shaped(format!("{begun}{end}").into(), style, window);
        Some(line).filter(|line| line.width.ceil() <= room.ceil())
    }

    fn shown_in(
        &self,
        room: Pixels,
        style: &TextStyle,
        window: &Window,
        cx: &App,
    ) -> ShapedLine {
        let whole = shaped(self.text.clone(), style, window);
        if whole.width.ceil() <= room.ceil() {
            return whole;
        }
        self.cut_before_its_end(room, style, window, cx)
            .unwrap_or_else(|| cut_to(room, whole, style, window, cx))
    }
}

fn shaped(
    text: SharedString,
    style: &TextStyle,
    window: &Window,
) -> ShapedLine {
    let text = match text.contains('\n') {
        true => text.replace('\n', " ").into(),
        false => text,
    };
    let runs = runs_of(&text, style);
    let font_size = style.font_size.to_pixels(window.rem_size());
    window
        .text_system()
        .shape_line(text, font_size, &runs, None)
}

fn cut_to(
    room: Pixels,
    line: ShapedLine,
    style: &TextStyle,
    window: &Window,
    cx: &App,
) -> ShapedLine {
    if line.width.ceil() <= room.ceil() {
        return line;
    }
    let font_size = style.font_size.to_pixels(window.rem_size());
    let mut runs = vec![style.to_run(line.text.len())];
    let mut wrapper = cx.text_system().line_wrapper(style.font(), font_size);
    let cut = wrapper.truncate_line(line.text, room, ELLIPSIS, &mut runs);
    shaped(cut, style, window)
}

pub(super) fn line_height(
    style: &TextStyle,
    window: &Window,
) -> Pixels {
    let font_size = style.font_size.to_pixels(window.rem_size());
    let line_height = style.line_height;
    line_height.to_pixels(font_size.into(), window.rem_size())
}

impl IntoElement for CutText {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for CutText {
    type RequestLayoutState = TextStyle;
    type PrepaintState = ShapedLine;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, TextStyle) {
        let look = window.text_style();
        let whole = self.whole_width(&look, window);
        let height = line_height(&look, window);
        let mut style = Style::default();
        style.min_size.width = px(0.0).into();
        let layout = window.request_measured_layout(style, move |known, available, _, _| {
            let room = match available.width {
                AvailableSpace::Definite(room) => room.min(whole),
                AvailableSpace::MinContent | AvailableSpace::MaxContent => whole,
            };
            size(known.width.unwrap_or(room), known.height.unwrap_or(height))
        });
        (layout, look)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        look: &mut TextStyle,
        window: &mut Window,
        cx: &mut App,
    ) -> ShapedLine {
        self.shown_in(bounds.size.width, look, window, cx)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        look: &mut TextStyle,
        line: &mut ShapedLine,
        window: &mut Window,
        cx: &mut App,
    ) {
        let height = line_height(look, window);
        let shift = shift_to_its_baseline(line, height, bounds.top(), window);
        let origin = bounds.origin + point(px(0.0), shift);
        if let Err(error) = line.paint(origin, height, window, cx) {
            log::warn!("a line of text could not be drawn: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, TestAppContext, VisualTestContext};

    use super::*;

    const NAME: &str = "A long name of an arrow";

    fn shown(
        width: f32,
        cx: &mut VisualTestContext,
    ) -> ShapedLine {
        let space = size(px(width), px(100.0));
        let space = space.map(AvailableSpace::Definite);
        let (_, line) = cx.draw(point(px(0.0), px(0.0)), space, |_, _| CutText::new(NAME));
        line
    }

    #[gpui::test]
    fn a_name_without_room_ends_in_an_ellipsis_and_fits(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        assert_eq!(shown(1000.0, cx).text, NAME);
        let line = shown(100.0, cx);
        let begun = line.text.strip_suffix(ELLIPSIS).unwrap();
        assert!(NAME.starts_with(begun) && !begun.is_empty(), "{begun}");
        assert!(line.width <= px(100.0), "{:?}", line.width);
    }

    #[gpui::test]
    fn the_end_that_is_kept_stays_when_the_words_before_it_are_cut(cx: &mut TestAppContext) {
        const END: &str = " to close";
        let cx = cx.add_empty_window();
        let sentence = format!("Waiting for {NAME}{END}");
        let mut shown = |width: f32| {
            let space = size(px(width), px(100.0));
            let space = space.map(AvailableSpace::Definite);
            let draw = |_: &mut Window, _: &mut App| {
                CutText::new(sentence.clone()).keeping_end(Some(END.into()))
            };
            cx.draw(point(px(0.0), px(0.0)), space, draw).1
        };
        assert_eq!(shown(1000.0).text, sentence);
        let line = shown(250.0);
        let begun = line.text.strip_suffix(&format!("{ELLIPSIS}{END}")).unwrap();
        assert!(sentence.starts_with(begun) && begun.len() > "Waiting for ".len());
        assert!(line.width <= px(250.0), "{:?}", line.width);
        let tiny = shown(40.0);
        assert!(tiny.width <= px(40.0), "{:?}", tiny.width);
    }

    #[gpui::test]
    fn the_whole_line_has_the_font_of_its_style(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        for width in [1000.0, 100.0] {
            let line = shown(width, cx);
            let fonts = line.runs.iter().map(|run| run.font_id).collect::<Vec<_>>();
            assert_eq!(fonts.len(), 1, "{width}");
        }
    }
}
