const FINE: f64 = 16.0;
const COARSE: f64 = 64.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyStep {
    Fine,
    Coarse,
}

impl KeyStep {
    pub(super) fn pixels(self) -> f64 {
        match self {
            Self::Fine => FINE,
            Self::Coarse => COARSE,
        }
    }
}
