use super::notice::{not_made_for, notice};
use super::{Hero, MetaRow, NoticeSource, PageInput, PageNotice, Requirement, SideCard};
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
    pub fn for_a_version_not_read(&self) -> Self {
        let notice = self.notice.clone();
        Self {
            row: ActionRow {
                is_unfit: false,
                ..self.row.clone()
            },
            notice: notice.filter(|notice| notice.source != NoticeSource::Unfit),
            ..self.clone()
        }
    }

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
        let row = action_row(
            detail,
            input.downloads,
            input.platform,
            named_among(input.entries),
            tr,
        );
        let unfit = row.is_unfit.then(|| not_made_for(input.platform, tr));
        Self {
            hero: Hero::of(detail),
            row,
            notice: notice(input, tr).or(unfit),
            meta: MetaRow::of(input),
            extensions: extensions_section(detail, input.entries),
            readme: readme.filter(|text| !text.trim().is_empty()),
            requirements,
            side,
        }
    }
}
