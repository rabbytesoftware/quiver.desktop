mod newest;
mod wanted;
mod wish;

use tokio::sync::watch::Sender;

use newest::Newest;
pub(super) use wish::Wish;

#[derive(Default)]
pub(super) struct Wishes {
    newest: Sender<Newest>,
}

impl Wishes {
    pub fn ask(
        &self,
        host: &str,
    ) -> Wish {
        let mut number = 0;
        self.newest.send_modify(|newest| number = newest.ask(host));
        self.numbered(number)
    }

    pub fn first(
        &self,
        host: &str,
    ) -> Option<Wish> {
        let mut number = None;
        self.newest
            .send_modify(|newest| number = newest.first(host));
        number.map(|number| self.numbered(number))
    }

    fn numbered(
        &self,
        number: u64,
    ) -> Wish {
        Wish {
            number,
            newest: self.newest.subscribe(),
        }
    }

    pub fn answered(
        &self,
        wish: &Wish,
    ) {
        self.newest
            .send_modify(|newest| newest.answered(wish.number));
    }

    pub fn removed(
        &self,
        host: &str,
    ) {
        self.newest.send_modify(|newest| newest.removed(host));
    }

    pub fn close(&self) {
        self.newest.send_modify(Newest::close);
    }
}
