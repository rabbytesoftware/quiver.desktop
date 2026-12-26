use super::notice::notice;
use super::{Hero, MetaRow, PageInput, PageNotice, Requirement, SideCard};
use crate::arrow_details::banner::{action_row, ActionRow};
use crate::downloads::named_among;
use crate::extensions::{extensions_section, ExtensionsSection};
use crate::i18n::Translator;

#[derive(Debug, Clone, PartialEq)]
pub struct ArrowPage {
    pub hero: Hero,
    pub row: ActionRow,
    pub notice: Option<PageNotice>,
    pub meta: MetaRow,
    pub extensions: ExtensionsSection,
    pub readme: Option<String>,
    pub requirements: Vec<Requirement>,
    pub side: SideCard,
}

impl ArrowPage {
    pub fn of(
        input: &PageInput<'_>,
        tr: &Translator,
    ) -> Self {
        let detail = input.detail;
        let readme = detail.readme.clone();
        let mut side = SideCard::of(detail, input.platform);
        let requirements = match detail.state.is_installed() {
            true => Vec::new(),
            false => std::mem::take(&mut side.requirements),
        };
        Self {
            hero: Hero::of(detail),
            row: action_row(
                detail,
                input.downloads,
                input.platform,
                named_among(input.entries),
                tr,
            ),
            notice: notice(input, tr),
            meta: MetaRow::of(input),
            extensions: extensions_section(detail, input.entries),
            readme: readme.filter(|text| !text.trim().is_empty()),
            requirements,
            side,
        }
    }
}
