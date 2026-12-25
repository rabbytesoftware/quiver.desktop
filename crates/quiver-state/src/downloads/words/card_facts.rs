const SEPARATOR: &str = " · ";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardFacts {
    pub stage: String,
    pub kept_end: Option<String>,
    pub step: Option<String>,
    pub speed: Option<String>,
    pub time_left: Option<String>,
    pub size: String,
}

impl CardFacts {
    pub fn spoken(&self) -> String {
        let between = [&self.step, &self.speed, &self.time_left];
        let said: Vec<&str> = [&self.stage]
            .into_iter()
            .chain(between.into_iter().flatten())
            .chain([&self.size])
            .map(String::as_str)
            .collect();
        said.join(SEPARATOR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_everything_that_is_known_in_the_order_of_the_bar() {
        let downloading = CardFacts {
            stage: "Downloading".into(),
            kept_end: None,
            step: None,
            speed: Some("3.2 MB/s".into()),
            time_left: Some("38 s left".into()),
            size: "45.4 MB of 168.0 MB".into(),
        };
        let installing = CardFacts {
            stage: "Installing".into(),
            step: Some("2/4 - Unpacking".into()),
            size: "168.0 MB".into(),
            ..CardFacts::default()
        };
        assert_eq!(
            [downloading, installing].map(|facts| facts.spoken()),
            [
                "Downloading · 3.2 MB/s · 38 s left · 45.4 MB of 168.0 MB",
                "Installing · 2/4 - Unpacking · 168.0 MB",
            ]
        );
    }
}
