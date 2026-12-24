use super::wanted::Wanted;
use crate::Error;

#[derive(Debug, Default)]
pub(super) struct Newest {
    number: u64,
    wanted: Wanted,
}

impl Newest {
    pub fn ask(
        &mut self,
        host: &str,
    ) -> u64 {
        match &self.wanted {
            Wanted::Host(pending) if pending == host => return self.number,
            Wanted::NothingMore => return self.number,
            Wanted::Host(_) | Wanted::Removed(_) | Wanted::Nothing => {}
        }
        self.number += 1;
        self.wanted = Wanted::Host(host.to_owned());
        self.number
    }

    pub fn first(
        &mut self,
        host: &str,
    ) -> Option<u64> {
        let is_free = matches!(self.wanted, Wanted::Nothing);
        is_free.then(|| self.ask(host))
    }

    pub fn answered(
        &mut self,
        number: u64,
    ) {
        if self.why_dropped(number).is_none() {
            self.wanted = Wanted::Nothing;
        }
    }

    pub fn removed(
        &mut self,
        host: &str,
    ) {
        if matches!(&self.wanted, Wanted::Host(pending) if pending == host) {
            self.wanted = Wanted::Removed(host.to_owned());
        }
    }

    pub fn close(&mut self) {
        self.wanted = Wanted::NothingMore;
    }

    pub fn why_dropped(
        &self,
        number: u64,
    ) -> Option<Error> {
        if self.number != number {
            return Some(Error::Superseded);
        }
        match &self.wanted {
            Wanted::Host(_) => None,
            Wanted::Removed(host) => Some(Error::ConnectionNotFound(host.clone())),
            Wanted::Nothing | Wanted::NothingMore => Some(Error::Superseded),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(
        newest: &Newest,
        number: u64,
    ) -> Option<String> {
        newest.why_dropped(number).map(|error| error.to_string())
    }

    #[test]
    fn only_the_newest_wish_holds() {
        let mut newest = Newest::default();
        let numbers = ["a", "b", "a"].map(|host| newest.ask(host));
        assert_eq!(numbers, [1, 2, 3]);
        let superseded = Some(Error::Superseded.to_string());
        let wanted = [superseded.clone(), superseded, None];
        assert_eq!(numbers.map(|number| said(&newest, number)), wanted);
    }

    #[test]
    fn the_same_wish_twice_is_one_and_is_answered_once() {
        let mut newest = Newest::default();
        let numbers = ["a", "a"].map(|host| newest.ask(host));
        assert_eq!(numbers, [1, 1]);
        newest.answered(1);
        assert_eq!(said(&newest, 1), Some(Error::Superseded.to_string()));
        assert_eq!(newest.ask("a"), 2);
        newest.answered(1);
        assert_eq!(said(&newest, 2), None, "an older answer ends nothing");
    }

    #[test]
    fn the_first_wish_never_drops_another_one() {
        let mut newest = Newest::default();
        assert_eq!(newest.first("a"), Some(1));
        assert_eq!(newest.first("a"), None);
        let mut asked = Newest::default();
        asked.ask("b");
        assert_eq!((asked.first("a"), said(&asked, 1)), (None, None));
        let mut closed = Newest::default();
        closed.close();
        assert_eq!(closed.first("a"), None);
    }

    #[test]
    fn a_host_that_is_removed_is_wanted_no_more() {
        let mut newest = Newest::default();
        let wish = newest.ask("a");
        newest.removed("b");
        assert_eq!(said(&newest, wish), None);
        newest.removed("a");
        assert_eq!(said(&newest, wish).unwrap(), "connection a not found");
    }

    #[test]
    fn nothing_is_wanted_after_the_end() {
        let mut newest = Newest::default();
        let before = newest.ask("a");
        newest.close();
        let after = newest.ask("b");
        newest.answered(after);
        for wish in [before, after] {
            assert_eq!(said(&newest, wish), Some(Error::Superseded.to_string()));
        }
    }
}
