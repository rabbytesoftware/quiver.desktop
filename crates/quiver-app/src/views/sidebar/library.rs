use gpui::{Context, ScrollHandle};
use quiver_state::arrow_details::reading::identity_of;
use quiver_state::sidebar::{HostLists, ListState, SidebarList};

use crate::model::AppModel;

#[derive(Default)]
pub(super) struct Library {
    pub list: SidebarList,
    pub scroll: ScrollHandle,
    pub open_arrow: Option<String>,
    pub is_still: bool,
    host: String,
    shows_own_arrows: bool,
}

impl Library {
    pub(super) fn of(
        host: &str,
        app: &AppModel,
    ) -> Self {
        let mut library = Self {
            host: host.to_owned(),
            ..Self::default()
        };
        library.read(app);
        library
    }

    pub(super) fn host(&self) -> &str {
        &self.host
    }

    pub(super) fn state(&self) -> ListState {
        match self.is_still {
            true => ListState::Still,
            false => ListState::InUse,
        }
    }

    pub(super) fn read(
        &mut self,
        app: &AppModel,
    ) {
        let services = &app.services;
        let lists = HostLists {
            library: &services.library,
            arrows: &services.arrows,
            cache: &services.cache,
            status: services.status.status(),
            show_self_components: app.show_self_components,
        };
        self.shows_own_arrows = app.show_self_components;
        self.is_still = !services.library.is_of(&self.host);
        self.list = lists.list_of(&self.host);
        self.follow_jobs(app);
        self.follow_page(app);
    }

    fn follow_jobs(
        &mut self,
        app: &AppModel,
    ) {
        if self.is_still {
            return;
        }
        let (downloads, list) = (&app.services.downloads, &mut self.list);
        downloads.read(&self.host, |downloads| list.follow_jobs(downloads));
    }

    pub(super) fn follow_page(
        &mut self,
        app: &AppModel,
    ) {
        let arrows = &app.services.arrows;
        let page = app.route().arrow_namespace();
        let shown = page.map(|arrow| identity_of(arrows, arrow));
        self.open_arrow = shown.filter(|arrow| arrows.entry(arrow).is_some());
    }

    pub(super) fn is_out_of_date(
        &self,
        app: &AppModel,
    ) -> bool {
        self.shows_own_arrows != app.show_self_components
    }
}

impl super::Sidebar {
    pub(super) fn read_library(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.land_what_came(cx);
        self.library.read(self.app.read(cx));
        self.follow_new_rows(cx);
        cx.notify();
    }

    pub(super) fn follow_jobs(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.library.follow_jobs(self.app.read(cx));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext, VisualTestContext};
    use quiver_state::domain::{DownloadJob, DownloadQueue, DownloadStage, LOCAL_CONNECTION_ID};
    use quiver_state::downloads::CardStage;
    use quiver_state::library::merging::{CatalogUpdate, LibraryRead, ReplacedRow};
    use quiver_state::library::placement::{Dragged, Landing};
    use quiver_state::sidebar::SidebarRow;

    use super::super::testing::{open, record, tree_of, FOLDER};
    use super::super::Sidebar;
    use super::*;
    use crate::model::Route;

    const FIRST: &str = "github.com/acme/first@stable";
    const STABLE: &str = "github.com/acme/game@stable";
    const NIGHTLY: &str = "github.com/acme/game@nightly";
    const LAST: &str = "github.com/acme/last@stable";

    fn hold(
        app: &AppModel,
        names: [&str; 3],
        replaced: &[ReplacedRow],
    ) {
        let services = &app.services;
        services
            .arrows
            .set_catalog(&names.map(|name| record(name, name)));
        let (status, arrows) = services.arrows.with_status();
        services.library.follow(&CatalogUpdate {
            host: LOCAL_CONNECTION_ID,
            status,
            arrows: &arrows,
            replaced,
            read: LibraryRead::Complete(&[]),
        });
    }

    fn in_the_folder(
        app: &Entity<AppModel>,
        cx: &VisualTestContext,
    ) -> Vec<String> {
        let tree = tree_of(app, cx);
        let folder = tree.folders().find(|folder| folder.id == FOLDER);
        folder.unwrap().arrows.clone()
    }

    #[gpui::test]
    async fn an_open_arrow_that_is_switched_keeps_its_mark_its_place_and_the_console(
        cx: &mut TestAppContext
    ) {
        let (app, sidebar, cx) = open(cx).await;
        app.update(cx, |app, cx| {
            hold(app, [FIRST, STABLE, LAST], &[]);
            app.services.library.edit(|tree| {
                for name in [FIRST, STABLE, LAST] {
                    tree.drop_at(&Dragged::Arrow(name.into()), &Landing::Into(FOLDER.into()));
                }
            });
            app.navigate(Route::arrow(STABLE), cx);
            app.set_console_open(true, cx);
        });
        cx.run_until_parked();
        let marked = |cx: &VisualTestContext| {
            sidebar.read_with(cx, |sidebar, _| sidebar.library.open_arrow.clone())
        };
        assert_eq!(marked(cx).as_deref(), Some(STABLE));
        assert_eq!(in_the_folder(&app, cx), [FIRST, STABLE, LAST]);

        app.read_with(cx, |app, _| {
            app.services.arrows.follow_replacement(STABLE, NIGHTLY);
            let replaced = ReplacedRow {
                before: STABLE.into(),
                now: NIGHTLY.into(),
            };
            hold(app, [FIRST, NIGHTLY, LAST], &[replaced]);
        });
        cx.run_until_parked();
        assert_eq!(marked(cx).as_deref(), Some(NIGHTLY));
        assert_eq!(in_the_folder(&app, cx), [FIRST, NIGHTLY, LAST]);
        assert!(app.read_with(cx, |app, _| app.console_open));
    }

    fn stage(row: &SidebarRow) -> Option<CardStage> {
        match row {
            SidebarRow::Arrow(arrow) => arrow.job.as_ref().map(|job| job.card.stage),
            SidebarRow::Folder(_) => None,
        }
    }

    fn stages(
        sidebar: &Entity<Sidebar>,
        cx: &VisualTestContext,
    ) -> Vec<Option<CardStage>> {
        sidebar.read_with(cx, |sidebar, _| {
            sidebar.library.list.rows.iter().map(stage).collect()
        })
    }

    #[gpui::test]
    async fn a_row_follows_its_job_through_a_new_list_until_it_ends(cx: &mut TestAppContext) {
        let (app, sidebar, cx) = open(cx).await;
        app.read_with(cx, |app, _| {
            app.services.library.edit(|tree| tree.nodes.clear());
            hold(app, [FIRST, STABLE, LAST], &[]);
        });
        let hear = |jobs: Vec<DownloadJob>, cx: &mut VisualTestContext| {
            app.read_with(cx, |app, _| {
                let queue = DownloadQueue {
                    jobs,
                    paused: false,
                };
                app.services.downloads.set_queue(LOCAL_CONNECTION_ID, queue);
            });
            cx.run_until_parked();
        };
        let job = DownloadJob {
            id: "job".into(),
            namespace: STABLE.into(),
            stage: DownloadStage::Downloading,
            ..DownloadJob::default()
        };
        hear(vec![job], cx);
        let mut loading = stages(&sidebar, cx);
        app.read_with(cx, |app, _| hold(app, [FIRST, STABLE, LAST], &[]));
        cx.run_until_parked();
        assert_eq!(stages(&sidebar, cx), loading);
        loading.retain(Option::is_some);
        assert_eq!(loading, [Some(CardStage::Downloading)]);
        hear(Vec::new(), cx);
        assert_eq!(stages(&sidebar, cx), [None, None, None]);
    }
}
