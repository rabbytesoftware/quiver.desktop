use crate::domain::LastReturn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedRun {
    run: Option<String>,
    method: String,
}

impl ClosedRun {
    pub fn of(last: &LastReturn) -> Self {
        Self {
            run: last.execution_id.clone(),
            method: last.method.clone(),
        }
    }

    pub fn is(
        &self,
        last: &LastReturn,
    ) -> bool {
        *self == Self::of(last)
    }
}
