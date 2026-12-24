use super::click::Click;
use super::{LaterClick, LaterClicks, Tried};
use crate::arrow_details::banner::Action;

#[derive(Default)]
pub(super) struct ArrowClicks {
    under_way: Vec<Click>,
}

fn seen_by_others(sends: &Tried) -> LaterClick {
    match sends {
        Tried::Action(Action::Stop) | Tried::Uninstall | Tried::RemoveFromLibrary => {
            LaterClick::End
        }
        Tried::Action(_) => LaterClick::Another,
    }
}

impl ArrowClicks {
    pub(super) fn begin(
        &mut self,
        tried: &Tried,
    ) -> Option<LaterClicks> {
        let sends = tried.sends();
        let (same, others): (Vec<_>, Vec<_>) = self
            .under_way
            .iter()
            .partition(|click| click.sends == sends);
        for click in others {
            click.later.note(seen_by_others(&sends));
        }
        if same.iter().any(|click| click.later.try_join()) {
            return None;
        }
        for click in same {
            click.later.mark_replaced();
        }
        let later = LaterClicks::default();
        self.under_way.push(Click {
            sends,
            later: later.clone(),
        });
        Some(later)
    }

    pub(super) fn end(
        &mut self,
        later: &LaterClicks,
    ) {
        self.under_way.retain(|click| !click.later.is(later));
    }
}

#[cfg(test)]
mod tests {
    use futures_util::future::FutureExt;

    use super::*;

    fn click(
        clicks: &mut ArrowClicks,
        action: Action,
    ) -> Option<LaterClicks> {
        clicks.begin(&Tried::Action(action))
    }

    fn gave_up(later: &LaterClicks) -> bool {
        later.give_up_after_another().now_or_never().is_some()
    }

    #[test]
    fn a_run_goes_on_when_the_last_click_is_the_same_again() {
        let mut clicks = ArrowClicks::default();
        let first = click(&mut clicks, Action::Start).unwrap();
        assert!(!gave_up(&first));
        assert!(click(&mut clicks, Action::Stop).is_some());
        assert!(click(&mut clicks, Action::Start).is_none());
        assert!(!gave_up(&first));
    }

    #[test]
    fn a_run_that_gave_up_is_never_the_answer_to_a_new_click() {
        let mut clicks = ArrowClicks::default();
        let first = click(&mut clicks, Action::Start).unwrap();
        click(&mut clicks, Action::Stop);
        assert!(gave_up(&first));
        let third = click(&mut clicks, Action::Start).unwrap();
        assert!(!gave_up(&third));
    }

    #[test]
    fn a_run_that_was_sent_before_a_stop_is_not_the_one_clicked_after_it() {
        let mut clicks = ArrowClicks::default();
        let first = click(&mut clicks, Action::Start).unwrap();
        first.mark_sent();
        assert!(click(&mut clicks, Action::Start).is_none());
        click(&mut clicks, Action::Stop);
        assert!(!first.is_replaced());
        assert!(click(&mut clicks, Action::Start).is_some());
        assert!(first.is_replaced());
        assert!(!gave_up(&first));
    }

    #[test]
    fn a_click_that_ended_is_forgotten_and_no_other() {
        let mut clicks = ArrowClicks::default();
        let backup = || Action::Run("backup".into());
        let first = click(&mut clicks, Action::Start).unwrap();
        click(&mut clicks, backup());
        clicks.end(&first);
        assert!(click(&mut clicks, Action::Start).is_some());
        assert!(click(&mut clicks, backup()).is_none());
    }

    #[test]
    fn only_what_ends_an_arrow_ends_its_restart() {
        for (then, ends) in [
            (Tried::Action(Action::Stop), true),
            (Tried::Uninstall, true),
            (Tried::RemoveFromLibrary, true),
            (Tried::Action(Action::Run("backup".into())), false),
            (Tried::Action(Action::Start), false),
        ] {
            let mut clicks = ArrowClicks::default();
            let restart = click(&mut clicks, Action::Restart).unwrap();
            clicks.begin(&then);
            assert_eq!(restart.try_give_up_after(LaterClick::End), ends, "{then:?}");
        }
    }
}
