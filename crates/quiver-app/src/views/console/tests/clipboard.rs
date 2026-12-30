use super::keys::COPY;
use super::rig::Rig;
use crate::shell::testing::tap;
use crate::views::console::copying::LINE_END;

impl Rig<'_> {
    pub(super) fn copied(&mut self) -> Option<String> {
        let copied = self.cx.read_from_clipboard()?;
        copied.text()
    }
}

pub(super) fn with_line_ends(text: &str) -> String {
    text.replace('\n', LINE_END)
}

pub(super) fn copy_of(rig: &mut Rig) -> Option<String> {
    tap(COPY, rig.cx);
    rig.copied()
}
