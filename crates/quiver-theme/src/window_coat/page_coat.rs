use crate::gradient::Fill;

#[derive(Debug, Clone, PartialEq)]
pub struct PageCoat {
    pub fill: Fill,
    pub texture_opacity: f64,
}
