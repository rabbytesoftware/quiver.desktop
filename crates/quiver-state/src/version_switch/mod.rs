mod departure;
mod switch_facts;
mod versions;

pub use departure::Departure;
pub use switch_facts::SwitchFacts;
pub use versions::{bare_names, guessed_switch, the_only, versions_of};
