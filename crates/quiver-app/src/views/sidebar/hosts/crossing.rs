use gpui::Context;
use quiver_state::sidebar::{CrossingSlide, CrossingStage};
use quiver_ui::{HostPanes, SlideStage, SlideTowards};

use crate::views::sidebar::library::Library;
use crate::views::sidebar::Sidebar;

pub(super) fn stage_of(slide: &CrossingSlide) -> SlideStage {
    match slide.stage {
        CrossingStage::Held(progress) => SlideStage::Held(progress as f32),
        CrossingStage::Going => SlideStage::Going,
        CrossingStage::Returning => SlideStage::Returning,
    }
}

impl Sidebar {
    pub(super) fn host_ids(
        &self,
        cx: &Context<Self>,
    ) -> Vec<String> {
        let connections = &self.app.read(cx).services.connections;
        connections.store().read(|state| {
            let hosts = state.connections.iter();
            hosts.map(|host| host.id.clone()).collect()
        })
    }

    pub(super) fn towards(
        &self,
        slide: &CrossingSlide,
        cx: &Context<Self>,
    ) -> SlideTowards {
        let hosts = self.host_ids(cx);
        let place = |id: &str| hosts.iter().position(|host| host == id);
        match place(&slide.to) > place(&slide.from) {
            true => SlideTowards::Next,
            false => SlideTowards::Previous,
        }
    }

    pub(in crate::views::sidebar) fn follow_crossing(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let crossing = self.app.read(cx).crossing.snapshot();
        self.show_host(crossing.shown(), cx);
        self.follow_slide(crossing.slide().cloned(), cx);
        cx.notify();
    }

    fn show_host(
        &mut self,
        host: &str,
        cx: &mut Context<Self>,
    ) {
        if self.library.host() == host {
            return;
        }
        self.stop_drag(cx);
        self.finish_naming(cx);
        self.named_row = None;
        let beside = self.hosts.beside.take();
        let entered = match beside.filter(|beside| beside.host() == host) {
            Some(beside) => beside,
            None => Library::of(host, self.app.read(cx)),
        };
        let left = std::mem::replace(&mut self.library, entered);
        self.hosts.beside = Some(left);
        self.read_library(cx);
    }

    fn follow_slide(
        &mut self,
        slide: Option<CrossingSlide>,
        cx: &mut Context<Self>,
    ) {
        if self.hosts.slide == slide {
            return;
        }
        self.hosts.beside = slide
            .as_ref()
            .map(|slide| self.library_beside(slide.beside(self.library.host()), cx));
        let moves = slide.as_ref().is_some_and(CrossingSlide::moves_by_itself);
        self.hosts.sliding = moves.then(|| {
            let timer = cx.background_executor().timer(HostPanes::slides_for(cx));
            let crossing = self.app.read(cx).crossing.clone();
            cx.spawn(async move |_, _| {
                timer.await;
                crossing.update(quiver_state::sidebar::HostCrossing::slid);
            })
        });
        self.hosts.has_moved |= slide.is_some();
        self.hosts.slide = slide;
    }

    fn library_beside(
        &mut self,
        host: &str,
        cx: &Context<Self>,
    ) -> Library {
        let known = self.hosts.beside.take();
        match known.filter(|library| library.host() == host) {
            Some(library) => library,
            None => Library::of(host, self.app.read(cx)),
        }
    }
}
