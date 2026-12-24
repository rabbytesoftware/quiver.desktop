use std::sync::Arc;

use gpui::prelude::FluentBuilder;
use gpui::{
    canvas, div, point, px, white, App, Bounds, BoxShadow, Context, Div, InteractiveElement,
    IntoElement, MouseButton, MouseUpEvent, ParentElement, Pixels, RenderImage, Styled, Window,
};
use quiver_theme::gradient::{Harmony, Rgb};
use quiver_theme::{Mode, Radius};

use crate::motion::moment::Moment;
use crate::theme_picker::controls::drag_probe::drag_probe;
use crate::theme_picker::look::{color_of, Look, DOT_RING, FIELD_FILL, FIELD_SIDE};
use crate::theme_picker::picker::ThemePicker;
use crate::theme_picker::raster::blit;
use crate::theme_picker::theme_field::action_bar::action_bar;
use crate::theme_picker::theme_field::field_ground::FieldGround;
use crate::theme_picker::theme_field::scheme_bar::scheme_bar;

const PRIMARY: DotSize = [38.0, 6.0];
const OTHER: DotSize = [20.0, 3.0];
const RING: f32 = 2.0;

type DotSize = [f32; 2];

impl ThemePicker {
    pub(crate) fn field_view(
        &mut self,
        look: &Look,
        (window, cx): (&mut Window, &mut Context<Self>),
    ) -> Div {
        let ground = FieldGround::image(look, (window, cx));
        let probe = drag_probe(
            cx.entity().downgrade(),
            |picker: &mut Self, bounds| picker.field.origin = bounds.origin,
            Self::drag_dot,
        );
        let colors = self.theme.color_count();
        surface(look, cx)
            .child(sheet(ground))
            .child(probe)
            .child(scheme_bar(&self.words, cx))
            .child(action_bar(colors, &self.words, cx))
            .children(dots(self, look, cx))
    }
}

fn surface(
    look: &Look,
    cx: &mut Context<ThemePicker>,
) -> Div {
    let press = cx.listener(|picker: &mut ThemePicker, _, _, _| picker.press_field());
    let release = cx.listener(|picker: &mut ThemePicker, event: &MouseUpEvent, _, cx| {
        picker.release_field(event.position, cx);
    });
    let leave = cx.listener(|picker: &mut ThemePicker, _, _, cx| picker.let_go(cx));
    div()
        .relative()
        .flex_none()
        .size(px(FIELD_SIDE))
        .rounded(px(Radius::CONTROL))
        .overflow_hidden()
        .bg(look.tone(FIELD_FILL))
        .debug_selector(|| "theme-field".into())
        .on_mouse_down(MouseButton::Left, press)
        .on_mouse_up(MouseButton::Left, release)
        .on_mouse_up_out(MouseButton::Left, leave)
}

fn sheet(image: Option<Arc<RenderImage>>) -> impl IntoElement {
    let paint = move |bounds, (), window: &mut Window, _: &mut App| {
        paint_ground(window, bounds, image);
    };
    canvas(|_, _, _| (), paint)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

fn paint_ground(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    image: Option<Arc<RenderImage>>,
) {
    if let Some(image) = image {
        blit(window, bounds, px(Radius::CONTROL), image);
    }
}

fn dots(
    picker: &ThemePicker,
    look: &Look,
    cx: &mut Context<ThemePicker>,
) -> Vec<Div> {
    let now = Moment::of(cx);
    let colors = picker.theme.field().dots().iter().map(|dot| dot.color());
    let mut placed = colors.zip(picker.field.travel.shown(now));
    let first = placed.next();
    let primary = first.map(|shown| primary_grip(dot(look, shown, PRIMARY), cx));
    let free = picker.theme.field().harmony() == Harmony::Free;
    let others = (1..).zip(placed).map(|(index, shown)| {
        let other = dot(look, shown, OTHER).debug_selector(move || format!("theme-dot-{index}"));
        other.when(free, |other| grip(other, index, cx))
    });
    others.chain(primary).collect()
}

fn dot(
    look: &Look,
    shown: (Rgb, [f32; 2]),
    size: DotSize,
) -> Div {
    let ((color, [x, y]), [side, border]) = (shown, size);
    let ring = BoxShadow {
        color: look.tone(DOT_RING).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(RING),
    };
    div()
        .absolute()
        .left(px(x - side / 2.0))
        .top(px(y - side / 2.0))
        .size(px(side))
        .rounded_full()
        .border(px(border))
        .border_color(white())
        .bg(color_of(color))
        .when(look.mode() == Mode::Dark, |dot| dot.shadow(vec![ring]))
}

fn grip(
    dot: Div,
    index: usize,
    cx: &mut Context<ThemePicker>,
) -> Div {
    let grab = cx.listener(move |picker: &mut ThemePicker, _, _, _| picker.grab(index));
    dot.occlude()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, grab)
}

fn primary_grip(
    primary: Div,
    cx: &mut Context<ThemePicker>,
) -> Div {
    let remove = cx.listener(|picker: &mut ThemePicker, _, _, cx| picker.remove_primary(cx));
    grip(primary, 0, cx)
        .debug_selector(|| "theme-primary".into())
        .on_mouse_up(MouseButton::Right, remove)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use crate::theme_picker::test_support::{dots, open};

    #[gpui::test]
    fn the_field_and_its_dots_have_zens_sizes(cx: &mut TestAppContext) {
        const CASES: &[(&str, f32)] = &[
            ("theme-field", 342.0),
            ("theme-primary", 38.0),
            ("theme-dot-1", 20.0),
            ("theme-dot-2", 20.0),
        ];
        let editor = open(cx, dots(3));
        for &(selector, side) in CASES {
            let bounds = editor.window.debug_bounds(selector).expect(selector);
            let width = f32::from(bounds.size.width);
            assert!((width - side).abs() < 0.5, "{selector}: {width}");
        }
    }
}
