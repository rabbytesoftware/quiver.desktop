use std::fmt;

use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StarterId {
    id: String,
    is_taken_over: bool,
}

impl StarterId {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            is_taken_over: false,
        }
    }

    pub fn taken_over(kept: &str) -> Option<Self> {
        let id = Uuid::parse_str(kept).ok()?.to_string();
        Some(Self {
            id,
            is_taken_over: true,
        })
    }

    pub fn is_taken_over(&self) -> bool {
        self.is_taken_over
    }

    pub fn is(
        &self,
        id: &str,
    ) -> bool {
        self.id == id
    }
}

impl fmt::Display for StarterId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(&self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONGEST_CORE_TAKES: usize = 64;

    #[test]
    fn each_run_has_an_id_of_its_own_that_core_takes() {
        let (one, other) = (StarterId::new(), StarterId::new());
        assert!(one.is(&one.to_string()) && !one.is(&other.to_string()));
        let text = one.to_string();
        let is_taken = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
        assert!(text.len() <= LONGEST_CORE_TAKES && text.chars().all(is_taken));
    }

    #[test]
    fn only_an_id_that_a_run_could_have_had_is_taken_over() {
        let before = StarterId::new();
        let taken = StarterId::taken_over(&before.to_string()).unwrap();
        assert_eq!(taken.to_string(), before.to_string());
        assert_eq!(
            [before.is_taken_over(), taken.is_taken_over()],
            [false, true]
        );
        for damaged in ["", "nope", "{}"] {
            assert_eq!(StarterId::taken_over(damaged), None, "{damaged}");
        }
    }
}
