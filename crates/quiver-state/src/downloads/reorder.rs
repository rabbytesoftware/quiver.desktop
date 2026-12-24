use crate::domain::DownloadJob;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingMove {
    pub job_id: String,
    pub position: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropTarget {
    Now,
    Before(String),
    After(String),
}

fn in_order(jobs: &[DownloadJob]) -> Vec<&DownloadJob> {
    let mut placed: Vec<&DownloadJob> = jobs.iter().filter(|j| j.position.is_some()).collect();
    placed.sort_by_key(|job| job.position);
    placed
}

fn index_of(
    jobs: &[&DownloadJob],
    id: &str,
) -> Option<usize> {
    jobs.iter().position(|job| job.id == id)
}

pub fn drop_card(
    jobs: &[DownloadJob],
    dragged: &str,
    target: &DropTarget,
) -> Option<PendingMove> {
    let mut placed = in_order(jobs);
    let from = index_of(&placed, dragged)?;
    placed.remove(from);
    let to = match target {
        DropTarget::Now => 0,
        DropTarget::Before(id) => index_of(&placed, id)?,
        DropTarget::After(id) => index_of(&placed, id)? + 1,
    };
    if to == from {
        return None;
    }
    Some(PendingMove {
        job_id: dragged.to_string(),
        position: u32::try_from(to).ok()?,
    })
}

pub fn arrange<'a>(
    jobs: &'a [DownloadJob],
    moving: Option<&PendingMove>,
) -> Vec<&'a DownloadJob> {
    let mut placed = in_order(jobs);
    let Some(moving) = moving else {
        return placed;
    };
    let Some(from) = index_of(&placed, &moving.job_id) else {
        return placed;
    };
    let job = placed.remove(from);
    let to = usize::try_from(moving.position).unwrap_or(usize::MAX);
    placed.insert(to.min(placed.len()), job);
    placed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(
        id: &str,
        position: Option<u32>,
    ) -> DownloadJob {
        DownloadJob {
            id: id.into(),
            position,
            ..DownloadJob::default()
        }
    }

    fn jobs() -> Vec<DownloadJob> {
        vec![
            job("c", Some(2)),
            job("a", Some(0)),
            job("installing", None),
            job("b", Some(1)),
        ]
    }

    fn position(
        dragged: &str,
        target: DropTarget,
    ) -> Option<u32> {
        drop_card(&jobs(), dragged, &target).map(|moved| moved.position)
    }

    #[test]
    fn a_card_goes_where_it_is_dropped() {
        assert_eq!(position("c", DropTarget::Now), Some(0));
        assert_eq!(position("c", DropTarget::Before("b".into())), Some(1));
        assert_eq!(position("b", DropTarget::After("c".into())), Some(2));
        assert_eq!(position("a", DropTarget::After("b".into())), Some(1));
    }

    #[test]
    fn a_drop_that_changes_nothing_asks_for_nothing() {
        assert_eq!(position("b", DropTarget::After("a".into())), None);
        assert_eq!(position("b", DropTarget::Before("c".into())), None);
        assert_eq!(position("a", DropTarget::Now), None);
        assert_eq!(position("installing", DropTarget::Now), None);
        assert_eq!(position("b", DropTarget::After("gone".into())), None);
    }

    #[test]
    fn the_queue_shows_a_card_in_its_new_place_while_it_waits() {
        let jobs = jobs();
        let to = |position| PendingMove {
            job_id: "c".into(),
            position,
        };
        let names = |moving: Option<PendingMove>| -> Vec<&str> {
            arrange(&jobs, moving.as_ref())
                .iter()
                .map(|job| job.id.as_str())
                .collect()
        };
        assert_eq!(names(None), ["a", "b", "c"]);
        assert_eq!(names(Some(to(1))), ["a", "c", "b"]);
        assert_eq!(names(Some(to(0))), ["c", "a", "b"]);
        assert_eq!(names(Some(to(9))), ["a", "b", "c"]);
    }
}
