use gpui::{Context, MouseDownEvent, Window};

use super::AppShell;

impl AppShell {
    pub(super) fn end_the_flight(
        &mut self,
        _: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let flight = &self.app.read(cx).flight;
        if !flight.is_under_way() {
            return;
        }
        flight.end();
        cx.notify();
    }
}

#[cfg(test)]
mod homeward_tests;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
