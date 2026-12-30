use super::*;
use crate::views::search::session::testing::{
    asked_of_the_network_once_a_later_search_asks, paused_clock, share_a_session_on, LATER,
};

#[gpui::test]
async fn the_session_all_search_pages_share_keeps_its_pass_when_one_is_left(
    cx: &mut TestAppContext
) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    let clock = paused_clock();
    share_a_session_on(&clock, &app, cx);
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    let left = view.downgrade();
    window.update(|window, _| window.remove_window());
    drop(view);
    window.run_until_parked();
    assert!(left.upgrade().is_none(), "the page is still held");
    let asked = asked_of_the_network_once_a_later_search_asks(&core, &clock);
    assert_eq!(asked, [json!({"q": "rust"}), json!({"q": LATER})]);
}
