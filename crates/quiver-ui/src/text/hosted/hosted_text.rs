use gpui::SharedString;

use crate::text::hosted::forge_icon::ForgeIcon;
use crate::text::hosted::hosted_line::HostedLine;
use crate::text::hosted::hosted_paragraph::HostedParagraph;
use crate::text::tracked_text::TrackedText;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostedText {
    icon: Option<ForgeIcon>,
    text: SharedString,
}

impl HostedText {
    pub fn on(
        icon: ForgeIcon,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon: Some(icon),
            text: text.into(),
        }
    }

    pub fn on_one_line(self) -> HostedLine {
        HostedLine {
            icon: self.icon,
            text: self.text,
        }
    }

    pub fn written(
        self,
        write: impl FnOnce(SharedString) -> TrackedText,
    ) -> HostedParagraph {
        HostedParagraph {
            icon: self.icon,
            text: write(self.text),
        }
    }
}

impl<T: Into<SharedString>> From<T> for HostedText {
    fn from(text: T) -> Self {
        Self {
            icon: None,
            text: text.into(),
        }
    }
}
