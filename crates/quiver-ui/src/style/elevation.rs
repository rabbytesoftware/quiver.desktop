use gpui::{black, point, px, BoxShadow};

const SIGMA_OF_A_BLUR: f32 = 0.5;

fn shadow(
    opacity: f32,
    y: f32,
    blur: f32,
    spread: f32,
) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: black().opacity(opacity),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur * SIGMA_OF_A_BLUR),
        spread_radius: px(spread),
    }]
}

pub fn raised() -> Vec<BoxShadow> {
    shadow(0.1, 1.0, 2.0, 0.0)
}

pub fn console() -> Vec<BoxShadow> {
    shadow(0.467, -18.0, 40.0, -22.0)
}

pub fn pill() -> Vec<BoxShadow> {
    shadow(0.08, 1.0, 2.0, 0.0)
}

pub fn chip() -> Vec<BoxShadow> {
    shadow(0.2, 1.0, 2.0, 0.0)
}

pub fn corner_action() -> Vec<BoxShadow> {
    shadow(0.27, 1.0, 3.0, 0.0)
}

pub fn knob() -> Vec<BoxShadow> {
    shadow(0.3, 1.0, 3.0, 0.0)
}

pub fn swatch() -> Vec<BoxShadow> {
    shadow(26.0 / 255.0, 0.0, 1.0, 0.5)
}

pub fn carried() -> Vec<BoxShadow> {
    shadow(0.4, 10.0, 26.0, -10.0)
}

pub fn toast() -> Vec<BoxShadow> {
    shadow(1.0 / 3.0, 10.0, 30.0, 0.0)
}

pub fn popover() -> Vec<BoxShadow> {
    shadow(0.6, 18.0, 50.0, -12.0)
}

pub fn dialog() -> Vec<BoxShadow> {
    shadow(0.45, 24.0, 70.0, -20.0)
}

pub fn floating_sidebar() -> Vec<BoxShadow> {
    shadow(0.4, 24.0, 50.0, -12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shadow_is_as_soft_as_its_blur_makes_it_in_the_design() {
        let wanted = |opacity, y, sigma, spread| {
            vec![BoxShadow {
                color: black().opacity(opacity),
                offset: point(px(0.0), px(y)),
                blur_radius: px(sigma),
                spread_radius: px(spread),
            }]
        };
        for (found, wanted) in [
            (dialog(), wanted(0.45, 24.0, 35.0, -20.0)),
            (popover(), wanted(0.6, 18.0, 25.0, -12.0)),
            (toast(), wanted(1.0 / 3.0, 10.0, 15.0, 0.0)),
            (console(), wanted(0.467, -18.0, 20.0, -22.0)),
            (knob(), wanted(0.3, 1.0, 1.5, 0.0)),
            (swatch(), wanted(26.0 / 255.0, 0.0, 0.5, 0.5)),
        ] {
            assert_eq!(found, wanted);
        }
    }
}
