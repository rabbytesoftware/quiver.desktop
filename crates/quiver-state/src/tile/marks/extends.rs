use crate::dto::extension::ExtendsDto;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extends {
    pub namespace: String,
    pub extension_type: String,
}

impl Extends {
    pub fn read(extends: Option<&ExtendsDto>) -> Option<Self> {
        extends.map(|extends| Self {
            namespace: extends.parent.clone(),
            extension_type: extends.extension_type.clone(),
        })
    }
}
