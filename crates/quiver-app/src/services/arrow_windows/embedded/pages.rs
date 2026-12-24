use std::collections::HashMap;

use gpui::AnyWindowHandle;
use quiver_arrow_host::HostToWindow;

use super::look::PageLook;
use super::page::{Page, PageHome, PageWork};
use super::parent::ParentHandle;
use crate::services::arrow_windows::cover;

const RELOAD: &str = "location.reload()";
const NO_WINDOW: &str = "the window is not open";

struct OpenPage {
    page: Page,
    turn: u64,
}

#[derive(Default)]
pub(crate) struct Pages {
    open: HashMap<u64, OpenPage>,
    look: PageLook,
}

impl Pages {
    pub(super) fn create(
        &mut self,
        id: u64,
        work: PageWork,
        main: Option<&ParentHandle>,
    ) -> Result<(), String> {
        let home = work.home.clone();
        let parent = match &home {
            PageHome::MainWindow => main.ok_or(NO_WINDOW)?,
            PageHome::Own(parent) => parent,
        };
        let page = Page::open(work, parent, self.look)?;
        self.open.insert(id, OpenPage { page, turn: 0 });
        Ok(())
    }

    pub(super) fn apply(
        &mut self,
        id: u64,
        message: HostToWindow,
    ) {
        let Some(open) = self.open.get_mut(&id) else {
            return;
        };
        match message {
            HostToWindow::Navigate { url } => open.page.load(&url),
            HostToWindow::Reload => open.page.run(RELOAD),
            HostToWindow::Title { .. } => {}
            HostToWindow::Bounds(bounds) => open.page.place(bounds),
            HostToWindow::Visible { visible: true } => open.show(),
            HostToWindow::Visible { visible: false } => open.step_aside(id),
            HostToWindow::Focus => open.page.native().give_keys(),
            HostToWindow::ProtocolResponse(response) => open.page.answer(response),
            HostToWindow::Deliver { json } => open.page.run(&delivery(&json)),
            HostToWindow::Close => self.destroy(id),
        }
    }

    pub(super) fn draw(
        &self,
        id: u64,
    ) {
        if let Some(open) = self.open.get(&id) {
            open.page.native().draw();
        }
    }

    pub(super) fn load(
        &self,
        id: u64,
        url: &str,
    ) {
        if let Some(open) = self.open.get(&id) {
            open.page.load(url);
        }
    }

    pub(super) fn wear(
        &mut self,
        look: PageLook,
    ) {
        self.look = look;
        for open in self.open.values() {
            open.page.native().wear(look);
        }
    }

    pub(super) fn rescale(
        &self,
        window: AnyWindowHandle,
        scale: f32,
    ) {
        let moved = self
            .open
            .values()
            .filter(|open| open.page.parent().window() == window);
        for open in moved {
            open.page.parent().rescale(scale);
            open.page.place_again();
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn is_at(
        &self,
        id: u64,
        turn: u64,
    ) -> bool {
        self.open.get(&id).is_some_and(|open| open.turn == turn)
    }

    #[cfg(target_os = "linux")]
    pub(super) fn hide_after_photograph(
        &self,
        id: u64,
        turn: u64,
    ) {
        if let Some(open) = self.open.get(&id).filter(|open| open.turn == turn) {
            open.page.native().hide();
        }
    }

    pub(super) fn destroy(
        &mut self,
        id: u64,
    ) {
        self.open.remove(&id);
    }
}

impl OpenPage {
    fn show(&mut self) {
        self.turn += 1;
        self.page.native().show();
        cover::publish(None);
    }

    #[cfg(target_os = "linux")]
    fn step_aside(
        &mut self,
        id: u64,
    ) {
        self.turn += 1;
        super::photograph::photograph_then_hide((id, self.turn), self.page.native().web());
    }

    #[cfg(not(target_os = "linux"))]
    fn step_aside(
        &mut self,
        _: u64,
    ) {
        self.turn += 1;
        self.page.native().hide();
    }
}

fn delivery(json: &str) -> String {
    let literal = serde_json::Value::String(json.to_owned());
    format!("window.__arrowShimReceive({literal})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_handed_to_the_shim_as_one_string() {
        assert_eq!(
            delivery("{\"a\":\"b'\\n\"}"),
            r#"window.__arrowShimReceive("{\"a\":\"b'\\n\"}")"#
        );
    }
}
