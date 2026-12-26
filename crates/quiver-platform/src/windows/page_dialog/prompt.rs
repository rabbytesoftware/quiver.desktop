use std::cell::RefCell;

use windows::core::HSTRING;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Controls::TDM_CLICK_BUTTON;
use windows::Win32::UI::WindowsAndMessaging::{
    DialogBoxIndirectParamW, EndDialog, GetDlgItem, GetWindowLongPtrW, GetWindowTextLengthW,
    GetWindowTextW, SetDlgItemTextW, SetWindowLongPtrW, SetWindowTextW, IDCANCEL, IDOK,
    WINDOW_LONG_PTR_INDEX, WM_COMMAND, WM_INITDIALOG,
};

use super::prompt_layout::fit_to_the_text;
use super::prompt_template::{PromptTemplate, FIELD, TEXT};
use crate::page_dialogs::PageDialog;
use crate::windows::QuestionEnd;
use crate::Error;

const OWN: WINDOW_LONG_PTR_INDEX = WINDOW_LONG_PTR_INDEX(2 * size_of::<isize>() as i32);
const HEARD: isize = 1;
const LEFT_TO_THE_SYSTEM: isize = 0;

pub(super) struct Prompt<'a> {
    caption: HSTRING,
    texts: [(i32, HSTRING); 4],
    typed: RefCell<Option<String>>,
    end: &'a QuestionEnd,
}

impl<'a> Prompt<'a> {
    pub fn of(
        dialog: &PageDialog,
        proposed: &str,
        end: &'a QuestionEnd,
    ) -> Self {
        Self {
            caption: HSTRING::from(&dialog.headline),
            texts: [
                (TEXT, HSTRING::from(&dialog.body)),
                (FIELD, HSTRING::from(proposed)),
                (IDOK.0, HSTRING::from(&dialog.words.agree)),
                (IDCANCEL.0, HSTRING::from(&dialog.words.cancel)),
            ],
            typed: RefCell::default(),
            end,
        }
    }

    pub fn show_over(
        self,
        parent: isize,
    ) -> crate::Result<Option<String>> {
        let template = PromptTemplate::new();
        let own = LPARAM(std::ptr::from_ref(&self) as isize);
        let parent = Some(HWND(parent as *mut _));
        let pressed =
            unsafe { DialogBoxIndirectParamW(None, template.start(), parent, Some(hear), own) };
        self.end.dialog_is_gone();
        if pressed <= 0 {
            let error = windows::core::Error::from_win32();
            return Err(Error::Question(error.to_string()));
        }
        Ok(self.typed.take())
    }

    fn begins(
        &self,
        dialog: HWND,
    ) {
        if let Err(error) = self.fill(dialog) {
            log::warn!("a page's question isn't shown as it should be: {error}");
        }
        self.end.dialog_is_there(dialog);
    }

    fn fill(
        &self,
        dialog: HWND,
    ) -> windows::core::Result<()> {
        unsafe { SetWindowTextW(dialog, &self.caption) }?;
        for (control, text) in &self.texts {
            unsafe { SetDlgItemTextW(dialog, *control, text) }?;
        }
        fit_to_the_text(dialog)
    }

    fn is_pressed(
        &self,
        dialog: HWND,
        button: i32,
    ) -> isize {
        if button != IDOK.0 && button != IDCANCEL.0 {
            return LEFT_TO_THE_SYSTEM;
        }
        if button == IDOK.0 {
            self.typed.replace(typed_in(dialog));
        }
        if let Err(error) = unsafe { EndDialog(dialog, button as isize) } {
            log::warn!("a page's question stays open: {error}");
        }
        HEARD
    }
}

fn typed_in(dialog: HWND) -> Option<String> {
    let field = unsafe { GetDlgItem(Some(dialog), FIELD) };
    let field = field
        .inspect_err(|error| log::warn!("what was typed can't be read: {error}"))
        .ok()?;
    Some(String::from_utf16_lossy(&words_in(field)))
}

pub(super) fn words_in(control: HWND) -> Vec<u16> {
    let length = unsafe { GetWindowTextLengthW(control) };
    let mut words = vec![0; length as usize + 1];
    let read = unsafe { GetWindowTextW(control, &mut words) };
    words.truncate(read as usize);
    words
}

unsafe extern "system" fn hear(
    dialog: HWND,
    message: u32,
    first: WPARAM,
    second: LPARAM,
) -> isize {
    if message == WM_INITDIALOG {
        unsafe { SetWindowLongPtrW(dialog, OWN, second.0) };
    }
    let own = unsafe { GetWindowLongPtrW(dialog, OWN) } as *const Prompt<'_>;
    let Some(prompt) = (unsafe { own.as_ref() }) else {
        return LEFT_TO_THE_SYSTEM;
    };
    let button = i32::from(first.0 as u16);
    match message {
        WM_INITDIALOG => {
            prompt.begins(dialog);
            HEARD
        }
        WM_COMMAND => prompt.is_pressed(dialog, button),
        _ if message == TDM_CLICK_BUTTON.0 as u32 => prompt.is_pressed(dialog, button),
        _ => LEFT_TO_THE_SYSTEM,
    }
}
