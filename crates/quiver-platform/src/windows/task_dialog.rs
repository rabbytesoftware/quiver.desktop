use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::{
    TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TD_WARNING_ICON,
};
use windows::Win32::UI::WindowsAndMessaging::{IDCANCEL, IDOK};

use crate::{Error, Question};

const TITLE: PCWSTR = w!("Quiver");

pub fn ask_over(
    parent: isize,
    question: &Question,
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
    let mut dialog = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: HWND(parent as *mut _),
        pszWindowTitle: TITLE,
        pszMainInstruction: PCWSTR::from_raw(title.as_ptr()),
        pszContent: PCWSTR::from_raw(message.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: button_of_return(question),
        ..Default::default()
    };
    dialog.Anonymous1.pszMainIcon = TD_WARNING_ICON;
    let mut pressed = IDCANCEL.0;
    unsafe { TaskDialogIndirect(&raw const dialog, Some(&raw mut pressed), None, None) }
        .map_err(|error| Error::Question(error.to_string()))?;
    Ok(pressed == IDOK.0)
}

fn button_of_return(question: &Question) -> i32 {
    if question.is_destructive {
        return IDCANCEL.0;
    }
    IDOK.0
}
