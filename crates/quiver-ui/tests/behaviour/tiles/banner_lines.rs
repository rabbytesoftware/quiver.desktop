use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, TestAppContext, Window};
use quiver_ui::{ArrowIcon, LargeCard, LargeCardFit, LargePlaceholder, Tag, TileArt};

use crate::open;

const ONE_LINE: &str = "short";
const TWO_LINES: &str = "github.com/someone-with-a-name/and-a-repository-of-theirs/doom@stable";
const NEAR: f32 = 1.0;

#[derive(Clone, Copy)]
struct Shown {
    name: &'static str,
    width: f32,
    fit: fn(f32) -> LargeCardFit,
    address: &'static str,
    description: &'static str,
    has_note: bool,
    has_icon: bool,
    is_awaited: bool,
}

const PAGE: Shown = Shown {
    name: "DOOM",
    width: 1002.0,
    fit: LargeCardFit::page,
    address: TWO_LINES,
    description:
        "Two lines of words that say what this arrow is, long enough to need the second one.",
    has_note: false,
    has_icon: false,
    is_awaited: false,
};

impl Shown {
    fn awaited(
        &self,
        fit: LargeCardFit,
    ) -> LargePlaceholder {
        let awaited = LargePlaceholder::new("card", fit);
        match self.has_icon {
            true => awaited.icon(),
            false => awaited.two_lines(),
        }
    }
}

impl Render for Shown {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let fit = (self.fit)(self.width);
        if self.is_awaited {
            return div().w(px(self.width)).child(self.awaited(fit));
        }
        let art = TileArt::new(self.name, "id", "D", 20.0);
        let button = div()
            .debug_selector(|| "button".into())
            .w(px(180.0))
            .h(px(fit.control_height));
        let card = LargeCard::new("card", fit, art, None)
            .source(self.address)
            .description(self.description)
            .child(button);
        let card = match self.has_note {
            true => card.note(note()),
            false => card,
        };
        let card = match self.has_icon {
            true => card.icon(ArrowIcon::new("D", 20.0)),
            false => card,
        };
        div().w(px(self.width)).child(card)
    }
}

fn note() -> AnyElement {
    div()
        .debug_selector(|| "note".into())
        .child(Tag::new("1 unresolved"))
        .into_any_element()
}

fn assert_places(
    shown: Shown,
    expected: &[(&'static str, f32, f32)],
    cx: &mut TestAppContext,
) {
    let (_, cx) = open(cx, move |_, _| shown);
    let places: Vec<(&str, f32, f32)> = expected
        .iter()
        .map(|(part, ..)| {
            let bounds = cx.debug_bounds(part).expect(part);
            (*part, bounds.top().into(), bounds.size.height.into())
        })
        .collect();
    let is_near = places.iter().zip(expected).all(|(found, wanted)| {
        (found.1 - wanted.1).abs() < NEAR && (found.2 - wanted.2).abs() < NEAR
    });
    assert!(is_near, "at {}: {places:?} for {expected:?}", shown.width);
}

#[gpui::test]
fn every_line_of_a_banner_stands_where_it_is_designed(cx: &mut TestAppContext) {
    let collection = Shown {
        address: ONE_LINE,
        description: ONE_LINE,
        has_note: true,
        ..PAGE
    };
    let download = Shown {
        fit: LargeCardFit::download,
        description: ONE_LINE,
        has_icon: true,
        ..PAGE
    };
    let at = |width, address| Shown {
        width,
        address,
        ..PAGE
    };
    let stacked = Shown {
        width: 618.0,
        address: ONE_LINE,
        description: ONE_LINE,
        ..PAGE
    };
    for (shown, expected) in [
        (stacked, vec![("card", 0.0, 484.9)]),
        (
            PAGE,
            vec![
                ("card", 0.0, 280.5),
                ("card.source", 26.0, 30.8),
                ("card.name", 72.9, 38.1),
                ("card.description", 121.4, 42.05),
                ("button", 194.0, 44.0),
            ],
        ),
        (
            collection,
            vec![
                ("card", 0.0, 280.5),
                ("card.source", 26.0, 15.4),
                ("card.name", 58.6, 38.1),
                ("card.description", 107.2, 21.025),
                ("note", 140.2, 20.0),
                ("button", 192.8, 44.0),
            ],
        ),
        (
            download,
            vec![
                ("card", 0.0, 280.5),
                ("card.name", 80.7, 30.46),
                ("card.description", 120.8, 21.025),
                ("button", 188.2, 44.0),
            ],
        ),
        (
            at(898.0, TWO_LINES),
            vec![
                ("card", 0.0, 251.4),
                ("card.source", 12.0, 30.8),
                ("button", 181.8, 34.0),
            ],
        ),
        (at(600.0, ONE_LINE), vec![("card", 0.0, 496.1)]),
        (at(760.0, ONE_LINE), vec![("card", 0.0, 594.2)]),
    ] {
        assert_places(shown, &expected, cx);
    }
}

#[gpui::test]
fn an_address_breaks_after_a_slash_and_nowhere_else(cx: &mut TestAppContext) {
    const LINE: f32 = 15.4;
    for (address, lines) in [
        ("a/b", 1.0),
        (TWO_LINES, 2.0),
        ("github.com/someone/a-name-which-alone-is-longer-than-the-line-of-this-banner-and-so-has-to-be-cut-inside", 3.0),
    ] {
        let shown = Shown { address, ..PAGE };
        assert_places(shown, &[("card.source", 26.0, lines * LINE)], cx);
    }
}

#[gpui::test]
fn a_title_takes_the_room_there_is_and_pushes_down_what_follows(cx: &mut TestAppContext) {
    let widths = (0..60).map(|step| 898.0 + 1.7 * step as f32);
    for (name, width) in ["Try Download 2", "Try a Download with a Much Longer Name"]
        .into_iter()
        .flat_map(|name| widths.clone().map(move |width| (name, width)))
    {
        let shown = Shown {
            name,
            width,
            fit: LargeCardFit::download,
            has_icon: true,
            ..PAGE
        };
        let (_, window) = open(cx, move |_, _| shown);
        let mut bounds = |part| window.debug_bounds(part).unwrap();
        let [title, line, words] =
            ["card.name", "card.description", "card.actions"].map(&mut bounds);
        assert!(line.top() >= title.bottom(), "{name} at {width}");
        assert!(
            (title.right() - words.right()).abs() < px(NEAR),
            "{name} at {width}"
        );
    }
}

#[gpui::test]
fn a_title_never_breaks_inside_a_word_at_any_width(cx: &mut TestAppContext) {
    let fits: [fn(f32) -> LargeCardFit; 2] = [LargeCardFit::page, LargeCardFit::download];
    let widths = (0..96).map(|step| 330.0 + 8.7 * step as f32);
    let names = [
        ("Caddy", 1.0),
        ("Unforeseeableconsequences-of-one-word", 1.0),
    ];
    for (width, fit) in widths.flat_map(|width| fits.map(|fit| (width, fit))) {
        for (name, rows) in names {
            let shown = Shown {
                name,
                width,
                fit,
                has_icon: true,
                ..PAGE
            };
            let (_, window) = open(cx, move |_, _| shown);
            let mut bounds = |part| window.debug_bounds(part).unwrap();
            let [title, line, card] = ["card.name", "card.description", "card"].map(&mut bounds);
            let row = 0.95 * fit(width).title;
            let height = f32::from(title.size.height);
            assert!((height - rows * row).abs() < NEAR, "{name} at {width}");
            assert!(line.top() >= title.bottom(), "{name} at {width}");
            assert!(title.right() <= card.right(), "{name} at {width}");
        }
    }
}

#[gpui::test]
fn what_stands_in_for_a_banner_stands_where_its_words_come(cx: &mut TestAppContext) {
    let page = Shown {
        address: ONE_LINE,
        ..PAGE
    };
    let download = Shown {
        fit: LargeCardFit::download,
        description: ONE_LINE,
        has_icon: true,
        ..page
    };
    let parts = [
        "card",
        "card.source",
        "card.name",
        "card.description",
        "card.actions",
        "card.banner",
    ];
    for shown in [page, download] {
        for width in [330.0, 618.0, 760.0, 898.0, 1002.0, 1152.0] {
            let shown = Shown { width, ..shown };
            let awaited = Shown {
                is_awaited: true,
                ..shown
            };
            let (_, window) = open(cx, move |_, _| awaited);
            let awaited = parts.map(|part| window.debug_bounds(part).unwrap());
            let (_, window) = open(cx, move |_, _| shown);
            let come = parts.map(|part| window.debug_bounds(part).unwrap());
            assert_eq!(awaited, come, "at {width}");
        }
    }
}
