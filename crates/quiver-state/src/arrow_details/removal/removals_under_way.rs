#[derive(Debug, Default)]
pub struct RemovalsUnderWay {
    sent: Vec<(String, String)>,
}

impl RemovalsUnderWay {
    fn place_of(
        &self,
        host: &str,
        arrow: &str,
    ) -> Option<usize> {
        let mut sent = self.sent.iter();
        sent.position(|(on, removed)| on == host && removed == arrow)
    }

    pub fn holds(
        &self,
        host: &str,
        arrow: &str,
    ) -> bool {
        self.place_of(host, arrow).is_some()
    }

    pub fn begin(
        &mut self,
        host: &str,
        arrow: &str,
    ) {
        self.sent.push((host.into(), arrow.into()));
    }

    pub fn end(
        &mut self,
        host: &str,
        arrow: &str,
    ) {
        if let Some(place) = self.place_of(host, arrow) {
            self.sent.remove(place);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_removal_is_under_way_until_each_that_was_sent_is_answered() {
        let mut under_way = RemovalsUnderWay::default();
        under_way.begin("local", "a");
        under_way.begin("local", "a");
        assert!(!under_way.holds("lab", "a"));
        assert!(!under_way.holds("local", "b"));
        for stays in [true, false] {
            assert!(under_way.holds("local", "a"));
            under_way.end("local", "a");
            assert_eq!(under_way.holds("local", "a"), stays);
        }
    }
}
