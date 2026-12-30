use x11rb::protocol::xproto::{NotifyDetail, NotifyMode};
use x11rb::protocol::Event;

const WITHIN_THE_WINDOW: [NotifyDetail; 4] = [
    NotifyDetail::INFERIOR,
    NotifyDetail::POINTER,
    NotifyDetail::POINTER_ROOT,
    NotifyDetail::NONE,
];
const GRABS: [NotifyMode; 2] = [NotifyMode::GRAB, NotifyMode::UNGRAB];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusChange {
    Gained(u32),
    Lost(u32),
}

impl FocusChange {
    pub(super) fn of(event: &Event) -> Option<Self> {
        let (focus, change) = match event {
            Event::FocusIn(focus) => (focus, Self::Gained(focus.event)),
            Event::FocusOut(focus) => (focus, Self::Lost(focus.event)),
            _ => return None,
        };
        let stays = WITHIN_THE_WINDOW.contains(&focus.detail) || GRABS.contains(&focus.mode);
        (!stays).then_some(change)
    }
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::FocusInEvent;

    use super::*;

    const PAGE: u32 = 7;

    fn event(
        detail: NotifyDetail,
        mode: NotifyMode,
    ) -> FocusInEvent {
        FocusInEvent {
            response_type: 0,
            detail,
            sequence: 0,
            event: PAGE,
            mode,
        }
    }

    #[test]
    fn a_page_gains_and_loses_the_keyboard_only_to_another_window() {
        let real = event(NotifyDetail::NONLINEAR, NotifyMode::NORMAL);
        assert_eq!(
            FocusChange::of(&Event::FocusIn(real)),
            Some(FocusChange::Gained(PAGE))
        );
        assert_eq!(
            FocusChange::of(&Event::FocusOut(real)),
            Some(FocusChange::Lost(PAGE))
        );
        for detail in WITHIN_THE_WINDOW {
            let inside = event(detail, NotifyMode::NORMAL);
            assert_eq!(FocusChange::of(&Event::FocusOut(inside)), None);
        }
        for mode in GRABS {
            let grabbed = event(NotifyDetail::NONLINEAR, mode);
            assert_eq!(FocusChange::of(&Event::FocusOut(grabbed)), None);
        }
    }
}
