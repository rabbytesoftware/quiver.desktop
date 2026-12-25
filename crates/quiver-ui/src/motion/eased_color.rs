use gpui::{Hsla, Rgba};

pub(crate) fn between(
    from: Hsla,
    to: Hsla,
    share: f32,
) -> Hsla {
    if share <= 0.0 {
        return from;
    }
    if share >= 1.0 {
        return to;
    }
    let (from, to) = (Rgba::from(from), Rgba::from(to));
    let alpha = mixed(from.a, to.a, share);
    if alpha <= 0.0 {
        return to_clear(to);
    }
    let channel = |from_it: f32, to_it: f32| mixed(from_it * from.a, to_it * to.a, share) / alpha;
    Hsla::from(Rgba {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a: alpha,
    })
}

fn to_clear(color: Rgba) -> Hsla {
    Hsla::from(Rgba { a: 0.0, ..color })
}

fn mixed(
    from: f32,
    to: f32,
    share: f32,
) -> f32 {
    from + (to - from) * share
}

#[cfg(test)]
mod tests {
    use gpui::{black, rgb, transparent_black, white};

    use super::*;

    fn is_near(
        found: Hsla,
        wanted: Rgba,
    ) -> bool {
        let found = Rgba::from(found);
        let apart = [
            found.r - wanted.r,
            found.g - wanted.g,
            found.b - wanted.b,
            found.a - wanted.a,
        ];
        apart.iter().all(|apart| apart.abs() < 1e-3)
    }

    #[test]
    fn a_colour_goes_straight_to_the_other_one() {
        let grey = between(black(), white(), 0.5);
        let wanted = Rgba {
            r: 0.5,
            g: 0.5,
            b: 0.5,
            a: 1.0,
        };
        assert!(is_near(grey, wanted), "{grey:?}");
        assert_eq!(between(black(), white(), 0.0), black());
        assert_eq!(between(black(), white(), 1.0), white());
    }

    #[test]
    fn a_wash_comes_out_of_nothing_in_its_own_colour() {
        let half = between(transparent_black(), white().opacity(0.4), 0.5);
        let wanted = Rgba {
            a: 0.2,
            ..rgb(0x00ff_ffff)
        };
        assert!(is_near(half, wanted), "{half:?}");
    }
}
