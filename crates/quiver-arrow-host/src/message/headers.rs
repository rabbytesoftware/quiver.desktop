use std::fmt;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Headers(Vec<(String, String)>);

impl fmt::Debug for Headers {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.debug_list()
            .entries(self.iter().map(|(name, _)| name))
            .finish()
    }
}

impl Headers {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(
        &self,
        name: &str,
    ) -> Option<&str> {
        self.0
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn contains(
        &self,
        name: &str,
    ) -> bool {
        self.get(name).is_some()
    }

    pub fn append(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) {
        self.0.push((name.into(), value.into()));
    }

    pub fn set(
        &mut self,
        name: &str,
        value: impl Into<String>,
    ) {
        self.remove(name);
        self.0.push((name.to_ascii_lowercase(), value.into()));
    }

    pub fn remove(
        &mut self,
        name: &str,
    ) {
        self.0.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(n, v)| (n.as_str(), v.as_str()))
    }
}

impl<N: Into<String>, V: Into<String>> FromIterator<(N, V)> for Headers {
    fn from_iter<T: IntoIterator<Item = (N, V)>>(iter: T) -> Self {
        Self(
            iter.into_iter()
                .map(|(n, v)| (n.into(), v.into()))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_is_found_whatever_the_case_of_its_name() {
        let mut headers: Headers = [("Accept", "a"), ("accept", "b")].into_iter().collect();
        assert_eq!(headers.get("ACCEPT"), Some("a"));
        headers.set("ACCEPT", "c");
        assert_eq!(headers.iter().collect::<Vec<_>>(), [("accept", "c")]);
        headers.remove("Accept");
        assert!(!headers.contains("accept"));
    }

    #[test]
    fn headers_name_themselves_and_do_not_tell_their_values() {
        let headers: Headers = [("cookie", "session=hunter2"), ("accept", "*/*")]
            .into_iter()
            .collect();
        assert_eq!(format!("{headers:?}"), r#"["cookie", "accept"]"#);
    }
}
