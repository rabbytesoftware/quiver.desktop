use quiver_arrow_host::HostToWindow;

use super::page::Page;
use crate::services::arrow_windows::cover;

const RELOAD: &str = "location.reload()";

pub(super) struct OpenPage {
    #[cfg(target_os = "linux")]
    pub id: u64,
    pub page: Page,
    pub turn: u64,
}

impl OpenPage {
    pub fn hear(
        &mut self,
        message: HostToWindow,
    ) {
        match message {
            HostToWindow::Navigate { url } => self.page.load(&url),
            HostToWindow::Reload => self.page.run(RELOAD),
            HostToWindow::Title { .. } | HostToWindow::Close => {}
            HostToWindow::Bounds(bounds) => self.page.place(bounds),
            HostToWindow::Visible { visible: true } => self.show(),
            HostToWindow::Visible { visible: false } => self.step_aside(),
            HostToWindow::Focus => self.page.native().give_keys(),
            HostToWindow::ProtocolResponse(response) => self.page.answer(response),
            HostToWindow::Deliver { json } => self.page.run(&delivery(&json)),
        }
    }

    fn show(&mut self) {
        self.turn += 1;
        self.page.native().show();
        cover::publish(None);
    }

    #[cfg(target_os = "linux")]
    fn step_aside(&mut self) {
        self.turn += 1;
        super::photograph::photograph_then_hide(self.id, self.turn, self.page.native().web());
    }

    #[cfg(not(target_os = "linux"))]
    fn step_aside(&mut self) {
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
