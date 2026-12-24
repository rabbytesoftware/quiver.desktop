use quiver_state::arrow_details::tries::TryFailure;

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
