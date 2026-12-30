#[derive(Clone, Debug)]
pub(crate) struct Seen {
    pub scheme: &'static str,
    pub text: String,
}

impl Seen {
    pub fn path(&self) -> &str {
        self.text.split(' ').nth(1).unwrap()
    }

    pub fn host(&self) -> &str {
        let mut lines = self.text.lines().filter_map(|line| line.split_once(": "));
        let host = lines.find(|(name, _)| name.eq_ignore_ascii_case("host"));
        host.unwrap().1
    }

    pub fn has(
        &self,
        text: &str,
    ) -> bool {
        self.text.to_lowercase().contains(text)
    }
}
