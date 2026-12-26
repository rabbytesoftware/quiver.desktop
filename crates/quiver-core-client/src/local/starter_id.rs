use std::fmt;

use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StarterId(String);

impl StarterId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    pub fn is(
        &self,
        id: &str,
    ) -> bool {
        self.0 == id
    }
}

impl fmt::Display for StarterId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(&self.0)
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
}
