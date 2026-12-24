use windows::core::{w, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, S_OK, WPARAM};
use windows::Win32::UI::Controls::{
    TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TASKDIALOG_NOTIFICATIONS, TDN_CREATED,
    TD_WARNING_ICON,
};
use windows::Win32::UI::WindowsAndMessaging::{IDCANCEL, IDOK};

use super::QuestionEnd;
use crate::{Error, Question};

const TITLE: PCWSTR = w!("Quiver");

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
    let [title, message, go, cancel] = [
        &question.title,
        &question.message,
        &question.go,
        &question.cancel,
    ]
    .map(HSTRING::from);
    let buttons = [(IDOK.0, &go), (IDCANCEL.0, &cancel)].map(|(id, label)| TASKDIALOG_BUTTON {
        nButtonID: id,
        pszButtonText: PCWSTR::from_raw(label.as_ptr()),
    });
    let on_return = match question.goes_ahead_on_return() {
        true => IDOK,
        false => IDCANCEL,
    };
    let mut dialog = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: HWND(parent as *mut _),
        pszWindowTitle: TITLE,
        pszMainInstruction: PCWSTR::from_raw(title.as_ptr()),
        pszContent: PCWSTR::from_raw(message.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: on_return.0,
        pfCallback: Some(hear),
        lpCallbackData: std::ptr::from_ref(end) as isize,
        ..Default::default()
    };
    dialog.Anonymous1.pszMainIcon = TD_WARNING_ICON;
    let mut pressed = IDCANCEL.0;
    let shown =
        unsafe { TaskDialogIndirect(&raw const dialog, Some(&raw mut pressed), None, None) };
    end.dialog_is_gone();
    shown.map_err(|error| Error::Question(error.to_string()))?;
    Ok(pressed == IDOK.0)
}
