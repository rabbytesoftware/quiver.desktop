use super::HeldAnswers;

pub struct PageAnswers {
    held: HeldAnswers,
    host: String,
}

impl PageAnswers {
    pub(crate) fn of(
        held: HeldAnswers,
        host: String,
    ) -> Self {
        held.forget(&host);
        Self { held, host }
    }
}

impl Drop for PageAnswers {
    fn drop(&mut self) {
        self.held.forget(&self.host);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::message::ArrowResponse;

    const HOST: &str = "ab.localhost";
    const HOME: &str = "arrow-app://ab.localhost/home";

    #[tokio::test]
    async fn a_page_neither_finds_nor_leaves_an_answer() {
        let now = Instant::now();
        let held = HeldAnswers::default();
        let hold = || held.hold(HOST, HOME, ArrowResponse::new(200, Vec::new()), now);

        hold();
        let page = PageAnswers::of(held.clone(), HOST.to_owned());
        assert_eq!(held.take(HOST, HOME, now), None);

        hold();
        drop(page);
        assert_eq!(held.take(HOST, HOME, now), None);
    }
}
