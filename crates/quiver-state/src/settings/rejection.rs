use serde_json::Value;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rejection {
    pub key: String,
    pub message: String,
}

impl Rejection {
    pub(super) fn listed_in(value: Option<&Value>) -> Vec<Self> {
        let listed = value.and_then(Value::as_array).into_iter().flatten();
        listed.filter_map(Self::read).collect()
    }

    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            key: value.get("key")?.as_str()?.to_owned(),
            message: value.get("message")?.as_str()?.to_owned(),
        })
    }
}
