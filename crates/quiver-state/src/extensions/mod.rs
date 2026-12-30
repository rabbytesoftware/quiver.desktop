mod extension_group;
mod installed;
mod removal;
mod removal_answer;
mod removal_question;
mod section;

pub use extension_group::ExtensionGroup;
pub use installed::{
    dependents_beside_extensions, extensions_of, has_installed_version, is_listed_alone,
    missing_parent, parent_of, row_of, version_shown,
};
pub use removal::{leaving_with, removal_answer, removal_question};
pub use removal_answer::RemovalAnswer;
pub use removal_question::RemovalQuestion;
pub use section::{extensions_section, ExtensionsSection};

#[cfg(test)]
mod tests;
