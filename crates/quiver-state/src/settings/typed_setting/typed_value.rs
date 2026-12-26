use super::TypedSetting;

#[derive(Clone, Debug)]
pub struct TypedValue {
    pub setting: TypedSetting,
    pub text: String,
    pub is_refused: bool,
}
