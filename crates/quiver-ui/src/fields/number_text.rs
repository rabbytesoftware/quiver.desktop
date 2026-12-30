const LARGE_STEP: f64 = 10.0;
const FINE_STEP: f64 = 0.1;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Bounds {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl Bounds {
    pub(crate) fn hold(
        self,
        value: f64,
    ) -> f64 {
        let value = self.min.map_or(value, |min| value.max(min));
        self.max.map_or(value, |max| value.min(max))
    }
}

pub(crate) fn written(value: f64) -> String {
    if value.fract() == 0.0 {
        return format!("{value:.0}");
    }
    value.to_string()
}

pub(crate) fn read(text: &str) -> Option<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

pub(crate) fn step_of(
    key: &str,
    modifiers: gpui::Modifiers,
    step: f64,
) -> Option<f64> {
    let scale = match modifiers {
        gpui::Modifiers { shift: true, .. } => LARGE_STEP,
        gpui::Modifiers { alt: true, .. } => FINE_STEP,
        _ => 1.0,
    };
    match key {
        "up" => Some(step * scale),
        "down" => Some(-step * scale),
        "pageup" => Some(step * LARGE_STEP),
        "pagedown" => Some(-step * LARGE_STEP),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use gpui::Modifiers;

    use super::*;

    #[test]
    fn a_value_is_held_inside_the_bounds_it_has() {
        let bounds = Bounds {
            min: Some(0.0),
            max: Some(100.0),
        };
        assert_eq!(
            [-5.0, 50.0, 500.0].map(|v| bounds.hold(v)),
            [0.0, 50.0, 100.0]
        );
        assert_eq!(Bounds::default().hold(500.0), 500.0);
    }

    #[test]
    fn a_whole_number_is_written_without_a_fraction() {
        assert_eq!([50.0, 0.5].map(written), ["50", "0.5"]);
    }

    #[test]
    fn text_that_is_no_number_reads_as_none() {
        assert_eq!(["", "abc", " 12 "].map(read), [None, None, Some(12.0)]);
    }

    #[test]
    fn a_modifier_scales_the_step() {
        let (none, shift, alt) = (Modifiers::none(), Modifiers::shift(), Modifiers::alt());
        assert_eq!(step_of("up", none, 5.0), Some(5.0));
        assert_eq!(step_of("up", shift, 5.0), Some(50.0));
        assert_eq!(step_of("down", alt, 5.0), Some(-0.5));
        assert_eq!(step_of("pageup", none, 5.0), Some(50.0));
        assert_eq!(step_of("a", none, 5.0), None);
    }
}
