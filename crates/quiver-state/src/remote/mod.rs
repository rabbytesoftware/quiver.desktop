//! Remote connections: rows, the Add-connection form, the pairing code, overlays and toasts
//! (port of `src/features/remote`). The mutations themselves are the data layer's.

mod add_form;
mod address_problem;
pub mod flows;
mod outcome;
mod pairing_code;
mod rows;

pub use add_form::{AddConnectionForm, AddStage, AddSubmission};
pub use address_problem::AddressProblem;
pub use outcome::{toast_for, ConnectionOutcome};
pub use pairing_code::{PairingCode, PAIRING_CODE_LENGTH};
pub use rows::{connection_rows, ConnectionRowView};
