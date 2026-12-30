#[cfg(target_os = "linux")]
mod gtk_motion;

use std::fmt::Display;

use gpui::{App, AsyncApp};
use quiver_platform::motion::MotionPreference;
#[cfg(not(target_os = "linux"))]
use quiver_platform::motion::MotionWatch;
use quiver_ui::WantedMotion;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

#[cfg(target_os = "linux")]
use self::gtk_motion::GtkMotion as MotionWatch;

pub fn follow_the_system(cx: &mut App) {
    let (told, changes) = unbounded_channel();
    let watch = MotionWatch::told_to(move |preference| {
        told.send(preference).ok();
    });
    keep(watch, changes, cx);
}

fn keep<Watch: 'static>(
    watch: Result<Watch, impl Display>,
    changes: UnboundedReceiver<MotionPreference>,
    cx: &App,
) {
    let watch = watch.inspect_err(|error| log::warn!("{error}")).ok();
    cx.spawn(async move |cx| {
        let _watch = watch;
        wear_each(changes, cx).await;
    })
    .detach();
}

async fn wear_each(
    mut changes: UnboundedReceiver<MotionPreference>,
    cx: &mut AsyncApp,
) {
    while let Some(preference) = changes.recv().await {
        if cx.update(|cx| wanted_by(preference).install(cx)).is_err() {
            return;
        }
    }
}

fn wanted_by(preference: MotionPreference) -> WantedMotion {
    match preference {
        MotionPreference::Full => WantedMotion::Full,
        MotionPreference::Reduced => WantedMotion::Reduced,
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn everything_moves_as_the_system_last_said(cx: &mut TestAppContext) {
        let (told, changes) = unbounded_channel();
        cx.update(|cx| keep(Ok::<_, String>(()), changes, cx));
        for (preference, wanted) in [
            (MotionPreference::Reduced, WantedMotion::Reduced),
            (MotionPreference::Full, WantedMotion::Full),
        ] {
            told.send(preference).unwrap();
            cx.run_until_parked();
            assert_eq!(cx.read(|cx| *cx.global::<WantedMotion>()), wanted);
        }
    }

    #[gpui::test]
    fn what_was_read_is_worn_also_when_no_change_can_be_heard(cx: &mut TestAppContext) {
        let (told, changes) = unbounded_channel();
        told.send(MotionPreference::Reduced).unwrap();
        drop(told);
        cx.update(|cx| keep(Err::<(), _>("no thread"), changes, cx));
        cx.run_until_parked();
        let worn = cx.read(|cx| *cx.global::<WantedMotion>());
        assert_eq!(worn, WantedMotion::Reduced);
    }
}
