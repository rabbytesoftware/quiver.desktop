use gpui::Context;
use quiver_ui::ToastKind;

use super::WaitingToast;
use crate::model::AppModel;

const MOST_WAITING: usize = 5;

impl AppModel {
    pub fn show_unsaved_file(
        &mut self,
        line: String,
        cx: &mut Context<Self>,
    ) {
        let waiting = self
            .waiting_toasts
            .iter()
            .filter(|toast| toast.is_of_an_unsaved_file)
            .count();
        if waiting >= MOST_WAITING {
            log::warn!("too many files weren't saved to show each: {line}");
            return;
        }
        let toast = WaitingToast {
            kind: ToastKind::Error,
            message: line.into(),
            is_of_an_unsaved_file: true,
        };
        self.show_in_turn(toast, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::testing::demo_app;

    #[gpui::test]
    fn only_the_toasts_of_unsaved_files_count_for_their_limit(cx: &mut TestAppContext) {
        let app = demo_app(cx);
        let others: Vec<_> = (0..MOST_WAITING).map(|at| format!("other {at}")).collect();
        let files: Vec<_> = (0..=MOST_WAITING).map(|at| format!("file {at}")).collect();
        let waiting: Vec<_> = app.update(cx, |app, cx| {
            for line in &others {
                app.show_toast_in_turn(ToastKind::Error, line.clone(), cx);
            }
            for line in &files {
                app.show_unsaved_file(line.clone(), cx);
            }
            let messages = app.waiting_toasts.iter().map(|toast| &toast.message);
            messages.map(ToString::to_string).collect()
        });
        assert_eq!(waiting, [&others[..], &files[..MOST_WAITING]].concat());
    }
}
