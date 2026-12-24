use super::{AboutLine, AvailableVersion, UpdateStep};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UpdateRows {
    pub installed: Option<String>,
    pub available: AvailableVersion,
    pub problem: Option<String>,
    pub retry: Option<UpdateStep>,
    pub can_check: bool,
    pub can_update: bool,
}

impl UpdateRows {
    pub fn version_ahead(&self) -> Option<&str> {
        match &self.available {
            AvailableVersion::Ahead(version) => Some(version),
            AvailableVersion::Unknown | AvailableVersion::UpToDate => None,
        }
    }

    pub fn about_line(&self) -> Option<AboutLine<'_>> {
        let problem = self.problem.as_deref().map(AboutLine::Problem);
        problem.or_else(|| self.version_ahead().map(AboutLine::Ahead))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_stands_only_for_a_problem_or_a_version_that_is_ahead() {
        let ahead = || AvailableVersion::Ahead("v2".into());
        for (available, problem, line) in [
            (AvailableVersion::Unknown, None, None),
            (AvailableVersion::UpToDate, None, None),
            (ahead(), None, Some(AboutLine::Ahead("v2"))),
            (ahead(), Some("nope"), Some(AboutLine::Problem("nope"))),
            (
                AvailableVersion::UpToDate,
                Some("nope"),
                Some(AboutLine::Problem("nope")),
            ),
        ] {
            let rows = UpdateRows {
                installed: Some("v1".into()),
                available,
                problem: problem.map(Into::into),
                retry: None,
                can_check: true,
                can_update: true,
            };
            assert_eq!(rows.about_line(), line, "{rows:?}");
        }
    }
}
