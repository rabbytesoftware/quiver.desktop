use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VariableType {
    Number,
    Boolean,
    Select,
    #[serde(other)]
    String,
}

#[cfg(test)]
mod tests {
    use super::VariableType;

    #[test]
    fn an_undeclared_type_reads_as_a_text_variable() {
        let read = |t: &str| serde_json::from_str::<VariableType>(&format!("\"{t}\"")).unwrap();
        assert_eq!(read(""), VariableType::String);
        assert_eq!(read("string"), VariableType::String);
        assert_eq!(read("number"), VariableType::Number);
        assert_eq!(read("select"), VariableType::Select);
    }
}
