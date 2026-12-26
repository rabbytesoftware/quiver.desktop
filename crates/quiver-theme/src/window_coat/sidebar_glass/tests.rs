use super::*;
use crate::gradient::test_support::blended;
use crate::gradient::{pages, Backing, Scheme, SpaceTheme};
use crate::mode::Mode;
use crate::painted::{conditions, painted_tokens};
use crate::tint::Tint;
use crate::tokens::Tokens;

const PAGE_AT_MOST: f32 = 2.0;
const WASH_AT_MOST: f32 = 4.0;
const CHANNEL_MAX: f32 = 255.0;
const LAYERS_WASH: f32 = 0.12;
const ON_THE_PAGE: [f64; 2] = [900.0, 450.0];
const DOWN_THE_SIDEBAR: [[f64; 2]; 3] = [[20.0, 40.0], [130.0, 450.0], [250.0, 860.0]];

type Look = (Conditions, Tokens, WindowCoat);

fn blended_by_gpui(
    layers: &[Color],
    glass: Color,
) -> [f32; 3] {
    let window = layers
        .iter()
        .fold(Color::rgba(0.0, 0.0, 0.0, 0.0), |below, layer| {
            let mix = |top: f32, below: f32| top * layer.a + below * (1.0 - layer.a);
            Color {
                r: mix(layer.r, below.r),
                g: mix(layer.g, below.g),
                b: mix(layer.b, below.b),
                a: (below.a + layer.a).min(1.0),
            }
        });
    let shown = |painted: f32, glass: f32| painted + glass * (1.0 - window.a);
    [
        shown(window.r, glass.r),
        shown(window.g, glass.g),
        shown(window.b, glass.b),
    ]
}

fn blended_as_usual(
    layers: &[Color],
    glass: Color,
) -> [f32; 3] {
    let seen = layers.iter().fold(glass, |below, layer| layer.over(below));
    [seen.r, seen.g, seen.b]
}

fn apart(
    one: [f32; 3],
    other: [f32; 3],
) -> f32 {
    let channels = one.into_iter().zip(other);
    channels.fold(0.0, |most: f32, (one, other)| {
        most.max((one - other).abs() * CHANNEL_MAX)
    })
}

fn glasses(mode: Mode) -> [Color; 3] {
    let seen = match mode {
        Mode::Light => [[196, 190, 184], [220, 218, 214], [246, 246, 250]],
        Mode::Dark => [[28, 26, 26], [44, 40, 38], [62, 58, 56]],
    };
    seen.map(Color::from_bytes)
}

fn themes() -> Vec<SpaceTheme> {
    let presets = pages();
    [
        (&presets[0][0], 0.55),
        (&presets[1][2], 0.4),
        (&presets[2][3], 0.8),
    ]
    .map(|(preset, strength)| blended(preset, strength))
    .into()
}

fn looks() -> Vec<Look> {
    let backings = [Backing::Translucent, Backing::Untinted];
    let modes = [Mode::Light, Mode::Dark];
    let all = modes
        .into_iter()
        .flat_map(|mode| backings.map(|backing| (mode, backing)));
    all.flat_map(|(mode, backing)| looks_of(mode, backing))
        .collect()
}

fn looks_of(
    mode: Mode,
    backing: Backing,
) -> Vec<Look> {
    let look = conditions(mode, backing);
    let plain = (
        Tokens::neutral(mode, backing),
        WindowCoat::painted(&SpaceTheme::default(), look),
    );
    let art = Tint::of_hue(30.0);
    let auto = (art.tokens(mode, backing), WindowCoat::tinted(art, look));
    let manual = themes().into_iter().map(|theme| {
        (
            painted_tokens(&theme, look),
            WindowCoat::painted(&theme, look),
        )
    });
    let all = [plain, auto].into_iter().chain(manual);
    all.map(|(tokens, coat)| (look, tokens, coat.with_the_page(tokens.pane, backing)))
        .collect()
}

fn mode_of(look: &Look) -> Mode {
    crate::painted::mode_of(look.0)
}

fn washes(tokens: &Tokens) -> Vec<Color> {
    let ink = tokens.sidebar_foreground.with_alpha(1.0);
    vec![
        ink.with_alpha(Tokens::ROW_WASH),
        ink.with_alpha(Tokens::BAR_WASH),
        ink.with_alpha(LAYERS_WASH),
        tokens.sidebar_line,
        tokens.sidebar_soft_strong,
        tokens.sidebar_selected,
        tokens.sidebar_tab,
    ]
}

fn page_error(
    (_, tokens, coat): &Look,
    painted: &[Color],
    glass: Color,
) -> f32 {
    let window = color_of(coat.fill.sample(ON_THE_PAGE, WINDOW));
    apart(
        blended_by_gpui(painted, glass),
        blended_as_usual(&[window, tokens.pane], glass),
    )
}

fn page_of((_, _, coat): &Look) -> Color {
    let page = coat.page.as_ref().expect("a page of its own");
    color_of(page.fill.sample(ON_THE_PAGE, WINDOW))
}

#[test]
fn the_page_is_what_its_tokens_say_over_any_glass() {
    for look in looks() {
        let glasses = glasses(mode_of(&look));
        for glass in glasses.into_iter().chain([Color::BLACK, Color::WHITE]) {
            let off = page_error(&look, &[page_of(&look)], glass);
            assert!(off <= PAGE_AT_MOST, "{off} over {glass:?}: {look:?}");
        }
    }
}

#[test]
fn a_page_laid_over_the_wash_would_be_too_dark() {
    let bright = Color::from_bytes([246, 246, 250]);
    let auto = &looks_of(Mode::Light, Backing::Translucent)[1];
    let window = color_of(auto.2.fill.sample(ON_THE_PAGE, WINDOW));
    let off = page_error(auto, &[window, auto.1.pane], bright);
    assert!(off > 10.0 * PAGE_AT_MOST, "{off}");
}

fn wash_errors(
    look: &Look,
    desktops: &[Color],
    painted: impl Fn(Color) -> Color,
) -> f32 {
    let mut most = 0.0_f32;
    for window in DOWN_THE_SIDEBAR.map(|at| color_of(look.2.fill.sample(at, WINDOW))) {
        for (wanted, &desktop) in washes(&look.1)
            .into_iter()
            .flat_map(|wash| desktops.iter().map(move |desktop| (wash, desktop)))
        {
            let shown = blended_by_gpui(&[window, painted(wanted)], desktop);
            most = most.max(apart(shown, blended_as_usual(&[window, wanted], desktop)));
        }
    }
    most
}

#[test]
fn a_wash_over_the_sidebar_is_what_its_token_says() {
    for look in looks() {
        let glass = SidebarGlass::behind(&look.2, look.0).expect("glass");
        let off = wash_errors(&look, &glasses(mode_of(&look)), |wash| glass.wash(wash));
        assert!(off <= WASH_AT_MOST, "{off}: {look:?}");
    }
}

#[test]
fn a_wash_painted_as_its_token_says_would_be_too_dark() {
    let auto = &looks_of(Mode::Light, Backing::Translucent)[1];
    let off = wash_errors(auto, &glasses(Mode::Light), |wash| wash);
    assert!(off > 3.0 * WASH_AT_MOST, "{off}");
}

#[test]
fn an_opaque_window_has_no_glass_and_no_page_of_its_own() {
    for mode in [Mode::Light, Mode::Dark] {
        for (look, _, coat) in looks_of(mode, Backing::Opaque) {
            assert_eq!(SidebarGlass::behind(&coat, look), None);
            assert_eq!(coat.page, None);
        }
    }
}

#[test]
fn a_wash_that_glass_cannot_carry_keeps_its_own_strength() {
    let glass = SidebarGlass {
        ground: Color::rgba(0.2, 0.2, 0.2, 0.55),
        light: opaque(nominal_under(Scheme::Light)),
    };
    let wash = Color::WHITE.with_alpha(Tokens::ROW_WASH);
    assert_eq!(glass.wash(wash), wash);
}

#[test]
fn a_sidebar_on_the_right_stands_on_the_colour_of_that_side() {
    let theme = &themes()[1];
    let [left, right] = [SidebarSide::Left, SidebarSide::Right].map(|side| {
        let look = conditions(Mode::Light, Backing::Translucent).with_sidebar(side);
        let coat = WindowCoat::painted(theme, look);
        let at = match side {
            SidebarSide::Left => 130.0,
            SidebarSide::Right => WINDOW[0] - 130.0,
        };
        let ground = SidebarGlass::behind(&coat, look).expect("glass").ground;
        assert_eq!(ground, color_of(coat.fill.sample([at, 450.0], WINDOW)));
        ground
    });
    assert_ne!(left, right);
}
