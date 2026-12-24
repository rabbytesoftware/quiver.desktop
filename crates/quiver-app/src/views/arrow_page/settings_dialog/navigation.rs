use gpui::prelude::*;
use gpui::{div, px, Context, Div, FontWeight, SharedString, Stateful};
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::domain::ArrowDetail;
use quiver_state::i18n::Translator;
use quiver_theme::Radius;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Icon, IconName, Palette};

use super::{SettingsDialog, SETTINGS};

const WIDTH: f32 = 200.0;
const PADDING_X: f32 = 8.0;
const PADDING_Y: f32 = 10.0;
const ROW_GAP: f32 = 2.0;
const ROW_HEIGHT: f32 = 36.0;
const ROW_PADDING: f32 = 8.0;
const ICON_GAP: f32 = 8.0;
const ICON: f32 = 16.0;
const TEXT: f32 = 14.0;

fn icon_of(section: SettingsSection) -> IconName {
    match section {
        SettingsSection::General => IconName::Info,
        SettingsSection::Variables => IconName::Gear,
        SettingsSection::Version => IconName::Layers,
        SettingsSection::Extensions => IconName::PuzzlePiece,
        SettingsSection::Dependencies => IconName::ShareNetwork,
    }
}

impl SettingsDialog {
    fn nav_row(
        &self,
        section: SettingsSection,
        title: String,
        is_shown: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = SharedString::from(format!("{SETTINGS}.{}", section.id()));
        let (icon_color, state) = match is_shown {
            true => (palette.foreground, "selected"),
            false => (palette.muted_foreground, ""),
        };
        let hover = match is_shown {
            true => palette.soft_strong,
            false => palette.soft,
        };
        let selector = id.to_string();
        div()
            .id(id.clone())
            .debug_selector(move || selector)
            .relative()
            .flex()
            .items_center()
            .gap(px(ICON_GAP))
            .h(px(ROW_HEIGHT))
            .px(px(ROW_PADDING))
            .rounded(px(Radius::CONTROL))
            .text_size(px(TEXT))
            .cursor_pointer()
            .when(is_shown, |row| {
                row.bg(palette.soft_strong)
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .hover(move |style| style.bg(hover))
            .child(Icon::new(icon_of(section)).size(ICON).color(icon_color))
            .child(title.clone())
            .child(probe(id, Kind::Tab, title, true, state))
            .on_click(cx.listener(move |dialog, _, _, cx| dialog.turn_to(section, cx)))
    }

    pub(super) fn navigation(
        &self,
        detail: &ArrowDetail,
        sections: &[SettingsSection],
        shown: SettingsSection,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows: Vec<Stateful<Div>> = sections
            .iter()
            .map(|section| {
                let title = section.title(&detail.accepts, tr);
                self.nav_row(*section, title, *section == shown, palette, cx)
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(ROW_GAP))
            .w(px(WIDTH))
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .children(rows)
    }
}
