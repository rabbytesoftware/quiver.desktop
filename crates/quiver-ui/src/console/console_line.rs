use std::ops::Range;

use gpui::prelude::*;
use gpui::{
    canvas, div, px, App, ClickEvent, Div, ElementId, HitboxBehavior, Hsla, SharedString,
    StyledText, Window,
};
use gpui_component::ActiveTheme;
use quiver_theme::FontFamily;

use crate::console::drawn_line::DrawnLine;
use crate::console::drawn_lines::DrawnLines;
use crate::console::level_chip::LevelChip;
use crate::console::line_colours::LineColours;
use crate::console::line_look::LineLook;
use crate::console::line_texts::LineTexts;
use crate::console::line_wash::{LineWash, EDGE};
use crate::console::panel::console_card::ConsoleCard;
use crate::console::text_part::{plain, selection, styled, TextPart};
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::Palette;

const TIME_WIDTH: f32 = 78.0;
const LEVEL_WIDTH: f32 = 46.0;
const SOURCE_WIDTH: f32 = 74.0;
pub(super) const GAP: f32 = 10.0;
const PADDING_X: f32 = 16.0;
const PADDING_Y: f32 = 2.0;
const TEXT: f32 = 12.0;
const LINE: f32 = 18.0;
const TIME_STRENGTH: f32 = 0.75;

type Press = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ConsoleLine {
    id: ElementId,
    look: LineLook,
    time: SharedString,
    level: SharedString,
    source: SharedString,
    text: Vec<TextPart>,
    details: Vec<Vec<TextPart>>,
    selected: Vec<Range<usize>>,
    drawn: Option<(u64, DrawnLines)>,
    card: Option<ConsoleCard>,
    press: Option<Press>,
}

impl ConsoleLine {
    pub fn new(
        id: impl Into<ElementId>,
        look: LineLook,
        text: Vec<TextPart>,
    ) -> Self {
        Self {
            id: id.into(),
            look,
            time: SharedString::default(),
            level: SharedString::default(),
            source: SharedString::default(),
            text,
            details: Vec::new(),
            selected: Vec::new(),
            drawn: None,
            card: None,
            press: None,
        }
    }

    pub fn time(
        mut self,
        time: impl Into<SharedString>,
    ) -> Self {
        self.time = time.into();
        self
    }

    pub fn level(
        mut self,
        level: impl Into<SharedString>,
    ) -> Self {
        self.level = level.into();
        self
    }

    pub fn source(
        mut self,
        source: impl Into<SharedString>,
    ) -> Self {
        self.source = source.into();
        self
    }

    pub fn details(
        mut self,
        details: Vec<Vec<TextPart>>,
    ) -> Self {
        self.details = details;
        self
    }

    pub fn selected(
        mut self,
        pieces: Vec<Range<usize>>,
    ) -> Self {
        self.selected = pieces;
        self
    }

    pub fn drawn_as(
        mut self,
        line: u64,
        among: DrawnLines,
    ) -> Self {
        self.drawn = Some((line, among));
        self
    }

    pub fn on_card(
        mut self,
        card: ConsoleCard,
    ) -> Self {
        self.card = Some(card);
        self
    }

    pub fn on_press(
        mut self,
        press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.press = Some(Box::new(press));
        self
    }
}

fn time_ink(palette: &Palette) -> Hsla {
    let ink = palette.muted_foreground.opacity(TIME_STRENGTH);
    palette.solid.blend(ink)
}

fn cell(width: f32) -> Div {
    div().flex_none().w(px(width)).truncate()
}

fn behind(
    wash: LineWash,
    drawn: Option<(u64, DrawnLines)>,
    texts: LineTexts,
) -> impl IntoElement {
    canvas(
        |row, window, _| window.insert_hitbox(row, HitboxBehavior::Normal),
        move |row, pointed_at, window, _| {
            wash.paint(row, &pointed_at, window);
            if let Some((id, lines)) = drawn {
                lines.add(DrawnLine { id, row, texts });
            }
        },
    )
    .absolute()
    .inset_0()
}

impl RenderOnce for ConsoleLine {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let colours = LineColours::of(self.look, cx.quiver().mode, &palette);
        let wash = cx.theme().selection;
        let selection = selection(wash, &palette);
        let mut selected = self.selected.into_iter();
        let mut next = || selected.next().unwrap_or_default();
        let cells = [&self.time, &self.level, &self.source].map(|cell| cell.len());
        let time = plain(self.time, next(), selection);
        let is_level_selected = !next().is_empty();
        let (chip_wash, chip_ink) = match is_level_selected {
            true => (wash, palette.foreground),
            false => (colours.chip, colours.ink),
        };
        let chip = (!self.level.is_empty()).then_some(LevelChip {
            word: self.level,
            wash: chip_wash,
            ink: chip_ink,
        });
        let source = plain(self.source, next(), selection);
        let lines = std::iter::once(&self.text).chain(&self.details);
        let message: Vec<StyledText> = lines
            .map(|line| styled(line, next(), &palette, selection))
            .collect();
        let texts = LineTexts {
            cells,
            time: time.layout().clone(),
            source: source.layout().clone(),
            message: message.iter().map(|line| line.layout().clone()).collect(),
        };
        let card = self.card;
        let behind = behind(LineWash { colours, card }, self.drawn, texts);
        let line = div()
            .id(self.id)
            .w_full()
            .flex()
            .items_start()
            .gap(px(GAP))
            .relative()
            .pl(px(EDGE + PADDING_X))
            .pr(px(PADDING_X))
            .py(px(PADDING_Y))
            .font_family(FontFamily::Mono.family())
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .text_color(palette.foreground)
            .child(behind)
            .child(cell(TIME_WIDTH).text_color(time_ink(&palette)).child(time))
            .child(cell(LEVEL_WIDTH).children(chip))
            .child(
                cell(SOURCE_WIDTH)
                    .text_color(palette.muted_foreground)
                    .child(source),
            )
            .child(div().flex_1().min_w_0().children(message));
        match self.press {
            Some(press) => line.cursor_pointer().on_click(press),
            None => line,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{size, Context, Modifiers, TestAppContext, VisualTestContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::console::text_tone::TextTone;
    use crate::style::install::install;

    const WIDTH: f32 = 700.0;
    const ONE_LINE: f32 = LINE + 2.0 * PADDING_Y;

    struct Host {
        words: usize,
        details: usize,
        presses: Rc<Cell<usize>>,
    }

    fn part(text: String) -> TextPart {
        TextPart {
            text,
            tone: TextTone::Plain,
        }
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let presses = self.presses.clone();
            let text = vec![part("word ".repeat(self.words))];
            let details = (0..self.details).map(|line| vec![part(line.to_string())]);
            let line = ConsoleLine::new("line", LineLook::Warning, text)
                .time("12:04:11")
                .level("WARN")
                .source("a_source_longer_than_its_cell")
                .details(details.collect())
                .on_press(move |_, _, _| presses.set(presses.get() + 1));
            let framed = div().debug_selector(|| "line".into()).child(line);
            div().w(px(WIDTH)).child(framed)
        }
    }

    fn shown(
        cx: &mut TestAppContext,
        words: usize,
        details: usize,
    ) -> (Rc<Cell<usize>>, &mut VisualTestContext) {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        cx.update(|cx| install(cx, Mode::Light, Backing::Opaque, &tokens));
        let presses = Rc::<Cell<usize>>::default();
        let kept = presses.clone();
        let (_, cx) = cx.add_window_view(move |_, _| Host {
            words,
            details,
            presses,
        });
        cx.simulate_resize(size(px(WIDTH), px(600.0)));
        (kept, cx)
    }

    #[test]
    fn the_time_is_never_see_through() {
        for backing in [Backing::Opaque, Backing::Translucent, Backing::Untinted] {
            for mode in [Mode::Light, Mode::Dark] {
                let palette = Palette::of(&Tokens::neutral(mode, backing));
                assert_eq!(time_ink(&palette).a, 1.0, "{mode:?} {backing:?}");
            }
        }
    }

    #[gpui::test]
    fn a_line_is_one_row_high_whatever_its_source(cx: &mut TestAppContext) {
        let (_, cx) = shown(cx, 1, 0);
        let bounds = cx.debug_bounds("line").unwrap();
        assert_eq!(bounds.size, size(px(WIDTH), px(ONE_LINE)));
    }

    #[gpui::test]
    fn a_long_message_wraps_in_its_own_column(cx: &mut TestAppContext) {
        let (_, cx) = shown(cx, 200, 0);
        let height = cx.debug_bounds("line").unwrap().size.height;
        assert!(height > px(5.0 * LINE), "{height}");
    }

    #[gpui::test]
    fn what_a_line_opens_stands_under_its_message_and_a_press_is_told(cx: &mut TestAppContext) {
        let (presses, cx) = shown(cx, 1, 3);
        let bounds = cx.debug_bounds("line").unwrap();
        assert_eq!(bounds.size.height, px(ONE_LINE + 3.0 * LINE));
        cx.simulate_click(bounds.center(), Modifiers::none());
        assert_eq!(presses.get(), 1);
    }
}
