use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Div, SharedString, Window};
use quiver_state::collections::collection_badge_label;
use quiver_state::domain::ArrowEntry;
use quiver_state::home::{HomeModel, HomeSection};
use quiver_state::i18n::en::design;
use quiver_state::tile::TileInput;
use quiver_ui::{Chip, SectionHeader};

use crate::model::Route;
use crate::views::grid_page::{chip_row, skeleton};
use crate::views::home::{HomeView, SCREEN};
use crate::views::tiles::card_grid;

const ABOVE: f32 = 40.0;
const CHIPS_CLOSER: f32 = -4.0;
const CHIPS_BELOW: f32 = 18.0;
const PLACEHOLDERS: usize = 6;

pub(super) fn shelf(
    view: &HomeView,
    section: HomeSection,
    model: &HomeModel,
    window: &Window,
    cx: &mut Context<HomeView>,
) -> Div {
    let chips =
        (section == HomeSection::Popular).then(|| chips(view, &model.popular.categories, cx));
    div()
        .mt(px(ABOVE))
        .child(header(view, section, model, cx))
        .children(chips)
        .child(cards(view, section, model, window, cx))
}

fn name(section: HomeSection) -> &'static str {
    match section {
        HomeSection::Continue => "home.recents",
        HomeSection::Popular | HomeSection::Skeleton => "home.popular",
        HomeSection::Library => "home.library",
        HomeSection::Collections => "home.collections",
    }
}

fn header(
    view: &HomeView,
    section: HomeSection,
    model: &HomeModel,
    cx: &Context<HomeView>,
) -> SectionHeader {
    let app = view.app.read(cx);
    let id = name(section).replace('.', "-");
    let header = SectionHeader::new(SharedString::from(id), app.t(section.title()));
    let (to, link_id) = match section {
        HomeSection::Popular => (Route::Recommended, "home.popular.browse-all"),
        HomeSection::Library => (Route::Library, "home.library.view-all"),
        HomeSection::Collections => (Route::Collections, "home.collections.view-all"),
        HomeSection::Continue | HomeSection::Skeleton => return header,
    };
    let Some(label) = model.link_text(section, &app.translator) else {
        return header;
    };
    let app = view.app.clone();
    header.link(label, link_id, move |_, _, cx| {
        let to = to.clone();
        app.update(cx, |model, cx| model.navigate(to, cx));
    })
}

fn chips(
    view: &HomeView,
    categories: &[String],
    cx: &Context<HomeView>,
) -> Div {
    let chosen = view.category.as_deref();
    let all = view.app.read(cx).t(design::POPULAR_ALL);
    let first = Chip::new("home.chip.all", all)
        .selected(chosen.is_none())
        .on_click(cx.listener(|view, _, _, cx| view.choose(None, cx)));
    let tags = categories.iter().map(|tag| {
        let wanted = tag.clone();
        let id = SharedString::from(format!("home.chip.{tag}"));
        Chip::new(id, tag.clone())
            .selected(chosen == Some(tag.as_str()))
            .on_click(cx.listener(move |view, _, _, cx| view.choose(Some(wanted.clone()), cx)))
    });
    chip_row([first].into_iter().chain(tags))
        .mt(px(CHIPS_CLOSER))
        .mb(px(CHIPS_BELOW))
}

fn cards(
    view: &HomeView,
    section: HomeSection,
    model: &HomeModel,
    window: &Window,
    cx: &Context<HomeView>,
) -> AnyElement {
    let columns = section.columns();
    let cards: Vec<TileInput> = match section {
        HomeSection::Continue => entries(&model.recents),
        HomeSection::Library => entries(&model.library_preview),
        HomeSection::Popular => {
            let listed = model.popular.preview.iter();
            listed.map(TileInput::from_listed).collect()
        }
        HomeSection::Collections => {
            let translator = view.app.read(cx).translator;
            let badge = |count| collection_badge_label(&translator, count);
            let items = model.collections.iter();
            items
                .map(|item| TileInput::from_collection_item(item, badge(item.arrow_count)))
                .collect()
        }
        HomeSection::Skeleton => {
            return skeleton(SCREEN, PLACEHOLDERS, columns, &view.app, window, cx)
                .into_any_element();
        }
    };
    card_grid(name(section), cards, columns, &view.app, window, cx).into_any_element()
}

fn entries(arrows: &[ArrowEntry]) -> Vec<TileInput> {
    arrows.iter().map(TileInput::from_arrow_entry).collect()
}
