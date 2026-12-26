use std::path::Path;

use quiver_platform::downloads::DownloadPlace;

use super::turn::Turn;

#[derive(Debug, Default)]
pub(super) struct UnderWay {
    places: Vec<DownloadPlace>,
    last_turn: Option<Turn>,
    is_over: bool,
}

impl UnderWay {
    pub fn begin(
        &mut self,
        place: DownloadPlace,
    ) {
        self.places.push(place);
    }

    pub fn give_a_turn_to(
        &mut self,
        turn: Turn,
    ) {
        self.last_turn = Some(turn);
    }

    pub fn repeats_the_last(
        &self,
        turn: &Turn,
    ) -> bool {
        self.last_turn
            .as_ref()
            .is_some_and(|last| turn.repeats(last))
    }

    #[cfg(any(test, windows))]
    pub fn has_a_file_named(
        &self,
        name: &str,
    ) -> bool {
        self.places.iter().any(|place| place.file.ends_with(name))
    }

    pub fn is_over(&self) -> bool {
        self.is_over
    }

    pub fn close(&mut self) {
        self.is_over = true;
    }

    pub fn take(
        &mut self,
        written: &Path,
    ) -> Option<DownloadPlace> {
        let at = self
            .places
            .iter()
            .position(|place| place.written == written)?;
        Some(self.places.remove(at))
    }

    pub fn take_all(&mut self) -> Vec<DownloadPlace> {
        std::mem::take(&mut self.places)
    }
}
