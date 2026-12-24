#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HostStep {
    Show,
    Hide,
    Keep,
}

pub fn host_step(
    route_namespace: Option<&str>,
    ready: bool,
    visible: Option<&str>,
) -> HostStep {
    let wanted = route_namespace.filter(|_| ready);
    match (wanted, visible) {
        (Some(want), Some(now)) if want == now => HostStep::Keep,
        (Some(_), _) => HostStep::Show,
        (None, Some(_)) => HostStep::Hide,
        (None, None) => HostStep::Keep,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaneBody {
    Starting,
    Open,
    Closed,
}

pub fn pane_body(
    ready: bool,
    window_open: bool,
) -> PaneBody {
    match (ready, window_open) {
        (false, _) => PaneBody::Starting,
        (true, true) => PaneBody::Open,
        (true, false) => PaneBody::Closed,
    }
}

pub fn eviction_name(
    namespace: &str,
    name: Option<&str>,
) -> String {
    name.filter(|n| !n.is_empty())
        .unwrap_or(namespace)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ready_app_is_shown_once_and_then_left_alone() {
        assert_eq!(host_step(Some("a"), true, None), HostStep::Show);
        assert_eq!(host_step(Some("a"), true, Some("a")), HostStep::Keep);
        assert_eq!(host_step(Some("b"), true, Some("a")), HostStep::Show);
    }

    #[test]
    fn nothing_opens_before_the_surface_answers() {
        assert_eq!(host_step(Some("a"), false, None), HostStep::Keep);
        assert_eq!(host_step(Some("a"), false, Some("a")), HostStep::Hide);
    }

    #[test]
    fn leaving_the_pane_hides_what_was_visible() {
        assert_eq!(host_step(None, true, Some("a")), HostStep::Hide);
        assert_eq!(host_step(None, true, None), HostStep::Keep);
    }

    #[test]
    fn the_body_follows_readiness_then_the_window() {
        assert_eq!(pane_body(false, false), PaneBody::Starting);
        assert_eq!(pane_body(false, true), PaneBody::Starting);
        assert_eq!(pane_body(true, true), PaneBody::Open);
        assert_eq!(pane_body(true, false), PaneBody::Closed);
    }

    #[test]
    fn an_unknown_arrow_is_named_by_its_namespace() {
        assert_eq!(eviction_name("github.com/x/y", None), "github.com/x/y");
        assert_eq!(eviction_name("github.com/x/y", Some("")), "github.com/x/y");
        assert_eq!(eviction_name("github.com/x/y", Some("Chat")), "Chat");
    }
}
