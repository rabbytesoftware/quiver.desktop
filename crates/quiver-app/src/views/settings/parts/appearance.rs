use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Entity, IntoElement, SharedString};
use quiver_state::i18n::en::appearance as keys;
use quiver_state::i18n::Key;
use quiver_state::shell::SidebarSide;
use quiver_state::theme::ThemeMode;
use quiver_ui::{ActiveQuiver, Chip, PickerEvent, PickerWords, ThemePicker};

use super::rows::{row, section};
use crate::model::{save_theme, AppModel};
use crate::views::settings::SettingsView;

const CHOICE_GAP: f32 = 6.0;
const EDITOR_GAP: f32 = 10.0;
const THEMES: [(ThemeMode, &str, Key); 2] = [
    (ThemeMode::Auto, "settings.theme.auto", keys::AUTO),
    (ThemeMode::Manual, "settings.theme.manual", keys::MANUAL),
];
const SIDES: [(SidebarSide, &str, Key); 2] = [
    (SidebarSide::Left, "settings.side.left", keys::LEFT),
    (SidebarSide::Right, "settings.side.right", keys::RIGHT),
];

pub fn appearance(
    view: &mut SettingsView,
    cx: &mut Context<SettingsView>,
) -> impl IntoElement {
    let palette = cx.quiver().palette;
    let app = view.app.read(cx);
    let titles = [keys::THEME_TITLE, keys::LAYOUT_TITLE];
    let [theme_title, layout_title] = titles.map(|key| app.t(key));
    let side = row(
        &palette,
        "settings.sidebar",
        app.t(keys::SIDEBAR_SIDE),
        Some(app.t(keys::SIDEBAR_SIDE_DESCRIPTION).into()),
        vec![choices(
            SIDES,
            app.shell.sidebar_side,
            view,
            AppModel::put_sidebar_on,
            cx,
        )],
    );
    div()
        .flex()
        .flex_col()
        .child(section(&palette, theme_title, theme_rows(view, cx)))
        .child(section(&palette, layout_title, vec![side]))
}

fn theme_rows(
    view: &mut SettingsView,
    cx: &mut Context<SettingsView>,
) -> Vec<AnyElement> {
    let palette = cx.quiver().palette;
    let app = view.app.read(cx);
    let mode = app.theme.choice.mode;
    let color_theme = row(
        &palette,
        "settings.theme",
        app.t(keys::COLOR_THEME),
        None,
        vec![choices(THEMES, mode, view, set_mode, cx)],
    );
    if mode == ThemeMode::Auto {
        return vec![color_theme];
    }
    let editor = div().mt(px(EDITOR_GAP)).child(picker(view, cx));
    vec![color_theme, editor.into_any_element()]
}

fn choices<T: Copy + PartialEq + 'static>(
    offered: [(T, &'static str, Key); 2],
    chosen: T,
    view: &SettingsView,
    pick: fn(&mut AppModel, T, &mut Context<AppModel>),
    cx: &App,
) -> AnyElement {
    let chips = offered.map(|(value, id, label)| {
        let app = view.app.clone();
        Chip::new(id, app.read(cx).t(label))
            .selected(value == chosen)
            .on_click(move |_, _, cx| choose(&app, pick, value, cx))
    });
    div()
        .flex()
        .gap(px(CHOICE_GAP))
        .children(chips)
        .into_any_element()
}

fn choose<T>(
    app: &Entity<AppModel>,
    pick: fn(&mut AppModel, T, &mut Context<AppModel>),
    value: T,
    cx: &mut App,
) {
    app.update(cx, |app, cx| pick(app, value, cx));
}

fn set_mode(
    app: &mut AppModel,
    mode: ThemeMode,
    cx: &mut Context<AppModel>,
) {
    app.theme.choice.mode = mode;
    save_theme(app.services.key_value.as_ref(), &app.theme.choice);
    cx.notify();
}

fn picker(
    view: &mut SettingsView,
    cx: &mut Context<SettingsView>,
) -> Entity<ThemePicker> {
    if let Some(picker) = &view.picker {
        return picker.clone();
    }
    let app = view.app.read(cx);
    let (look, words) = (app.theme.choice.manual.look.clone(), words(app));
    let backing = cx.quiver().backing;
    let picker = cx.new(|cx| ThemePicker::new(look, backing, words, cx));
    let app = view.app.clone();
    cx.subscribe(&picker, move |_, _, event, cx| {
        choose(&app, hear, event.clone(), cx);
    })
    .detach();
    view.picker = Some(picker.clone());
    picker
}

fn hear(
    app: &mut AppModel,
    event: PickerEvent,
    cx: &mut Context<AppModel>,
) {
    cx.notify();
    let manual = &mut app.theme.choice.manual;
    match event {
        PickerEvent::Previewed(look) => {
            manual.look = look;
            return;
        }
        PickerEvent::Changed(look) => manual.look = look,
        PickerEvent::Scheme(mode) => manual.scheme = mode.into(),
    }
    save_theme(app.services.key_value.as_ref(), &app.theme.choice);
}

fn words(app: &AppModel) -> PickerWords {
    let t = |key| SharedString::from(app.t(key));
    PickerWords {
        presets: t(keys::PRESETS),
        strength: t(keys::STRENGTH),
        texture: t(keys::TEXTURE),
        follow_system: t(keys::FOLLOW_SYSTEM),
        light: t(keys::LIGHT),
        dark: t(keys::DARK),
        add_color: t(keys::ADD_COLOR),
        remove_color: t(keys::REMOVE_COLOR),
        change_harmony: t(keys::CHANGE_HARMONY),
        previous_presets: t(keys::PREVIOUS_PRESETS),
        more_presets: t(keys::MORE_PRESETS),
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, TestAppContext, VisualTestContext};
    use quiver_state::settings::SettingsTab;
    use quiver_state::theme::{ManualTheme, Scheme, ThemeChoice};
    use quiver_theme::gradient::{pages, Backing, SpaceTheme};
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::demo::testing::demo_app;
    use crate::model::Route;

    fn open(
        cx: &mut TestAppContext
    ) -> (
        Entity<AppModel>,
        Entity<SettingsView>,
        &mut VisualTestContext,
    ) {
        let app = demo_app(cx);
        cx.update(|cx| {
            let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
            quiver_ui::install(cx, Mode::Light, Backing::Opaque, &tokens);
        });
        let tab = SettingsTab::Appearance;
        app.update(cx, |app, cx| app.navigate(Route::Settings { tab }, cx));
        let model = app.clone();
        let (view, cx) = cx.add_window_view(|_, cx| SettingsView::new(model, cx));
        (app, view, cx)
    }

    fn saved(
        app: &Entity<AppModel>,
        cx: &mut VisualTestContext,
    ) -> ThemeChoice {
        app.read_with(cx, |app, _| {
            ThemeChoice::load(app.services.key_value.as_ref())
        })
    }

    fn press(
        selector: &'static str,
        cx: &mut VisualTestContext,
    ) {
        let at = cx.debug_bounds(selector).expect(selector).center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    }

    #[gpui::test]
    fn the_editor_shows_in_manual_and_what_it_makes_is_kept(cx: &mut TestAppContext) {
        let (app, view, cx) = open(cx);
        let mode = app.read_with(cx, |app, _| app.theme.choice.mode);
        assert_eq!(mode, ThemeMode::Auto);
        let has_editor =
            |cx: &VisualTestContext| view.read_with(cx, |view, _| view.picker.is_some());
        assert!(!has_editor(cx), "drawn in Auto");
        press("settings.theme.manual", cx);
        assert!(has_editor(cx), "not drawn in Manual");
        press("theme-swatch-0-0", cx);
        press("theme-scheme-dark", cx);
        let mut look = SpaceTheme::default();
        look.field_mut().apply(&pages()[0][0]);
        let wanted = ThemeChoice {
            mode: ThemeMode::Manual,
            manual: ManualTheme {
                look,
                scheme: Scheme::Dark,
            },
        };
        assert_eq!(saved(&app, cx), wanted);
        press("settings.theme.auto", cx);
        assert_eq!(saved(&app, cx).manual, wanted.manual, "kept while Auto");
    }

    #[gpui::test]
    fn the_side_picked_moves_the_sidebar(cx: &mut TestAppContext) {
        let (app, _, cx) = open(cx);
        press("settings.side.right", cx);
        let side = app.read_with(cx, |app, _| app.shell.sidebar_side);
        assert_eq!(side, SidebarSide::Right);
    }
}
