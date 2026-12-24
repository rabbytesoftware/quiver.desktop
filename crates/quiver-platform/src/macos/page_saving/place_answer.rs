use std::path::Path;
use std::ptr::null_mut;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_foundation::{NSString, NSURL};

type Done = RcBlock<dyn Fn(*mut NSURL)>;

pub struct PlaceAnswer(Option<Done>);

impl PlaceAnswer {
    pub(super) fn to(done: Done) -> Self {
        Self(Some(done))
    }

    pub fn save_to(
        mut self,
        file: &Path,
    ) {
        let path = NSString::from_str(&file.to_string_lossy());
        let place = NSURL::fileURLWithPath_isDirectory(&path, false);
        if let Some(done) = self.0.take() {
            done.call((Retained::as_ptr(&place).cast_mut(),));
        }
    }

    pub fn refuse(self) {
        drop(self);
    }
}

impl Drop for PlaceAnswer {
    fn drop(&mut self) {
        if let Some(done) = self.0.take() {
            done.call((null_mut(),));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    type Heard = Rc<RefCell<Vec<Option<String>>>>;

    fn answer() -> (PlaceAnswer, Heard) {
        let heard = Heard::default();
        let told = heard.clone();
        let done = RcBlock::new(move |place: *mut NSURL| {
            let path = unsafe { place.as_ref() }.and_then(NSURL::path);
            told.borrow_mut().push(path.map(|path| path.to_string()));
        });
        (PlaceAnswer::to(done), heard)
    }

    #[test]
    fn a_place_is_told_once() {
        let (answer, heard) = answer();
        answer.save_to(Path::new("/Downloads/a.txt.part"));
        assert_eq!(heard.take(), [Some("/Downloads/a.txt.part".to_owned())]);
    }

    #[test]
    fn a_refusal_and_an_answer_nobody_gave_are_both_told_once_as_no_place() {
        for leave in [PlaceAnswer::refuse, drop] {
            let (answer, heard) = answer();
            leave(answer);
            assert_eq!(heard.take(), [None]);
        }
    }
}
