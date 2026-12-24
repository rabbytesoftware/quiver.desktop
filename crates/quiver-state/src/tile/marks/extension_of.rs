use crate::dto::extension::ExtendsDto;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionOf {
    pub parent: String,
    pub extension_type: String,
}

impl ExtensionOf {
    pub fn read(extends: Option<&ExtendsDto>) -> Option<Self> {
        extends.map(|extends| Self {
            parent: extends.parent.clone(),
            extension_type: extends.extension_type.clone(),
        })
    }
}
