mod dialog_answer;
mod dialog_pace;
mod dialog_text;
mod dialog_turn;
#[cfg(any(windows, test))]
mod page_dialog;
#[cfg(any(windows, test))]
mod page_dialog_kind;

pub use dialog_answer::DialogAnswer;
pub use dialog_pace::DialogPace;
#[cfg(target_os = "macos")]
pub(crate) use dialog_text::{body_of, headline_of};
pub use dialog_turn::DialogTurn;
#[cfg(any(windows, test))]
pub use page_dialog::PageDialog;
#[cfg(any(windows, test))]
pub use page_dialog_kind::PageDialogKind;
