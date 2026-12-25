use gpui::{AnyView, SharedString};

struct OpenModal {
    id: SharedString,
    view: AnyView,
    host: Option<String>,
}

#[derive(Default)]
pub struct ModalStack {
    entries: Vec<OpenModal>,
}

impl ModalStack {
    fn put(
        &mut self,
        modal: OpenModal,
    ) {
        self.close(&modal.id);
        self.entries.push(modal);
    }

    pub fn open(
        &mut self,
        id: impl Into<SharedString>,
        view: AnyView,
    ) {
        self.put(OpenModal {
            id: id.into(),
            view,
            host: None,
        });
    }

    pub fn open_on(
        &mut self,
        host: String,
        id: impl Into<SharedString>,
        view: AnyView,
    ) {
        self.put(OpenModal {
            id: id.into(),
            view,
            host: Some(host),
        });
    }

    fn keep(
        &mut self,
        stays: impl Fn(&OpenModal) -> bool,
    ) -> bool {
        let before = self.entries.len();
        self.entries.retain(stays);
        self.entries.len() != before
    }

    pub fn close(
        &mut self,
        id: &str,
    ) -> bool {
        self.keep(|open| open.id.as_ref() != id)
    }

    pub fn close_those_of_other_hosts(
        &mut self,
        host: &str,
    ) -> bool {
        self.keep(|open| open.host.as_ref().is_none_or(|on| on == host))
    }

    pub fn is_open(
        &self,
        id: &str,
    ) -> bool {
        self.entries.iter().any(|open| open.id.as_ref() == id)
    }

    pub fn views(&self) -> impl Iterator<Item = &AnyView> {
        self.entries.iter().map(|open| &open.view)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext, TestAppContext};

    use super::*;

    struct Empty;

    impl gpui::Render for Empty {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            gpui::div()
        }
    }

    #[gpui::test]
    fn opening_twice_replaces_and_moves_to_the_top(cx: &mut TestAppContext) {
        let (a, b) = (cx.new(|_| Empty), cx.new(|_| Empty));
        let mut stack = ModalStack::default();
        stack.open("settings", a.clone().into());
        stack.open("methods", b.into());
        stack.open("settings", a.into());
        let order: Vec<_> = stack
            .entries
            .iter()
            .map(|open| open.id.to_string())
            .collect();
        assert_eq!(order, ["methods", "settings"]);
        assert!(stack.close("methods"));
        assert!(!stack.close("methods"));
        assert!(stack.is_open("settings"));
    }

    #[gpui::test]
    fn another_host_closes_only_what_was_opened_on_the_last_one(cx: &mut TestAppContext) {
        let view = cx.new(|_| Empty);
        let mut stack = ModalStack::default();
        stack.open("rename", view.clone().into());
        stack.open_on("local".into(), "settings", view.clone().into());
        stack.open_on("studio".into(), "inspect", view.into());
        assert!(stack.close_those_of_other_hosts("studio"));
        assert!(!stack.close_those_of_other_hosts("studio"));
        let left: Vec<_> = stack
            .entries
            .iter()
            .map(|open| open.id.to_string())
            .collect();
        assert_eq!(left, ["rename", "inspect"]);
    }
}
