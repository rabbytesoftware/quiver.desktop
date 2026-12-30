use serde::{Deserialize, Serialize};

use super::folder::Folder;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TreeNode {
    Arrow { namespace: String },
    Folder(Folder),
}

impl TreeNode {
    pub fn arrow(namespace: &str) -> Self {
        Self::Arrow {
            namespace: namespace.to_owned(),
        }
    }

    pub(crate) fn key(&self) -> &str {
        match self {
            Self::Arrow { namespace } => namespace,
            Self::Folder(folder) => &folder.id,
        }
    }

    pub(crate) fn as_folder(&self) -> Option<&Folder> {
        match self {
            Self::Folder(folder) => Some(folder),
            Self::Arrow { .. } => None,
        }
    }

    pub(crate) fn as_folder_mut(&mut self) -> Option<&mut Folder> {
        match self {
            Self::Folder(folder) => Some(folder),
            Self::Arrow { .. } => None,
        }
    }
}
