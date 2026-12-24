pub mod banner;
pub mod dependency_rows;
pub mod details;
pub mod facts;
pub mod from_detail;
pub mod glance;
pub mod header;
pub mod inference;
pub mod inspect;
pub mod invoke;
pub mod live;
pub mod old_page;
pub mod page;
pub mod platform;
pub mod reading;
pub mod readme;
pub mod removal;
pub mod run_failure;
pub mod settings_dialog;
pub mod status;
pub mod steps;
pub mod tries;
pub mod usage;
pub mod variable_form;
pub mod version;

pub use facts::{
    ActiveRunFacts, ArrowFacts, LifecycleFacts, MethodFacts, RunStepFacts, StepSpec, StepStatus,
};
pub use from_detail::{details_facts, facts_from_detail, last_run_facts};
pub use header::{build_header, HeaderContext, HeaderModel, VersionControl};
pub use old_page::actions;
pub use old_page::actions::{compute_actions, ArrowActionKind};
pub use status::{compute_status, ArrowProblem, ArrowStatus, RunState, StatusGlyph};
pub use version::{channel, release_variables};

#[cfg(test)]
#[path = "header_tests.rs"]
mod header_tests;
