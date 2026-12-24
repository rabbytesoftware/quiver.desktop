use gpui::{black, point, px, BoxShadow, Hsla};

fn shadow(
    color: Hsla,
    y: f32,
    blur: f32,
    spread: f32,
) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
    }
}

fn outline(
    line: Hsla,
    width: f32,
) -> BoxShadow {
    shadow(line, 0.0, 0.0, width)
}

pub fn card_edge(line: Hsla) -> Vec<BoxShadow> {
    vec![outline(line, 1.0)]
}

pub fn raised(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(black().opacity(0.1), 1.0, 2.0, 0.0),
        outline(line, 0.5),
    ]
}

pub fn console() -> Vec<BoxShadow> {
    vec![shadow(black().opacity(0.467), -18.0, 40.0, -22.0)]
}

pub fn pill(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(black().opacity(0.08), 1.0, 2.0, 0.0),
        outline(line, 0.5),
    ]
}

pub fn chip() -> Vec<BoxShadow> {
    vec![shadow(black().opacity(0.2), 1.0, 2.0, 0.0)]
}

pub fn corner_action() -> Vec<BoxShadow> {
    vec![shadow(black().opacity(0.27), 1.0, 3.0, 0.0)]
}

pub fn knob() -> Vec<BoxShadow> {
    vec![shadow(black().opacity(0.3), 1.0, 3.0, 0.0)]
}

pub fn carried(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(black().opacity(0.4), 10.0, 26.0, -10.0),
        outline(line, 1.0),
    ]
}

pub fn toast(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(black().opacity(1.0 / 3.0), 10.0, 30.0, 0.0),
        outline(line, 1.0),
    ]
}

pub fn popover(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(black().opacity(0.6), 18.0, 50.0, -12.0),
        outline(line, 1.0),
    ]
}

pub fn dialog(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(black().opacity(0.45), 24.0, 70.0, -20.0),
        outline(line, 1.0),
    ]
}

pub fn floating_sidebar(line: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(black().opacity(0.4), 24.0, 50.0, -12.0),
        outline(line, 1.0),
    ]
}
