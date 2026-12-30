use windows::core::{HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, S_OK, WPARAM};
use windows::Win32::UI::Controls::{
    TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TASKDIALOG_NOTIFICATIONS, TDN_CREATED,
    TD_WARNING_ICON,
};
use windows::Win32::UI::WindowsAndMessaging::{IDCANCEL, IDOK, MESSAGEBOX_RESULT};

use super::QuestionEnd;
use crate::{Error, Question};

const TITLE: &str = "Quiver";

pub(super) struct TaskDialog {
    pub caption: HSTRING,
    pub headline: Option<HSTRING>,
    pub body: HSTRING,
    pub buttons: Vec<(MESSAGEBOX_RESULT, HSTRING)>,
    pub on_return: MESSAGEBOX_RESULT,
    pub icon: PCWSTR,
}

impl TaskDialog {
    pub fn show_over(
        &self,
        parent: isize,
        end: &QuestionEnd,
    ) -> crate::Result<MESSAGEBOX_RESULT> {
        let buttons: Vec<TASKDIALOG_BUTTON> = self.buttons.iter().map(button).collect();
        let mut dialog = TASKDIALOGCONFIG {
            cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
            hwndParent: HWND(parent as *mut _),
            pszWindowTitle: start_of(&self.caption),
            pszMainInstruction: self.headline.as_ref().map_or(PCWSTR::null(), start_of),
            pszContent: start_of(&self.body),
            cButtons: buttons.len() as u32,
            pButtons: buttons.as_ptr(),
            nDefaultButton: self.on_return.0,
            pfCallback: Some(hear),
            lpCallbackData: std::ptr::from_ref(end) as isize,
            ..Default::default()
        };
        dialog.Anonymous1.pszMainIcon = self.icon;
        let mut pressed = IDCANCEL.0;
        let shown =
            unsafe { TaskDialogIndirect(&raw const dialog, Some(&raw mut pressed), None, None) };
        end.dialog_is_gone();
        shown.map_err(|error| Error::Question(error.to_string()))?;
        Ok(MESSAGEBOX_RESULT(pressed))
    }
}

fn start_of(text: &HSTRING) -> PCWSTR {
    PCWSTR::from_raw(text.as_ptr())
}

fn button((id, label): &(MESSAGEBOX_RESULT, HSTRING)) -> TASKDIALOG_BUTTON {
    TASKDIALOG_BUTTON {
        nButtonID: id.0,
        pszButtonText: start_of(label),
    }
}

unsafe extern "system" fn hear(
    dialog: HWND,
    told: TASKDIALOG_NOTIFICATIONS,
    _: WPARAM,
    _: LPARAM,
    end: isize,
) -> HRESULT {
    if told == TDN_CREATED {
        let end = unsafe { &*(end as *const QuestionEnd) };
        end.dialog_is_there(dialog);
    }
    S_OK
}

pub fn ask_over(
    parent: isize,
    question: &Question,
    end: &QuestionEnd,
) -> crate::Result<bool> {
    let on_return = match question.goes_ahead_on_return() {
        true => IDOK,
        false => IDCANCEL,
    };
    let dialog = TaskDialog {
        caption: HSTRING::from(TITLE),
        headline: Some(HSTRING::from(&question.title)),
        body: HSTRING::from(&question.message),
        buttons: vec![
            (IDOK, HSTRING::from(&question.go)),
            (IDCANCEL, HSTRING::from(&question.cancel)),
        ],
        on_return,
        icon: TD_WARNING_ICON,
    };
    Ok(dialog.show_over(parent, end)? == IDOK)
}
