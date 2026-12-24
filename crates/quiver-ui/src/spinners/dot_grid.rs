use gpui::prelude::*;
use gpui::{canvas, px, App, Bounds, Hsla, IntoElement, Pixels, TransformationMatrix, Window};

use crate::pictures::icon::paint_mask;
use crate::spinners::dot_mask::{DotMask, SIDE};

pub(crate) const DIM: f32 = 0.15;
const ROW_BITS: usize = SIDE - 1;

pub(crate) type Dots = [[f32; SIDE]; SIDE];
type Layer = (f32, DotMask);

pub(crate) fn dots_from_bits(rows: &[u8; SIDE]) -> Dots {
    rows.map(|bits| {
        std::array::from_fn(|column| {
            if bits >> (ROW_BITS - column) & 1 == 1 {
                return 1.0;
            }
            DIM
        })
    })
}

pub(crate) fn dot_grid(
    dots: Dots,
    side: f32,
    color: Option<Hsla>,
) -> impl IntoElement {
    let layers = layers(&dots);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let color = color.unwrap_or_else(|| window.text_style().color);
            paint(&layers, bounds, color, window, cx);
        },
    )
    .size(px(side))
    .flex_none()
}

fn paint(
    layers: &[Layer],
    bounds: Bounds<Pixels>,
    color: Hsla,
    window: &mut Window,
    cx: &App,
) {
    let upright = TransformationMatrix::unit();
    for (opacity, mask) in layers {
        let ink = color.opacity(*opacity);
        paint_mask(mask.path(), bounds, upright, ink, window, cx);
    }
}

fn layers(dots: &Dots) -> Vec<Layer> {
    let mut layers: Vec<Layer> = Vec::new();
    for (row, columns) in dots.iter().enumerate() {
        for (column, opacity) in columns.iter().enumerate() {
            layer_of(&mut layers, *opacity).add(row, column);
        }
    }
    layers
}

fn layer_of(
    layers: &mut Vec<Layer>,
    opacity: f32,
) -> &mut DotMask {
    let held = layers.iter().position(|(level, _)| *level == opacity);
    let index = held.unwrap_or_else(|| {
        layers.push((opacity, DotMask::default()));
        layers.len() - 1
    });
    &mut layers[index].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_map_left_to_right() {
        let dots = dots_from_bits(&[0b10000, 0, 0, 0, 0b00001]);
        assert_eq!((dots[0][0], dots[0][4], dots[4][4]), (1.0, DIM, 1.0));
    }

    #[test]
    fn dots_of_one_opacity_are_painted_together() {
        let layers = layers(&dots_from_bits(&[0b11111, 0, 0, 0, 0]));
        let levels: Vec<f32> = layers.iter().map(|(level, _)| *level).collect();
        assert_eq!(levels, [1.0, DIM]);
    }
}
