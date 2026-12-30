mod controls;

use gpui::{Fill, Hsla, Modifiers, Rgba, TestAppContext};
use quiver_state::shell::SidebarPresence;
use quiver_theme::gradient::Backing;
use quiver_theme::{Color, Mode, SidebarGlass, Tokens};
use quiver_ui::{ActiveQuiver as _, WantedMotion};

use super::AppShell;
use crate::demo::testing::demo_app;
use crate::window::testing::rooted;
use controls::Controls;

const SEE_THROUGH: Backing = Backing::Translucent;
const SEARCH_WASH: f32 = 0.07;
const SELECTED_WASH: f32 = 0.1;

fn washed(
    glass: Option<SidebarGlass>,
    plain: Hsla,
) -> Fill {
    let Some(glass) = glass else {
        return plain.into();
    };
    let Rgba { r, g, b, a } = plain.into();
    let Color { r, g, b, a } = glass.wash(Color::rgba(r, g, b, a));
    Hsla::from(Rgba { r, g, b, a }).into()
}

#[gpui::test]
async fn what_stands_over_the_sidebar_is_painted_for_its_glass(cx: &mut TestAppContext) {
    let app = demo_app(cx).await;
    cx.update(|cx| {
        WantedMotion::Reduced.install(cx);
        let tokens = Tokens::neutral(Mode::Dark, SEE_THROUGH);
        quiver_ui::install(cx, Mode::Dark, SEE_THROUGH, &tokens);
    });
    for (sidebar, is_on_glass) in [
        (SidebarPresence::Docked, true),
        (SidebarPresence::Hidden, false),
    ] {
        app.update(cx, |app, _| app.shell.sidebar = sidebar);
        let model = app.clone();
        let (shell, _) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
        let look = shell.read_with(cx, |shell, _| shell.look.clone());
        let worn = look.read_with(cx, |look, _| look.worn.clone()).unwrap();
        assert_eq!(worn.sidebar_glass.is_some(), is_on_glass, "{sidebar:?}");
        assert!(worn.rail_glass.is_some(), "{sidebar:?}");
        let ink = cx.update(|cx| cx.quiver().palette.sidebar_foreground);

        let (controls, cx) = rooted(cx, Controls::new);
        for (index, pointed_at, glass, wash) in [
            (0, "search-place", worn.sidebar_glass, SEARCH_WASH),
            (1, "modes-place", worn.sidebar_glass, Tokens::BAR_WASH),
            (2, "row-place", worn.sidebar_glass, Tokens::ROW_WASH),
            (3, "search-place", worn.rail_glass, SELECTED_WASH),
            (4, "other-place", worn.rail_glass, Tokens::ROW_WASH),
        ] {
            let at = cx.debug_bounds(pointed_at).expect(pointed_at).center();
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            let found = controls.read_with(cx, |controls, _| controls.backgrounds[index].clone());
            let wanted = washed(glass, ink.opacity(wash));
            assert_eq!(found, wanted, "{sidebar:?} {index}");
        }
    }
}
