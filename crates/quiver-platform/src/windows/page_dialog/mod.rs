mod prompt;
mod prompt_layout;
mod prompt_template;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::UI::WindowsAndMessaging::{IDCANCEL, IDOK, MESSAGEBOX_RESULT};

use self::prompt::Prompt;
use super::task_dialog::TaskDialog;
use super::QuestionEnd;
use crate::page_dialogs::{PageDialog, PageDialogKind};

pub fn show_page_dialog(
    parent: isize,
    dialog: &PageDialog,
    end: &QuestionEnd,
) -> crate::Result<Option<String>> {
    match &dialog.kind {
        PageDialogKind::Tell => tell(parent, dialog, end),
        PageDialogKind::Confirm => confirm(parent, dialog, end),
        PageDialogKind::Ask { proposed } => Prompt::of(dialog, proposed, end).show_over(parent),
    }
}

fn tell(
    parent: isize,
    dialog: &PageDialog,
    end: &QuestionEnd,
) -> crate::Result<Option<String>> {
    let agree = (IDCANCEL, HSTRING::from(&dialog.words.agree));
    task_dialog(dialog, vec![agree], IDCANCEL).show_over(parent, end)?;
    Ok(Some(String::new()))
}

fn confirm(
    parent: isize,
    dialog: &PageDialog,
    end: &QuestionEnd,
) -> crate::Result<Option<String>> {
    let buttons = vec![
        (IDOK, HSTRING::from(&dialog.words.agree)),
        (IDCANCEL, HSTRING::from(&dialog.words.cancel)),
    ];
    let pressed = task_dialog(dialog, buttons, IDOK).show_over(parent, end)?;
    Ok((pressed == IDOK).then(String::new))
}

fn task_dialog(
    dialog: &PageDialog,
    buttons: Vec<(MESSAGEBOX_RESULT, HSTRING)>,
    on_return: MESSAGEBOX_RESULT,
) -> TaskDialog {
    TaskDialog {
        caption: HSTRING::from(&dialog.headline),
        headline: None,
        body: HSTRING::from(&dialog.body),
        buttons,
        on_return,
        icon: PCWSTR::null(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DialogWords, PageSpeaker};

    const NO_PARENT: isize = 0;

    #[test]
    fn a_dialog_that_ended_before_it_was_shown_goes_at_once() {
        let speaker = PageSpeaker {
            name: "DOOM".to_owned(),
            words: DialogWords {
                agree: "OK".to_owned(),
                cancel: "Cancel".to_owned(),
            },
        };
        let proposed = "save-1".to_owned();
        for (kind, answer) in [
            (PageDialogKind::Tell, Some(String::new())),
            (PageDialogKind::Confirm, None),
            (PageDialogKind::Ask { proposed }, None),
        ] {
            let end = QuestionEnd::default();
            end.end();
            let dialog = PageDialog::of(&speaker, kind, "Which file?");
            let given = show_page_dialog(NO_PARENT, &dialog, &end).unwrap();
            assert_eq!(given, answer);
        }
    }
}
