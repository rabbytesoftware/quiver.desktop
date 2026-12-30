use crate::gradient::backdrop::{nominal_under, Conditions, SidebarSide};
use crate::gradient::fill::fill;
use crate::gradient::rgb::{contrast_ratio, mean, Rgb, Rgba};
use crate::gradient::space_theme::SpaceTheme;

const WINDOW: [f64; 2] = [1440.0, 900.0];
const ROWS: u8 = 5;
const FIRST_TABS_PAST_SIDEBAR: [f64; 2] = [130.0, 260.0];
const TAB_ROW: f64 = 20.0;

#[derive(Debug)]
pub(crate) struct Painted {
    under_text: Vec<Rgb>,
    behind_sidebar: Rgb,
}

impl Painted {
    pub(crate) fn of(
        theme: &SpaceTheme,
        conditions: Conditions,
    ) -> Self {
        let fill = fill(theme, conditions);
        let texture = theme.texture();
        let lit = 1.0 - texture.opacity() * texture.kind().shade();
        let shown = |under: Rgb, at: [f64; 2]| {
            let seen = fill.sample(at, WINDOW).over(Rgba::new(under.exact(), 1.0));
            Rgb::rounded(seen.channels().map(|channel| channel * lit))
        };
        let [width, height] = WINDOW;
        let down = |row: u8| height * f64::from(row) / f64::from(ROWS);
        let side = conditions.sidebar();
        let from_edge = |x: f64| match side {
            SidebarSide::Left => x,
            SidebarSide::Right => width - x,
        };
        let wide = f64::from(conditions.sidebar_width());
        let across = [0.0, wide / 2.0, wide];
        let mut texts: Vec<[f64; 2]> = (0..=ROWS)
            .flat_map(|row| across.map(|x| [from_edge(x), down(row)]))
            .collect();
        let nominal = nominal_under(conditions.scheme());
        let behind_sidebar = mean(texts.iter().map(|&at| shown(nominal, at)));
        texts.extend(FIRST_TABS_PAST_SIDEBAR.map(|past| [from_edge(wide + past), TAB_ROW]));
        let on = |under: Rgb| texts.iter().map(move |&at| (under, at));
        let under_text = conditions.grounds().into_iter().flat_map(on);
        Self {
            under_text: under_text.map(|(under, at)| shown(under, at)).collect(),
            behind_sidebar,
        }
    }

    pub(crate) fn behind_sidebar(&self) -> Rgb {
        self.behind_sidebar
    }

    pub(crate) fn worst(
        &self,
        text: Rgb,
    ) -> Rgb {
        let samples = self.under_text.iter().copied();
        let worst =
            samples.min_by(|&a, &b| contrast_ratio(text, a).total_cmp(&contrast_ratio(text, b)));
        worst.unwrap_or(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gradient::backdrop::{Backing, Scheme};
    use crate::gradient::test_support::theme;

    #[test]
    fn the_samples_follow_the_text_out_as_the_sidebar_widens() {
        let conditions = Conditions::new(Scheme::Light, Backing::Opaque);
        let blend = theme(&[[255, 255, 0], [0, 0, 255]], 0.8);
        let behind = |under: Conditions| Painted::of(&blend, under).behind_sidebar();
        let default = behind(conditions);
        assert_eq!(default, behind(conditions.with_sidebar_width(260.0)));
        assert_ne!(default, behind(conditions.with_sidebar_width(640.0)));
    }

    #[test]
    fn a_blend_reads_worst_where_it_is_nearest_the_text() {
        let conditions = Conditions::new(Scheme::Light, Backing::Opaque);
        let painted = Painted::of(&theme(&[[255, 255, 0], [0, 0, 255]], 0.8), conditions);
        let [white, black] = [255, 0].map(|shade| painted.worst(Rgb::from([shade; 3])));
        let against = |color| contrast_ratio(Rgb::from([0; 3]), color);
        assert!(against(white) > against(black), "{white:?} {black:?}");
    }

    #[test]
    fn over_untinted_glass_the_ink_is_solved_for_a_black_and_a_white_desktop() {
        let blend = theme(&[[255, 255, 0], [0, 0, 255]], 0.4);
        let worst = |backing: Backing| {
            let conditions = Conditions::new(Scheme::Light, backing);
            let painted = Painted::of(&blend, conditions);
            [0, 255].map(|shade| {
                let ink = Rgb::from([shade; 3]);
                contrast_ratio(ink, painted.worst(ink))
            })
        };
        let (tinted, untinted) = (worst(Backing::Translucent), worst(Backing::Untinted));
        assert!(untinted[0] < tinted[0], "{untinted:?} {tinted:?}");
        assert!(untinted[1] < tinted[1], "{untinted:?} {tinted:?}");
    }
}
