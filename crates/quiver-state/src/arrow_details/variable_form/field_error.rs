#[derive(Clone, PartialEq, Debug)]
pub enum FieldError {
    NotANumber,
    BelowMin(f64),
    AboveMax(f64),
    NotAnOption,
}

impl FieldError {
    pub fn message(&self) -> String {
        match self {
            Self::NotANumber => "Enter a number".into(),
            Self::BelowMin(min) => format!("At least {min}"),
            Self::AboveMax(max) => format!("At most {max}"),
            Self::NotAnOption => "Pick one of the listed values".into(),
        }
    }
}
