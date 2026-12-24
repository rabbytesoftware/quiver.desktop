use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Div, SharedString};
use quiver_state::collections::collection_cards;
use quiver_state::home::HomeSection;
use quiver_state::i18n::en::design;
use quiver_state::tile::TileInput;
use quiver_ui::SectionHeader;

use crate::model::Route;
use crate::views::grid_page::{placeholders, tag_chips};
use crate::views::home::{HomeView, SCREEN};
use crate::views::tiles::Cards;

const ABOVE: f32 = 40.0;
const CHIPS_CLOSER: f32 = -4.0;
const CHIPS_BELOW: f32 = 18.0;
const PLACEHOLDERS: usize = 6;

pub(super) fn shelf(
    view: &HomeView,
    section: HomeSection,
    cx: &Context<HomeView>,
) -> Div {
    let chips = (section == HomeSection::Popular).then(|| chips(view, cx));
    div()
        .mt(px(ABOVE))
        .child(header(view, section, cx))
        .children(chips)
        .child(cards(view, section, cx))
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
    let Some(label) = view.model.link_text(section, &app.translator) else {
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
    cx: &Context<HomeView>,
) -> Div {
    let all = view.app.read(cx).t(design::POPULAR_ALL);
    let (shown, chosen) = (cx.entity(), view.category.as_deref());
    let tags = &view.model.popular.categories;
    tag_chips(SCREEN, all, tags, chosen, move |tag, cx| {
        shown.update(cx, |view, cx| view.choose(tag, cx));
    })
    .mt(px(CHIPS_CLOSER))
    .mb(px(CHIPS_BELOW))
}

fn cards(
    view: &HomeView,
    section: HomeSection,
    cx: &Context<HomeView>,
) -> AnyElement {
    let columns = section.columns();
    if section == HomeSection::Skeleton {
        return placeholders(SCREEN, PLACEHOLDERS, columns).into_any_element();
    }
    let cards = cards_of(view, section, cx);
    let shelf = Cards {
        screen: name(section),
        count: cards.len(),
        columns,
        has_heading: false,
    };
    shelf
        .grid(&view.app, move |index| cards[index].clone())
        .into_any_element()
}

fn cards_of(
    view: &HomeView,
    section: HomeSection,
    cx: &Context<HomeView>,
) -> Vec<TileInput> {
    let model = &view.model;
    match section {
        HomeSection::Continue => {
            let recents = model.recents.iter();
            recents.map(TileInput::from_arrow_entry).collect()
        }
        HomeSection::Library => {
            let library = model.library_preview.iter();
            library.map(TileInput::from_arrow_entry).collect()
        }
        HomeSection::Popular => {
            let listed = model.popular.preview.iter();
            listed.map(TileInput::from_listed).collect()
        }
        HomeSection::Collections => {
            collection_cards(&model.collections, &view.app.read(cx).translator)
        }
        HomeSection::Skeleton => Vec::new(),
    }
}
