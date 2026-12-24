use quiver_state::arrow_details::tries::TryFailure;

#[derive(Debug, PartialEq)]
pub(super) enum RemovalEnd {
    Accepted,
    Dropped,
    Failed(TryFailure),
}

impl RemovalEnd {
    pub fn of<T>(
        answer: &quiver_state::Result<T>,
        failure: Option<TryFailure>,
    ) -> Self {
        match failure {
            Some(failure) => Self::Failed(failure),
            None if answer.is_ok() => Self::Accepted,
            None => Self::Dropped,
        }
    }
}

#[cfg(test)]
mod tests {
    use quiver_state::Error;

    use super::*;

    #[test]
    fn a_removal_is_accepted_dropped_with_its_host_or_failed() {
        let refused = || TryFailure::Refused("no".into());
        for (answer, failure, expected) in [
            (Ok(()), None, RemovalEnd::Accepted),
            (Ok(()), Some(refused()), RemovalEnd::Failed(refused())),
            (Err(Error::HostChanged), None, RemovalEnd::Dropped),
            (
                Err(Error::StillInstalled),
                Some(refused()),
                RemovalEnd::Failed(refused()),
            ),
        ] {
            assert_eq!(RemovalEnd::of(&answer, failure), expected, "{answer:?}");
        }
    }
}
