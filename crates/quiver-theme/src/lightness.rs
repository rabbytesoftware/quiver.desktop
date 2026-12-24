use crate::tokens::Mode;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Lightness {
    pub accent: f32,
    pub block: f32,
}

impl Lightness {
    pub(crate) fn tinted(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self {
                accent: 0.5,
                block: 0.5,
            },
            Mode::Dark => Self {
                accent: 0.78,
                block: 0.4,
            },
        }
    }

    pub(crate) fn neutral(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self {
                accent: 0.22,
                block: 0.22,
            },
            Mode::Dark => Self {
                accent: 0.93,
                block: 0.3,
            },
        }
    }
}
