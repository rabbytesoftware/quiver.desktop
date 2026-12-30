use super::slow_parts::SlowParts;
use super::wanted::Wanted;
use super::ReadFailure;
use crate::domain::ArrowDetail;
use crate::namespace::bare_namespace;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReadArrow {
    pub host: String,
    pub identity: String,
    pub detail: Option<ArrowDetail>,
    pub failure: Option<ReadFailure>,
}

impl ReadArrow {
    pub(super) fn turn_to(
        &mut self,
        wanted: &Wanted,
    ) {
        let is_same_arrow = self.host == wanted.host
            && bare_namespace(&self.identity) == bare_namespace(&wanted.identity);
        if !is_same_arrow {
            *self = Self::default();
        }
        self.host.clone_from(&wanted.host);
        self.identity.clone_from(&wanted.identity);
        if let Some(detail) = &mut self.detail {
            detail.namespace.clone_from(&wanted.identity);
        }
    }

    pub(super) fn show(
        &mut self,
        fresh: ArrowDetail,
    ) {
        let before = self.detail.take();
        self.failure = None;
        self.detail = Some(match before {
            Some(before) => SlowParts::of(before).laid_over(fresh),
            None => fresh,
        });
    }

    pub(super) fn add(
        &mut self,
        slow: SlowParts,
    ) {
        self.detail = self.detail.take().map(|detail| slow.laid_over(detail));
    }

    pub(super) fn fail(
        &mut self,
        failure: ReadFailure,
    ) {
        if failure == ReadFailure::NotFound {
            self.detail = None;
        }
        self.failure = Some(failure);
    }
}
