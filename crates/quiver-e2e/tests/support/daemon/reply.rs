use serde::de::DeserializeOwned;
use serde_json::Value;

pub struct Reply {
    pub status: u16,
    pub body: String,
}

impl Reply {
    pub fn data<T: DeserializeOwned>(&self) -> Option<T> {
        let doc: Value = serde_json::from_str(&self.body).ok()?;
        let inner = match doc.get("success") {
            Some(_) => doc.get("data").cloned().unwrap_or(Value::Null),
            None => doc,
        };
        serde_json::from_value(inner).ok()
    }

    pub fn json(&self) -> Value {
        self.data().unwrap_or(Value::Null)
    }
}
