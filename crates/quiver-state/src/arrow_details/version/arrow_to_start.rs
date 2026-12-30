use crate::arrow_details::banner::Action;
use crate::arrow_details::channel::ChannelSelection;
use crate::domain::ArrowDetail;
use crate::namespace::with_selector;

fn follows_the_pick(
    action: &Action,
    detail: &ArrowDetail,
) -> bool {
    let adds = matches!(
        action,
        Action::Install | Action::Reinstall | Action::AddToLibrary
    );
    adds && !detail.user_installed
}

pub fn picks_another_version(
    detail: &ArrowDetail,
    picked: &ChannelSelection,
) -> bool {
    let shown = ChannelSelection::of(detail).selector();
    follows_the_pick(&Action::Install, detail) && picked.selector() != shown
}

pub fn arrow_to_start(
    detail: &ArrowDetail,
    picked: &ChannelSelection,
    action: &Action,
) -> String {
    let selector = picked
        .selector()
        .filter(|_| follows_the_pick(action, detail));
    match selector {
        Some(selector) => with_selector(&detail.namespace, &selector),
        None => detail.namespace.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_picked_version_is_followed_only_until_the_arrow_is_in_the_library() {
        const STABLE: &str = "github.com/acme/game@stable";
        const NIGHTLY: &str = "github.com/acme/game@nightly";
        for (user_installed, action, expected) in [
            (false, Action::Install, NIGHTLY),
            (false, Action::Reinstall, NIGHTLY),
            (false, Action::AddToLibrary, NIGHTLY),
            (false, Action::Start, STABLE),
            (true, Action::Install, STABLE),
            (true, Action::Reinstall, STABLE),
        ] {
            let channel = json!({"name": "nightly", "kind": "pointer", "latest": "nightly"});
            let detail = ArrowDetail {
                namespace: STABLE.into(),
                user_installed,
                channels: vec![serde_json::from_value(channel).unwrap()],
                ..ArrowDetail::default()
            };
            let mut picked = ChannelSelection::of(&detail);
            picked.select_channel("nightly");
            let started = arrow_to_start(&detail, &picked, &action);
            assert_eq!(started, expected, "{user_installed} {action:?}");
        }
    }
}
