use crate::color::Color;
use crate::gradient::{nominal_under, Conditions, SidebarSide};
use crate::painted::{color_of, opaque};
use crate::window_coat::WindowCoat;

const WINDOW: [f64; 2] = [1440.0, 900.0];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarGlass {
    ground: Color,
    light: Color,
}

impl SidebarGlass {
    pub fn behind(
        coat: &WindowCoat,
        conditions: Conditions,
    ) -> Option<Self> {
        if !conditions.backing().is_see_through() {
            return None;
        }
        let [width, height] = WINDOW;
        let from_its_edge = f64::from(conditions.sidebar_width()) / 2.0;
        let across = match conditions.sidebar() {
            SidebarSide::Left => from_its_edge,
            SidebarSide::Right => width - from_its_edge,
        };
        Some(Self {
            ground: color_of(coat.fill.sample([across, height / 2.0], WINDOW)),
            light: opaque(nominal_under(conditions.scheme())),
        })
    }

    pub fn wash(
        self,
        wanted: Color,
    ) -> Color {
        let clear = Color::OPAQUE - self.ground.a;
        if clear <= 0.0 {
            return wanted;
        }
        let channels = [
            (wanted.r, self.ground.r, self.light.r),
            (wanted.g, self.ground.g, self.light.g),
            (wanted.b, self.ground.b, self.light.b),
        ];
        let lit = channels.map(|(wanted, ground, light)| {
            let painted = ground * self.ground.a;
            (wanted - painted - light * clear, painted + light)
        });
        let strength = lit.map(reachable).into_iter().fold(clear, f32::max);
        let a = wanted.a * strength;
        if a.min(wanted.a) >= clear {
            return self.wash_that_hides_the_glass(wanted);
        }
        let [r, g, b] = lit.map(|(change, full)| (full + change / strength).clamp(0.0, 1.0));
        Color { r, g, b, a }
    }

    fn wash_that_hides_the_glass(
        self,
        wanted: Color,
    ) -> Color {
        let clear = Color::OPAQUE - self.ground.a;
        let share = clear * (Color::OPAQUE - wanted.a) / wanted.a;
        let lit = |channel: f32, light: f32| (channel + light * share).min(1.0);
        Color {
            r: lit(wanted.r, self.light.r),
            g: lit(wanted.g, self.light.g),
            b: lit(wanted.b, self.light.b),
            a: wanted.a,
        }
    }
}

fn reachable((change, full): (f32, f32)) -> f32 {
    if change < 0.0 {
        return -change / full;
    }
    if full < Color::OPAQUE {
        return change / (Color::OPAQUE - full);
    }
    0.0
}

#[cfg(test)]
mod tests;
