use crate::motion::cubic_bezier::CubicBezier;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Easing {
    Linear,
    Bezier(CubicBezier),
    Stops(&'static [(f32, f32)]),
}

pub(crate) const SPRING: Easing = Easing::Stops(&[
    (0.0, 0.0),
    (0.1, 0.189),
    (0.2, 0.497),
    (0.3, 0.743),
    (0.4, 0.895),
    (0.5, 0.971),
    (0.6, 1.002),
    (0.73, 1.011),
    (1.0, 1.0),
]);

impl Easing {
    pub(crate) fn ease(
        &self,
        t: f32,
    ) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match *self {
            Self::Linear => t,
            Self::Bezier(curve) => curve.ease(t),
            Self::Stops(stops) => along(stops.iter().copied(), t),
        }
    }
}

impl From<CubicBezier> for Easing {
    fn from(curve: CubicBezier) -> Self {
        Self::Bezier(curve)
    }
}

fn along(
    mut points: impl Iterator<Item = (f32, f32)>,
    t: f32,
) -> f32 {
    let Some(first) = points.next() else {
        return t;
    };
    let reached = points.try_fold(first, |before, after| step(before, after, t));
    match reached {
        Ok((_, held)) => held,
        Err(eased) => eased,
    }
}

fn step(
    before: (f32, f32),
    after: (f32, f32),
    t: f32,
) -> Result<(f32, f32), f32> {
    if after.0 < t {
        return Ok(after);
    }
    Err(between(before, after, t))
}

fn between(
    before: (f32, f32),
    after: (f32, f32),
    t: f32,
) -> f32 {
    let span = after.0 - before.0;
    if span <= 0.0 {
        return after.1;
    }
    before.1 + (after.1 - before.1) * ((t - before.0) / span).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATE: Easing = Easing::Stops(&[(0.5, 0.2), (1.0, 1.0)]);

    #[test]
    fn each_curve_interpolates_its_points() {
        const CASES: &[(Easing, f32, f32)] = &[
            (LATE, 0.25, 0.2),
            (LATE, 0.75, 0.6),
            (LATE, 2.0, 1.0),
            (Easing::Stops(&[]), 0.4, 0.4),
            (Easing::Linear, 0.4, 0.4),
            (Easing::Linear, 2.0, 1.0),
        ];
        for &(curve, t, expected) in CASES {
            let eased = curve.ease(t);
            assert!((eased - expected).abs() < 1e-6, "{curve:?} at {t}: {eased}");
        }
    }

    #[test]
    fn a_bezier_keeps_its_curve() {
        let curve = Easing::from(CubicBezier::new(0.0, 0.0, 1.0, 1.0));
        assert!((curve.ease(0.4) - 0.4).abs() < 1e-5, "{curve:?}");
    }
}
