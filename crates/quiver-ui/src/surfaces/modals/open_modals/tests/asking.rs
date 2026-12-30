use gpui::prelude::*;
use gpui::{div, Context, Entity, FocusHandle, Focusable, KeyDownEvent, Window};

use super::lower::Lower;
use super::{LOWER, PAGE, UPPER};
use crate::{Dialog, Input, InputState, Select, SelectOption};

pub struct Asking {
    pub fields: [Option<Entity<InputState>>; 4],
    pub lower: Lower,
    pub begins_at: Option<FocusHandle>,
    pub is_upper_open: bool,
    pub heard: Vec<&'static str>,
}

impl Asking {
    fn field(
        &self,
        index: usize,
    ) -> Option<Input> {
        let field = self.fields[index].as_ref()?;
        Some(Input::new(("field", index), field))
    }

    pub fn focus_of(
        &self,
        index: usize,
        cx: &Context<Self>,
    ) -> Option<FocusHandle> {
        self.fields[index]
            .as_ref()
            .map(|field| field.focus_handle(cx))
    }

    fn dialog(
        id: &'static str,
        first: Option<FocusHandle>,
        cx: &Context<Self>,
    ) -> Dialog {
        let asking = cx.weak_entity();
        let dialog = Dialog::new(id).show_close(false).on_dismiss(move |_, cx| {
            asking
                .update(cx, |asking, _| asking.heard.push(id))
                .unwrap();
        });
        match first {
            Some(first) => dialog.first_focus(&first),
            None => dialog,
        }
    }

    fn lower_dialog(
        &self,
        cx: &Context<Self>,
    ) -> Option<Dialog> {
        let is_open = match self.lower {
            Lower::Open => true,
            Lower::Closed => false,
            Lower::NotDrawn => return None,
        };
        let there = || LOWER.into_iter().find_map(|index| self.focus_of(index, cx));
        let first = self.begins_at.clone().or_else(there);
        let dialog = Self::dialog("lower", first, cx).open(is_open);
        let fields = LOWER.into_iter().filter_map(|index| self.field(index));
        let asking = cx.weak_entity();
        let select = Select::new("select")
            .options(vec![SelectOption::new("one", "One")])
            .on_change(move |_, _, cx| {
                asking
                    .update(cx, |asking, _| asking.heard.push("picked"))
                    .unwrap();
            });
        Some(dialog.children(fields).child(select))
    }
}

impl Render for Asking {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let upper = Self::dialog("upper", self.focus_of(UPPER, cx), cx)
            .open(self.is_upper_open)
            .children(self.field(UPPER));
        let page = div().id("page").size_full();
        page.on_key_down(cx.listener(|asking, event: &KeyDownEvent, _, _| {
            if event.keystroke.key == "escape" {
                asking.heard.push("page");
            }
        }))
        .children(self.field(PAGE))
        .children(self.lower_dialog(cx))
        .child(upper)
    }
}
