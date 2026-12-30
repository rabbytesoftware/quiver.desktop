use serde_json::Value;

use super::installed::has_another_version;
use super::{extensions_of, RemovalAnswer, RemovalQuestion};
use crate::arrow_details::removal::Removal;
use crate::core_api::ApiError;
use crate::domain::ArrowEntry;
use crate::namespace::name_in;
use crate::Error;

const REMOVAL_FAILED: &str = "extension_removal_failed";
const TIMED_OUT: u16 = 504;

fn name_of(
    entries: &[ArrowEntry],
    namespace: &str,
) -> String {
    let entry = entries.iter().find(|entry| entry.namespace == namespace);
    entry.map_or_else(|| name_in(namespace).into(), |entry| entry.name.clone())
}

fn is_uninstalled_with(
    entry: &ArrowEntry,
    namespace: &str,
) -> bool {
    entry.parent.as_deref() == Some(namespace) && entry.state.is_installed()
}

fn going_with(
    entries: &[ArrowEntry],
    namespace: &str,
    removal: Removal,
) -> Vec<ArrowEntry> {
    let mut extensions = extensions_of(entries, namespace);
    if removal == Removal::Uninstall || has_another_version(entries, namespace) {
        extensions.retain(|entry| is_uninstalled_with(entry, namespace));
    }
    extensions
}

pub fn leaving_with(
    entries: &[ArrowEntry],
    namespace: &str,
) -> Vec<String> {
    let extensions = going_with(entries, namespace, Removal::RemoveFromLibrary);
    extensions.into_iter().map(|it| it.namespace).collect()
}

pub fn removal_question(
    entries: &[ArrowEntry],
    namespace: &str,
    removal: Removal,
) -> RemovalQuestion {
    let extensions = going_with(entries, namespace, removal);
    RemovalQuestion {
        removal,
        arrow: name_of(entries, namespace),
        extensions: extensions.into_iter().map(|entry| entry.name).collect(),
    }
}

fn extension_stays(
    entries: &[ArrowEntry],
    refused: &ApiError,
) -> RemovalAnswer {
    let detail = refused.detail.as_deref().unwrap_or(&Value::Null);
    let extensions = detail["namespaces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|namespace| name_of(entries, namespace))
        .collect();
    RemovalAnswer::ExtensionStays {
        extensions,
        message: detail["message"]
            .as_str()
            .unwrap_or(&refused.message)
            .to_string(),
    }
}

pub fn removal_answer(
    entries: &[ArrowEntry],
    answer: Result<(), Error>,
) -> RemovalAnswer {
    let Err(err) = answer else {
        return RemovalAnswer::Started;
    };
    match err {
        Error::Api(refused) if refused.code.as_deref() == Some(REMOVAL_FAILED) => {
            extension_stays(entries, &refused)
        }
        Error::Api(refused) if refused.status == TIMED_OUT => RemovalAnswer::StillGoing,
        other => RemovalAnswer::Refused(other.to_string()),
    }
}
