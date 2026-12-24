mod extension_group;
mod extension_row;
mod installed;
mod removal;
mod removal_answer;
mod removal_question;
mod section;

pub use extension_group::ExtensionGroup;
pub use extension_row::ExtensionRow;
pub use installed::{extensions_of, is_listed_alone, missing_parent, row_of, version_shown};
pub use removal::{removal_answer, removal_question};
pub use removal_answer::RemovalAnswer;
pub use removal_question::RemovalQuestion;
pub use section::{extensions_section, ExtensionsSection};

#[cfg(test)]
mod tests;
