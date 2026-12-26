use crate::color::Color;
use crate::mode::Mode;
use crate::oklch::Oklch;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Signals {
    pub destructive: Color,
    pub attention: Color,
    pub warning: Color,
    pub positive: Color,
    pub negative: Color,
    pub dot_ok: Color,
    pub dot_off: Color,
    pub dot_warn: Color,
    pub dot_attention: Color,
    pub notice: Color,
    pub level_low: Color,
    pub level_medium: Color,
    pub level_high: Color,
    pub level_warning: Color,
}

impl Signals {
    pub fn of(mode: Mode) -> Self {
        let [destructive, attention, warning, positive, negative] = match mode {
            Mode::Light => [
                Oklch::new(0.55, 0.2, 25.0),
                Oklch::new(0.5, 0.2, 25.0),
                Oklch::new(0.45, 0.12, 75.0),
                Oklch::new(0.48, 0.13, 150.0),
                Oklch::new(0.52, 0.18, 25.0),
            ],
            Mode::Dark => [
                Oklch::new(0.78, 0.13, 25.0),
                Oklch::new(0.8, 0.13, 25.0),
                Oklch::new(0.85, 0.12, 85.0),
                Oklch::new(0.82, 0.13, 150.0),
                Oklch::new(0.8, 0.13, 25.0),
            ],
        }
        .map(Oklch::to_color);
        Self {
            destructive,
            attention,
            warning,
            positive,
            negative,
            dot_ok: Oklch::new(0.62, 0.17, 150.0).to_color(),
            dot_off: Oklch::new(0.58, 0.2, 25.0).to_color(),
            dot_warn: Oklch::new(0.75, 0.15, 80.0).to_color(),
            notice: match mode {
                Mode::Light => Oklch::new(0.62, 0.16, 75.0),
                Mode::Dark => Oklch::new(0.75, 0.15, 80.0),
            }
            .to_color(),
            dot_attention: Oklch::new(0.58, 0.21, 25.0).to_color(),
            level_low: Oklch::new(0.6, 0.19, 28.0).to_color(),
            level_medium: Oklch::new(0.74, 0.15, 70.0).to_color(),
            level_high: Oklch::new(0.64, 0.15, 150.0).to_color(),
            level_warning: Oklch::new(0.68, 0.17, 60.0).to_color(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;
    use crate::gradient::Backing;
    use crate::tokens::Tokens;

    #[test]
    fn every_signal_written_as_text_reads_on_the_page_and_on_a_card() {
        for mode in [Mode::Light, Mode::Dark] {
            let (signals, tokens) = (Signals::of(mode), Tokens::neutral(mode, Backing::Opaque));
            let written = [
                signals.destructive,
                signals.attention,
                signals.warning,
                signals.positive,
                signals.negative,
            ];
            for ink in written {
                let least = contrast(ink, tokens.pane).min(contrast(ink, tokens.card));
                assert!(least >= 4.5, "{mode:?} {ink:?}: {least}");
            }
        }
    }
}
