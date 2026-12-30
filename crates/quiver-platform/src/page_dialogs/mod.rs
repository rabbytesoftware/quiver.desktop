mod dialog_answer;
mod dialog_pace;
mod dialog_text;
mod dialog_turn;
mod dialog_turns;
#[cfg(any(not(target_os = "macos"), test))]
mod page_dialog;
#[cfg(any(not(target_os = "macos"), test))]
mod page_dialog_kind;

pub use dialog_answer::DialogAnswer;
use dialog_pace::DialogPace;
#[cfg(target_os = "macos")]
pub(crate) use dialog_text::{body_of, headline_of};
use dialog_turn::DialogTurn;
pub use dialog_turns::DialogTurns;
#[cfg(any(not(target_os = "macos"), test))]
pub use page_dialog::PageDialog;
#[cfg(any(not(target_os = "macos"), test))]
pub use page_dialog_kind::PageDialogKind;
