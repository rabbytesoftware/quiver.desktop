use super::download_name::DownloadName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PromisedName {
    wanted: DownloadName,
    number: u32,
}

impl PromisedName {
    pub fn first(wanted: DownloadName) -> Self {
        Self { wanted, number: 0 }
    }

    pub fn next(&self) -> Self {
        Self {
            wanted: self.wanted.clone(),
            number: self.number + 1,
        }
    }

    pub fn within(
        &self,
        room: usize,
    ) -> Option<String> {
        if self.number == 0 {
            return self.wanted.first(room);
        }
        self.wanted.numbered(self.number, room)
    }
}
