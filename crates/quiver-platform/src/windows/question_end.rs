use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Controls::TDM_CLICK_BUTTON;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, IDCANCEL};

use super::question_stage::QuestionStage;

#[derive(Clone, Default)]
pub struct QuestionEnd(Arc<Mutex<QuestionStage>>);

impl QuestionEnd {
    pub fn end(&self) {
        let mut stage = self.stage();
        if let QuestionStage::Shown(dialog) = *stage {
            press_cancel(HWND(dialog as *mut _));
        }
        *stage = QuestionStage::Over;
    }

    pub(super) fn dialog_is_there(
        &self,
        dialog: HWND,
    ) {
        let mut stage = self.stage();
        match *stage {
            QuestionStage::Over => press_cancel(dialog),
            QuestionStage::Asked | QuestionStage::Shown(_) => {
                *stage = QuestionStage::Shown(dialog.0 as isize);
            }
        }
    }

    pub(super) fn dialog_is_gone(&self) {
        *self.stage() = QuestionStage::Over;
    }

    fn stage(&self) -> MutexGuard<'_, QuestionStage> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn press_cancel(dialog: HWND) {
    let pressed = unsafe {
        PostMessageW(
            Some(dialog),
            TDM_CLICK_BUTTON.0 as u32,
            WPARAM(IDCANCEL.0 as usize),
            LPARAM(0),
        )
    };
    if let Err(error) = pressed {
        log::warn!("a question could not be ended: {error}");
    }
}
