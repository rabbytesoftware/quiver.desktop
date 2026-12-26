mod art;
mod dialog_header;
mod extensions;
mod hero;
mod icon;
mod inspect_dialog;
mod meta_row;
mod missing;
mod opening;
mod overview;
mod settings_dialog;
mod shown;
mod shown_arrow;
mod side_card;
pub(in crate::views) mod skeleton;
#[cfg(test)]
pub(crate) mod testing;
mod versions;

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Entity, IntoElement, Render, Subscription, Window};
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::arrow_details::reading::ReadFailure;
use quiver_state::domain::ArrowDetail;
use quiver_state::extensions::ExtensionsSection;
use quiver_ui::LargeCardFit;

use self::extensions::Extensions;
use self::hero::OpenPreview;
pub(crate) use self::icon::icon_of;
use self::overview::Readme;
use self::settings_dialog::SettingsDialog;
use self::shown_arrow::ShownArrow;
use crate::model::AppModel;
use crate::views::grid_page::{back_link, content_width, failed_read, page};

const SCREEN: &str = "arrow";
const COLUMNS: &str = "arrow.columns";
const HERO_ABOVE: f32 = 14.0;
const COLUMNS_ABOVE: f32 = 34.0;
const COLUMNS_GAP: f32 = 44.0;
const SIDE_WIDTH: f32 = 340.0;
const STACKED_UNTIL: f32 = 760.0;

pub struct ArrowPageView {
    app: Entity<AppModel>,
    arrow: Entity<ShownArrow>,
    extensions: Entity<Extensions>,
    preview: OpenPreview,
    readme: Readme,
    settings: Option<Entity<SettingsDialog>>,
    _following: [Subscription; 3],
}

impl ArrowPageView {
    pub fn new(
        app: Entity<AppModel>,
        namespace: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let shown = app.clone();
        let arrow = cx.new(|cx| ShownArrow::new(shown, namespace, cx));
        let banner = arrow.read(cx).banner().clone();
        let extensions = cx.new(|cx| Extensions::new(app.clone(), arrow.clone(), window, cx));
        let following = [
            cx.observe(&arrow, |view, _, cx| view.refresh(cx)),
            cx.observe(&app, |view, _, cx| view.open_the_asked_dialog(cx)),
            cx.observe(&banner, |_, _, cx| cx.notify()),
        ];
        let mut view = Self {
            app,
            arrow,
            extensions,
            preview: OpenPreview::new(cx.focus_handle()),
            readme: Readme::default(),
            settings: None,
            _following: following,
        };
        view.refresh(cx);
        view
    }

    fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let page = self.arrow.read(cx).page();
        let has_preview =
            page.is_some_and(|page| page.row.info.is_some() && page.row.block.is_none());
        self.readme
            .follow(page.and_then(|page| page.readme.as_deref()));
        if !has_preview {
            self.preview.close();
        }
        self.show_art(cx);
        self.open_the_asked_dialog(cx);
        cx.notify();
    }

    fn columns(
        &self,
        page: &ArrowPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let width = content_width(self.app.read(cx), window);
        let is_stacked = width <= STACKED_UNTIL;
        let overview = overview::overview(self, page, window, cx);
        let side = side_card::side_card(self, &page.side, cx);
        let row = div()
            .debug_selector(|| COLUMNS.into())
            .flex()
            .mt(px(COLUMNS_ABOVE))
            .gap(px(COLUMNS_GAP));
        if is_stacked {
            return row
                .flex_col()
                .children(overview.map(|overview| overview.w(px(width)).flex_none()))
                .children(side);
        }
        let side = side.map(|side| div().flex_none().w(px(SIDE_WIDTH)).child(side));
        row.items_start()
            .justify_end()
            .children(overview)
            .children(side)
    }

    fn found(
        &self,
        detail: &ArrowDetail,
        page: &ArrowPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let hero = hero::hero(self, detail, page, window, cx);
        let top = div()
            .mt(px(HERO_ABOVE))
            .child(hero)
            .child(meta_row::meta_row(self, &page.meta, cx));
        let columns = self.columns(page, window, cx);
        let extensions = self.extensions.clone();
        match page.extensions {
            ExtensionsSection::Nothing => top.child(columns),
            ExtensionsSection::Installed(_) => top.child(extensions).child(columns),
            ExtensionsSection::Search => top.child(columns).child(extensions),
        }
    }
}

impl ArrowPageView {
    fn unread(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let app = self.app.read(cx);
        let width = content_width(app, window);
        let hero = match app.opened_card() {
            Some(card) => hero::before_it_is_read(self, card, window, cx).into_any_element(),
            None => skeleton::hero(LargeCardFit::page(width), width).into_any_element(),
        };
        div()
            .child(div().mt(px(HERO_ABOVE)).child(hero))
            .child(skeleton::below_the_hero(width))
    }
}

impl Render for ArrowPageView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let arrow = self.arrow.read(cx);
        let (failure, key) = (arrow.failure(), arrow.key(cx));
        let shown = arrow.whole();
        let body = match (shown, failure) {
            (Some((detail, page)), _) => self.found(&detail, &page, window, cx),
            (None, Some(ReadFailure::NotFound)) => missing::missing(self, cx),
            (None, Some(ReadFailure::Refused)) => failed_read(SCREEN, key, &self.app, cx),
            (None, None) => self.unread(window, cx),
        };
        let can_leave = self.app.read(cx).first_launch.is_over();
        let back = can_leave.then(|| back_link(SCREEN, &self.app, cx));
        page(SCREEN, &self.app, div().children(back).child(body), cx)
    }
}

#[cfg(test)]
mod tests;
