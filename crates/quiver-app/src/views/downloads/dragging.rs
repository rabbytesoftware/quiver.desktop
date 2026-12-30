use gpui::{Context, DragMoveEvent};
use quiver_state::downloads::DropTarget;

use super::carried_job::CarriedJob;
use super::DownloadsView;

impl DownloadsView {
    pub(super) fn over_large_card(
        &mut self,
        event: &DragMoveEvent<CarriedJob>,
        cx: &mut Context<Self>,
    ) {
        if event.bounds.contains(&event.event.position) {
            return self.aim(Some(DropTarget::Now), cx);
        }
        if self.over == Some(DropTarget::Now) {
            self.aim(None, cx);
        }
    }

    pub(super) fn over_card(
        &mut self,
        job_id: &str,
        event: &DragMoveEvent<CarriedJob>,
        cx: &mut Context<Self>,
    ) {
        let at = event.event.position;
        let is_itself = event.drag(cx).id == job_id;
        if event.bounds.contains(&at) && !is_itself {
            let target = match at.x > event.bounds.center().x {
                true => DropTarget::After(job_id.into()),
                false => DropTarget::Before(job_id.into()),
            };
            return self.aim(Some(target), cx);
        }
        if self
            .over
            .as_ref()
            .is_some_and(|over| over.is_beside(job_id))
        {
            self.aim(None, cx);
        }
    }

    pub(super) fn drop_job(
        &mut self,
        dropped: &CarriedJob,
        cx: &mut Context<Self>,
    ) {
        let target = self.over.take();
        cx.notify();
        let host = self.app.read(cx).services.host.id();
        let Some(target) = target.filter(|_| dropped.arrow.host == host) else {
            return;
        };
        self.move_job(dropped.id.clone(), target, cx);
    }

    fn aim(
        &mut self,
        target: Option<DropTarget>,
        cx: &mut Context<Self>,
    ) {
        if self.over == target {
            return;
        }
        self.over = target;
        cx.notify();
    }
}
