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
