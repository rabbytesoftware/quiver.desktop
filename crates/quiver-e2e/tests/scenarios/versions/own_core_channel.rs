use crate::support::arrows::{library, wait_arrow};
use crate::support::core_update::{open_engine, Setup};
use crate::support::desktop::native_menu::opened;
use crate::support::desktop::version_menu::{choose_channel, wait_channel, IN_SETTINGS};
use crate::support::events::wait::LONG;
use crate::support::upstream::{ReleaseOptions, Upstream};
use crate::support::NS_CORE;

const OTHER: &str = "beta";
const OTHER_RELEASE: &str = "beta-26.5.90";
const IN_ENGINE: &str = "settings.engine.channel-select";
const FIRST_MENU: usize = 1;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn quiver_core_goes_to_another_channel_and_both_places_show_it() {
    let same_program = Upstream::core_tags()[0].clone();
    let options = ReleaseOptions {
        binary_of: Some(&same_program),
        ..ReleaseOptions::default()
    };
    Upstream::load().publish_core_release_with(OTHER_RELEASE, options);
    let mut s = Setup::start("own_core_channel").await;
    s.app.click(&format!("sidebar.row.{NS_CORE}")).await;
    s.app.click("arrow.open-settings").await;
    s.app.click("arrow.settings.version").await;
    s.app.click(IN_SETTINGS).await;
    let offered = opened(&mut s.app, FIRST_MENU).await;
    let version = s.app.find("arrow.settings.version.version").await;
    assert!(version.is_none(), "{version:?}");
    choose_channel(&mut s.app, IN_SETTINGS, &offered, OTHER, FIRST_MENU).await;
    s.app.shot("chosen").await;
    s.app.click("arrow.settings.apply").await;
    s.app.gone("arrow.settings").await;

    let switched = format!("{NS_CORE}@{OTHER}");
    wait_arrow(&s.core, &switched, "in the library", |_| true).await;
    let only_the_new_one = || async {
        let kept = library(&s.core).await;
        let own = kept.into_iter().find(|(name, _)| name == NS_CORE);
        own.filter(|(_, versions)| versions[..] == [OTHER])
    };
    s.core
        .until("the row before to go", LONG, only_the_new_one)
        .await;

    open_engine(&mut s.app).await;
    wait_channel(&mut s.app, IN_ENGINE, OTHER).await;
    s.app.shot("in-settings").await;
    s.app.click(&format!("sidebar.row.{NS_CORE}")).await;
    s.app.click("arrow.open-settings").await;
    s.app.click("arrow.settings.version").await;
    wait_channel(&mut s.app, IN_SETTINGS, OTHER).await;
}
