use std::io;
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::Start;

pub(super) fn settle<Held>(
    mut take: impl FnMut() -> io::Result<Option<Held>>,
    mut ring: impl FnMut() -> bool,
    mut may_try_again: impl FnMut() -> bool,
) -> Start<Held> {
    loop {
        if let Some(taken) = take().transpose() {
            return Start::First(taken);
        }
        if ring() {
            return Start::Second;
        }
        if !may_try_again() {
            return Start::Stuck;
        }
    }
}

pub(super) fn patience(
    limit: Duration,
    pause: Duration,
) -> impl FnMut() -> bool {
    let began = Instant::now();
    move || {
        if began.elapsed() >= limit {
            return false;
        }
        sleep(pause);
        true
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn told(start: &Start<&str>) -> String {
        match start {
            Start::First(Ok(held)) => format!("first with {held}"),
            Start::First(Err(error)) => format!("first without: {error}"),
            Start::Second => "second".to_owned(),
            Start::Stuck => "stuck".to_owned(),
        }
    }

    fn never() -> bool {
        panic!("nobody was to be asked")
    }

    #[test]
    fn a_free_folder_is_taken_without_asking_anybody() {
        let start = settle(|| Ok(Some("the lock")), never, never);
        assert_eq!(told(&start), "first with the lock");
    }

    #[test]
    fn a_folder_that_cannot_be_locked_is_not_another_quiver() {
        let start = settle(|| Err(io::Error::other("no locks here")), never, never);
        assert_eq!(told(&start), "first without: no locks here");
    }

    #[test]
    fn whoever_is_answered_is_the_second() {
        let start = settle(|| Ok(None), || true, never);
        assert_eq!(told(&start), "second");
    }

    #[test]
    fn one_that_is_still_ending_is_waited_for() {
        let tries = Cell::new(0);
        let ended_by_the_third = || {
            tries.set(tries.get() + 1);
            Ok((tries.get() == 3).then_some("the lock"))
        };
        let start = settle(ended_by_the_third, || false, || true);
        assert_eq!(told(&start), "first with the lock");
        assert_eq!(tries.get(), 3);
    }

    #[test]
    fn one_that_neither_ends_nor_answers_is_given_up_on() {
        let left = Cell::new(2_u32);
        let start = settle(
            || Ok(None),
            || false,
            || left.replace(left.get().saturating_sub(1)) > 0,
        );
        assert_eq!(told(&start), "stuck");
        assert_eq!(left.get(), 0);
    }

    #[test]
    fn patience_ends_at_its_limit() {
        assert!(!patience(Duration::ZERO, Duration::MAX)());
        assert!(patience(Duration::MAX, Duration::ZERO)());
    }
}
