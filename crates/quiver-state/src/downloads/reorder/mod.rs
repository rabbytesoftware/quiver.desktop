mod drop_target;
mod pending_move;

pub use drop_target::DropTarget;
pub use pending_move::PendingMove;

use crate::domain::DownloadJob;

fn place_of(
    jobs: &[DownloadJob],
    id: &str,
) -> Option<u32> {
    jobs.iter().find(|job| job.id == id)?.position
}

fn place_without(
    left: u32,
    place: u32,
) -> u32 {
    match left < place {
        true => place - 1,
        false => place,
    }
}

pub fn drop_card(
    jobs: &[DownloadJob],
    dragged: &str,
    target: &DropTarget,
) -> Option<PendingMove> {
    let from = place_of(jobs, dragged)?;
    let to = match target {
        DropTarget::Now => 0,
        DropTarget::Before(id) => place_without(from, place_of(jobs, id)?),
        DropTarget::After(id) => place_without(from, place_of(jobs, id)?) + 1,
    };
    (to != from).then(|| PendingMove {
        job_id: dragged.to_string(),
        position: to,
        is_accepted: false,
    })
}

pub fn arrange<'a>(
    jobs: &'a [DownloadJob],
    moving: Option<&PendingMove>,
) -> Vec<&'a DownloadJob> {
    let placed = jobs.iter().filter_map(|job| Some((job.position?, job)));
    let mut placed: Vec<(u32, &DownloadJob)> = placed.collect();
    placed.sort_by_key(|(place, _)| *place);
    let from = moving.and_then(|moving| place_of(jobs, &moving.job_id));
    let Some((moving, from)) = moving.zip(from) else {
        return placed.into_iter().map(|(_, job)| job).collect();
    };
    let (moved, others): (Vec<_>, Vec<_>) = placed.into_iter().partition(|(at, _)| *at == from);
    let is_before = |(at, _): &(u32, &DownloadJob)| place_without(from, *at) < moving.position;
    let (before, after): (Vec<_>, Vec<_>) = others.into_iter().partition(is_before);
    let in_order = before.into_iter().chain(moved).chain(after);
    in_order.map(|(_, job)| job).collect()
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
    fn a_card_goes_to_the_real_place_of_its_neighbour_in_a_line_with_others() {
        let jobs = [job("a", Some(0)), job("b", Some(3)), job("c", Some(5))];
        let position = |dragged, target| drop_card(&jobs, dragged, &target).unwrap().position;
        assert_eq!(position("c", DropTarget::Before("b".into())), 3);
        assert_eq!(position("a", DropTarget::Before("c".into())), 4);
        assert_eq!(position("a", DropTarget::After("b".into())), 3);
        let moving = drop_card(&jobs, "a", &DropTarget::After("b".into()));
        let shown = arrange(&jobs, moving.as_ref());
        let shown: Vec<&str> = shown.iter().map(|job| job.id.as_str()).collect();
        assert_eq!(shown, ["b", "a", "c"]);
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
            is_accepted: false,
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
