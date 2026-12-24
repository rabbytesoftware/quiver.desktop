mod kind;
mod of_card;
mod policy;
mod tile_badge;

use crate::arrow_details::StatusGlyph;
use crate::domain::ArrowState;

pub use kind::TileBadgeKind;
pub(super) use of_card::badge_of;
pub use policy::BadgePolicy;
pub use tile_badge::TileBadge;

pub fn badge_for(
    state: ArrowState,
    user_installed: bool,
    policy: BadgePolicy,
) -> Option<TileBadge> {
    use TileBadgeKind as K;
    let busy = Some(StatusGlyph::Busy);
    let at_rest =
        |kind| (policy == BadgePolicy::WithLibraryState).then_some(TileBadge { kind, glyph: None });
    if !user_installed {
        return at_rest(K::NotInstalled);
    }
    let (kind, glyph) = match state {
        ArrowState::Running => (K::Running, Some(StatusGlyph::Running)),
        ArrowState::Detached => (K::NeedsAttention, Some(StatusGlyph::NeedsAttention)),
        ArrowState::Updating => (K::Updating, busy),
        ArrowState::Stopping | ArrowState::Draining => (K::Stopping, busy),
        ArrowState::Uninstalling => (K::Uninstalling, busy),
        ArrowState::Installing => (K::Installing, busy),
        ArrowState::Outdated => (K::Update, Some(StatusGlyph::UpdateAvailable)),
        ArrowState::Ready => return at_rest(K::Installed),
        ArrowState::Absent => return at_rest(K::NotInstalled),
        ArrowState::Removed => return None,
    };
    Some(TileBadge { kind, glyph })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(
        state: ArrowState,
        installed: bool,
        policy: BadgePolicy,
    ) -> Option<TileBadgeKind> {
        badge_for(state, installed, policy).map(|b| b.kind)
    }

    #[test]
    fn activity_states_always_get_a_badge() {
        use TileBadgeKind::*;
        let p = BadgePolicy::ActivityOnly;
        assert_eq!(kind(ArrowState::Running, true, p), Some(Running));
        assert_eq!(kind(ArrowState::Detached, true, p), Some(NeedsAttention));
        assert_eq!(kind(ArrowState::Updating, true, p), Some(Updating));
        assert_eq!(kind(ArrowState::Stopping, true, p), Some(Stopping));
        assert_eq!(kind(ArrowState::Draining, true, p), Some(Stopping));
        assert_eq!(kind(ArrowState::Uninstalling, true, p), Some(Uninstalling));
        assert_eq!(kind(ArrowState::Installing, true, p), Some(Installing));
        assert_eq!(kind(ArrowState::Outdated, true, p), Some(Update));
    }

    #[test]
    fn steady_states_are_silent_unless_the_screen_mixes_library_state() {
        let quiet = BadgePolicy::ActivityOnly;
        assert_eq!(kind(ArrowState::Ready, true, quiet), None);
        assert_eq!(kind(ArrowState::Absent, true, quiet), None);
        assert_eq!(kind(ArrowState::Absent, false, quiet), None);
        let mixed = BadgePolicy::WithLibraryState;
        assert_eq!(
            kind(ArrowState::Ready, true, mixed),
            Some(TileBadgeKind::Installed)
        );
        assert_eq!(
            kind(ArrowState::Absent, false, mixed),
            Some(TileBadgeKind::NotInstalled)
        );
        assert_eq!(
            kind(ArrowState::Absent, true, mixed),
            Some(TileBadgeKind::NotInstalled)
        );
        assert_eq!(kind(ArrowState::Removed, true, mixed), None);
    }

    #[test]
    fn a_row_outside_the_library_ignores_its_runtime_state() {
        assert_eq!(
            kind(ArrowState::Running, false, BadgePolicy::ActivityOnly),
            None
        );
    }

    #[test]
    fn glyphs_follow_the_status_vocabulary() {
        let glyph = |s| badge_for(s, true, BadgePolicy::ActivityOnly).and_then(|b| b.glyph);
        assert_eq!(glyph(ArrowState::Installing), Some(StatusGlyph::Busy));
        assert_eq!(glyph(ArrowState::Running), Some(StatusGlyph::Running));
        assert_eq!(
            glyph(ArrowState::Detached),
            Some(StatusGlyph::NeedsAttention)
        );
        assert_eq!(
            glyph(ArrowState::Outdated),
            Some(StatusGlyph::UpdateAvailable)
        );
    }

    #[test]
    fn labels_resolve_through_the_catalogue() {
        let badge = badge_for(ArrowState::Updating, true, BadgePolicy::ActivityOnly).unwrap();
        let words = crate::i18n::Translator::default();
        let custom = TileBadge {
            kind: TileBadgeKind::Custom("3 arrows".into()),
            glyph: None,
        };
        assert_eq!(badge.text(&words), "Updating…");
        assert_eq!(custom.text(&words), "3 arrows");
    }
}
