use gpui::prelude::*;
use gpui::{div, px, relative, App, Div, ElementId, Window};

use crate::buttons::button::Button;
use crate::buttons::icon_button::IconButton;
use crate::loading::skeleton::Skeleton;
use crate::tiles::large::card_words::{acting, CardWords, TITLE_ICON};
use crate::tiles::large::large_card::{
    DESCRIPTION_LINE, DESCRIPTION_LINES, SOURCE, SOURCE_LINE, TITLE_LINE,
};
use crate::tiles::large::large_card_fit::LargeCardFit;

const SOURCE_SHARE: f32 = 0.5;
const NAME_SHARE: f32 = 0.6;
const LINE_SHARES: [f32; DESCRIPTION_LINES] = [0.7, 1.0];

#[derive(IntoElement)]
pub struct LargePlaceholder {
    id: ElementId,
    fit: LargeCardFit,
    lines: usize,
    has_icon: bool,
    actions: Vec<f32>,
    has_details: bool,
}

impl LargePlaceholder {
    pub fn new(
        id: impl Into<ElementId>,
        fit: LargeCardFit,
    ) -> Self {
        Self {
            id: id.into(),
            fit,
            lines: 1,
            has_icon: false,
            actions: vec![Button::BANNER_WIDTH],
            has_details: false,
        }
    }

    pub fn two_lines(mut self) -> Self {
        self.lines = DESCRIPTION_LINES;
        self
    }

    pub fn icon(mut self) -> Self {
        self.has_icon = true;
        self
    }

    pub fn joined_action(mut self) -> Self {
        self.actions = vec![Button::BANNER_WIDTH + IconButton::BANNER_WIDTH];
        self
    }

    pub fn icon_action(mut self) -> Self {
        self.actions.push(IconButton::BANNER_WIDTH);
        self
    }

    pub fn details(mut self) -> Self {
        self.has_details = true;
        self
    }

    fn words(&self) -> Div {
        let (id, fit) = (self.id.clone(), self.fit);
        let height = fit.control_height;
        let actions = self.actions.iter();
        let actions = actions.map(|width| block(*width, height).into_any_element());
        let details = self
            .has_details
            .then(|| block(height, height).round(height).into_any_element());
        let lines = LINE_SHARES.into_iter().take(self.lines).rev();
        let lines = lines.map(|share| line(share, fit.description, DESCRIPTION_LINE));
        let icon = self.has_icon.then(|| {
            let side = TITLE_ICON * fit.title;
            block(side, side).into_any_element()
        });
        let words = CardWords {
            source: line(SOURCE_SHARE, SOURCE, SOURCE_LINE / SOURCE).into_any_element(),
            icon,
            name: line(NAME_SHARE, TITLE_LINE * fit.title, 1.0).into_any_element(),
            description: div().children(lines).into_any_element(),
            notes: None,
            acting: acting(&id, actions.collect(), details, fit.gap).into_any_element(),
            id,
        };
        words.laid_out(fit)
    }
}

fn block(
    width: f32,
    height: f32,
) -> Skeleton {
    Skeleton::new(px(width), px(height))
}

fn line(
    share: f32,
    size: f32,
    line: f32,
) -> Div {
    let bar = Skeleton::new(relative(share), px(size));
    div().flex().items_center().h(px(line * size)).child(bar)
}

impl RenderOnce for LargePlaceholder {
    fn render(
        self,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let (fit, words) = (self.fit, self.words());
        let (selector, banner) = (self.id.to_string(), format!("{}.banner", self.id));
        let art = block(fit.banner_width, fit.banner_height())
            .square()
            .debug_selector(move || banner);
        let card = div().debug_selector(move || selector).flex().w_full();
        if fit.is_stacked {
            return card.flex_col().child(art).child(words);
        }
        card.child(words)
            .child(div().flex().flex_none().items_center().child(art))
    }
}
