use gpui::{Context, Hsla};
use quiver_state::arrow_details::page::{NoticeAction, NoticeSource, PageNotice};
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_ui::BannerNotice;

use crate::views::arrow_page::ArrowPageView;
use crate::views::downloads::close_failed_job;

const NOTICE: &str = "arrow.notice";

pub(super) fn notice(
    view: &ArrowPageView,
    notice: &PageNotice,
    size: f32,
    ink: Hsla,
    cx: &mut Context<ArrowPageView>,
) -> BannerNotice {
    let tr = view.app.read(cx).translator;
    let mut shown =
        BannerNotice::new(NOTICE, notice.short.clone(), size, ink).whole(notice.line.clone());
    if let Some(action) = &notice.action {
        let (label, action) = (action.label(&tr), action.clone());
        shown = shown.action(
            label,
            cx.listener(move |view, _, _, cx| view.answer(action.clone(), cx)),
        );
    }
    if !notice.can_be_closed() {
        return shown;
    }
    let source = notice.source.clone();
    shown.on_close(
        tr.t(text::CLOSE),
        cx.listener(move |view, _, _, cx| view.close_notice(&source, cx)),
    )
}

impl ArrowPageView {
    fn answer(
        &mut self,
        action: NoticeAction,
        cx: &mut Context<Self>,
    ) {
        match action {
            NoticeAction::Anyway { action, arrow } => self.act_anyway(action, &arrow, cx),
            NoticeAction::Configure => {
                self.open_settings(SettingsSection::Variables, cx);
            }
        }
    }

    fn close_notice(
        &self,
        source: &NoticeSource,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let services = &self.app.read(cx).services;
        let (host, tries) = (services.host.id(), services.starts.tries());
        match source {
            NoticeSource::Try => tries.close(&host, &detail.namespace),
            NoticeSource::Run(run) => tries.close_run(&host, &detail.namespace, run),
            NoticeSource::Job { id, run } => {
                close_failed_job(self.app.read(cx), id);
                if let Some(run) = run {
                    tries.close_run(&host, &detail.namespace, run);
                }
            }
            NoticeSource::CoreAway | NoticeSource::LostTrack => {}
        }
    }
}
