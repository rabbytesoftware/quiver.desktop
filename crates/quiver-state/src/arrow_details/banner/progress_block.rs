use crate::downloads::JobButton;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgressBlock {
    pub verb: String,
    pub kept_end: Option<String>,
    pub line: String,
    pub details: String,
    pub share: Option<f32>,
    pub job_id: Option<String>,
    pub buttons: Vec<JobButton>,
}

impl ProgressBlock {
    pub fn lines(&self) -> usize {
        [&self.verb, &self.line]
            .into_iter()
            .filter(|line| !line.is_empty())
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_has_a_second_line_only_when_there_is_something_to_say() {
        let with = |line: &str| ProgressBlock {
            verb: "Installing".into(),
            line: line.into(),
            ..ProgressBlock::default()
        };
        assert_eq!(
            [with(""), with("Unpacking")].map(|block| block.lines()),
            [1, 2]
        );
    }
}
