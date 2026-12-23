use serde::Deserialize;

use super::consent::ConsentDto;
use crate::domain::ArrowState;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MethodDto {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub available_in: Option<Vec<ArrowState>>,
    pub consent: ConsentDto,
}
