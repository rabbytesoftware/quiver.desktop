use std::rc::Rc;
use std::sync::Arc;

use crate::motion::moment::Moment;
use crate::pictures::icon_name::IconName;
use gpui::{
    canvas, div, point, px, BoxShadow, Context, Div, IntoElement, ParentElement, RenderImage,
    SharedString, Stateful, Styled, Window,
};
use quiver_theme::gradient::{pages, Preset};

use crate::style::focus_ring::FocusRing;
use crate::style::pressable::Pressable;
use crate::theme_picker::controls::picker_button::PickerButton;
use crate::theme_picker::look::{color_of, Look, CARET_SIDE, FIELD_SIDE, SWATCH_SHADOW};
use crate::theme_picker::picker::ThemePicker;
use crate::theme_picker::raster::blit;
use crate::theme_picker::swatch_page::page_turn::PageTurn;

const SWATCH: f32 = 26.0;
const PAGE_MARGIN: f32 = 10.0;
const RING_INSIDE: f32 = -1.0;
const HAIRLINE: f32 = 0.5;
const SHADOW_ROOM: f32 = 2.0;
const PAGE_WIDTH: f32 = FIELD_SIDE - 2.0 * (CARET_SIDE + PAGE_MARGIN);

impl ThemePicker {
    pub(crate) fn swatch_row(
        &mut self,
        look: &Look,
        (window, cx): (&mut Window, &mut Context<Self>),
    ) -> Div {
        let shown = (SWATCH, self.swatches.page);
        self.swatches.art.refresh(shown, (window, cx));
        let viewport = div()
            .flex_none()
            .w(px(PAGE_WIDTH))
            .mx(px(PAGE_MARGIN))
            .py(px(SHADOW_ROOM))
            .overflow_hidden()
            .child(strip(self, look, (window, cx)));
        div()
            .flex()
            .items_center()
            .child(caret(self, PageTurn::Back, cx))
            .child(viewport)
            .child(caret(self, PageTurn::Forward, cx))
    }
}

fn caret(
    picker: &ThemePicker,
    turn: PageTurn,
    cx: &mut Context<ThemePicker>,
) -> PickerButton {
    let words = &picker.words;
    let (selector, label, icon) = match turn {
        PageTurn::Back => (
            "theme-page-left",
            &words.previous_presets,
            IconName::CaretLeft,
        ),
        PageTurn::Forward => (
            "theme-page-right",
            &words.more_presets,
            IconName::CaretRight,
        ),
    };
    let state = picker.swatches.caret_state(turn);
    PickerButton::new(selector, label.clone(), icon, state)
        .side(CARET_SIDE)
        .on_press(cx.listener(move |picker, _, _, cx| {
            let now = Moment::of(cx);
            picker.swatches.turn(turn, now);
            cx.notify();
        }))
}

fn strip(
    picker: &ThemePicker,
    look: &Look,
    (window, cx): (&mut Window, &mut Context<ThemePicker>),
) -> Div {
    let now = Moment::of(cx);
    let offset = picker.swatches.slide.value(now);
    let sheets = pages().iter().enumerate().map(|(number, presets)| {
        let swatches = presets
            .iter()
            .enumerate()
            .map(|(index, preset)| swatch(picker, (number, index), (preset, look), (window, cx)));
        div()
            .flex()
            .flex_none()
            .justify_between()
            .w(px(PAGE_WIDTH))
            .px(px(1.0))
            .children(swatches)
    });
    div().flex().ml(px(-offset * PAGE_WIDTH)).children(sheets)
}

fn swatch(
    picker: &ThemePicker,
    place: (usize, usize),
    drawn: (&'static Preset, &Look),
    (window, cx): (&mut Window, &mut Context<ThemePicker>),
) -> Stateful<Div> {
    let ((page, index), (preset, look)) = (place, drawn);
    let number = page * pages()[0].len() + index;
    let art = picker.swatches.art.image(number);
    let flat = preset.swatch().first().filter(|_| art.is_none());
    let press = cx.listener(move |picker: &mut ThemePicker, _, _, cx| {
        picker.edit(|theme| theme.field_mut().apply(preset), cx);
    });
    let pressable = Pressable {
        id: SharedString::from(format!("theme-swatch-{page}-{index}")).into(),
        enabled: page == picker.swatches.page,
        ring: FocusRing::around(look.palette().tint, SWATCH / 2.0, RING_INSIDE),
        on_click: Some(Rc::new(press)),
    };
    let face = pressable
        .element(window, cx)
        .size(px(SWATCH))
        .rounded_full()
        .shadow(vec![hairline(look)]);
    let face = flat
        .into_iter()
        .fold(face, |face, &color| face.bg(color_of(color)));
    face.children(art.map(glows))
}

fn hairline(look: &Look) -> BoxShadow {
    BoxShadow {
        color: look.tone(SWATCH_SHADOW).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(1.0),
        spread_radius: px(HAIRLINE),
    }
}

fn glows(image: Arc<RenderImage>) -> impl IntoElement {
    let paint = move |bounds, (), window: &mut Window, _: &mut gpui::App| {
        blit(window, bounds, px(SWATCH / 2.0), image);
    };
    canvas(|_, _, _| (), paint)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_theme::gradient::{pages, SpaceTheme};

    use crate::theme_picker::test_support::open;

    #[gpui::test]
    fn nine_swatches_fit_between_the_carets(cx: &mut TestAppContext) {
        let mut editor = open(cx, SpaceTheme::default());
        let find = |editor: &mut crate::theme_picker::test_support::Opened<'_>, selector| {
            editor.window.debug_bounds(selector).expect(selector)
        };
        let left = find(&mut editor, "theme-page-left");
        let right = find(&mut editor, "theme-page-right");
        let first = find(&mut editor, "theme-swatch-0-0");
        let last = find(&mut editor, "theme-swatch-0-8");
        assert!(first.left() > left.right(), "{first:?} {left:?}");
        assert!(last.right() < right.left(), "{last:?} {right:?}");
        assert!(
            (f32::from(first.size.width) - 26.0).abs() < 0.5,
            "{first:?}"
        );
    }

    #[gpui::test]
    fn a_swatch_is_taken_with_enter_and_with_space(cx: &mut TestAppContext) {
        const AFTER_THE_SCHEMES: usize = 4;
        for (key, index) in [("enter", 1), ("space", 2)] {
            let mut editor = open(cx, SpaceTheme::default());
            editor.walk_to(AFTER_THE_SCHEMES + index);
            editor.tap(key);
            let mut wanted = SpaceTheme::default();
            wanted.field_mut().apply(&pages()[0][index]);
            assert_eq!(editor.theme(), wanted, "{key}");
        }
    }
    #[gpui::test]
    fn the_keyboard_stays_at_a_caret_that_is_pressed_to_its_last_page(cx: &mut TestAppContext) {
        const CARET: usize = 13;
        let mut editor = open(cx, SpaceTheme::default());
        let turns = pages().len() - 1;
        editor.walk_to(CARET);
        let forward = editor.focused();
        assert!(editor.has_reached("theme-page-right-focused"));
        for _ in 0..turns {
            editor.tap("enter");
            editor.settle();
        }
        assert_eq!(editor.focused(), forward);
        editor.walk_to(1);
        assert!(editor.has_reached("theme-knob-focused"));
    }
}
