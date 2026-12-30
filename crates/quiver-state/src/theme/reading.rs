use super::ArtColors;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Reading {
    Asked,
    Failed,
    Measured(ArtColors),
}
