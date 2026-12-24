use quiver_arrow_host::HostToWindow;

use super::Page;

const RELOAD: &str = "location.reload()";

impl Page {
    pub fn hear(
        &mut self,
        message: HostToWindow,
    ) {
        match message {
            HostToWindow::Reload => self.run(RELOAD),
            HostToWindow::Bounds(bounds) => self.place(bounds),
            HostToWindow::Focus => self.native.give_keys(),
            HostToWindow::ProtocolResponse(response) => self.answer(response),
            HostToWindow::Deliver { json } => self.run(&delivery(&json)),
        }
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
