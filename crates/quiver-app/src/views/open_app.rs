use gpui::{px, size, Entity, Pixels, TestAppContext, VisualTestContext};
use quiver_theme::Mode;

use crate::demo::testing::demo_app;
use crate::model::{AppModel, ArrowDialog, Route};
use crate::shell::AppShell;
use crate::window::testing::{rooted, wear};

pub type Place = (&'static str, [f32; 4]);
pub type Rows = (&'static str, [f32; 2]);

pub const DESIGNED: (f32, f32) = (1384.0, 844.0);
const SNAPPED_BY: f32 = 0.5;
const ROUNDING: f32 = 0.01;

pub struct OpenApp<'a> {
    pub app: Entity<AppModel>,
    pub window: &'a mut VisualTestContext,
}

fn read_beside<const N: usize>(
    wanted: [f32; N],
    found: [Pixels; N],
) -> [f32; N] {
    std::array::from_fn(|index| {
        let (wanted, found) = (wanted[index], f32::from(found[index]));
        let is_there = (wanted - found).abs() <= SNAPPED_BY + ROUNDING;
        match is_there {
            true => wanted,
            false => found,
        }
    })
}

impl<'a> OpenApp<'a> {
    pub async fn on(
        route: Route,
        cx: &'a mut TestAppContext,
    ) -> Self {
        let app = demo_app(cx).await;
        cx.update(|cx| wear(cx, Mode::Light));
        app.update(cx, |app, cx| app.navigate(route, cx));
        let shown = app.clone();
        let (_, window) = rooted(cx, |window, cx| AppShell::new(shown, window, cx));
        let mut open = Self { app, window };
        open.is_as_large_as(DESIGNED);
        open
    }

    pub async fn on_a_dialog(
        arrow: &str,
        dialog: ArrowDialog,
        cx: &'a mut TestAppContext,
    ) -> Self {
        let open = Self::on(Route::arrow(arrow), cx).await;
        open.app.update(open.window, |app, cx| {
            app.open_arrow(arrow, Some(dialog), cx);
        });
        open.window.run_until_parked();
        open
    }

    pub fn is_as_large_as(
        &mut self,
        (width, height): (f32, f32),
    ) {
        self.window.simulate_resize(size(px(width), px(height)));
        self.window.run_until_parked();
    }

    pub fn places(
        &mut self,
        wanted: &[Place],
    ) -> Vec<Place> {
        let place = |(name, wanted): &Place| {
            let bounds = self.window.debug_bounds(name).expect(name);
            let (corner, size) = (bounds.origin, bounds.size);
            let found = [corner.x, corner.y, size.width, size.height];
            (*name, read_beside(*wanted, found))
        };
        wanted.iter().map(place).collect()
    }

    pub fn rows(
        &mut self,
        wanted: &[Rows],
    ) -> Vec<Rows> {
        let row = |(name, wanted): &Rows| {
            let bounds = self.window.debug_bounds(name).expect(name);
            let found = [bounds.origin.y, bounds.size.height];
            (*name, read_beside(*wanted, found))
        };
        wanted.iter().map(row).collect()
    }
}
