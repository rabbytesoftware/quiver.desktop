mod action;
mod action_row;
mod custom_method;
#[cfg(test)]
#[path = "example_game_tests.rs"]
pub(crate) mod example_game;
mod job_failure;
mod job_progress;
mod main_action;
mod methods;
mod offer;
mod progress;
mod progress_block;
mod situation;
mod step_preview;

pub use action::{Action, EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
pub use action_row::{action_row, ActionRow};
pub use custom_method::{available_methods, custom_methods, CustomMethod};
pub use job_failure::JobFailure;
pub use job_progress::{has_started, job_block};
pub use main_action::main_action;
pub use methods::{inspected_methods, InspectedMethod};
pub use offer::Offer;
pub(in crate::arrow_details) use progress::method_of;
pub use progress::{run_block, share_done};
pub use progress_block::ProgressBlock;
pub use situation::Situation;
pub use step_preview::StepPreview;
