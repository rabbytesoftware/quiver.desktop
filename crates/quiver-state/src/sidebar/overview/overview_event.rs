#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverviewEvent {
    HostButton,
    PulledDown,
    PushedUp,
    Back,
    PageClicked,
    Escape,
    Navigated,
    SearchTyped,
    SidebarHidden,
    RemoteTurnedOff,
}
