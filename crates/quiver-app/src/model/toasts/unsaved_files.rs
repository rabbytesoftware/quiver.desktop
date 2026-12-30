use gpui::Context;

use crate::model::AppModel;

const MOST_WAITING: usize = 5;

impl AppModel {
    pub fn show_unsaved_file(
        &mut self,
        line: String,
        cx: &mut Context<Self>,
    ) {
        if self.unsaved_files.len() >= MOST_WAITING {
            log::warn!("too many files weren't saved to show each: {line}");
            return;
        }
        self.unsaved_files.push_back(line.into());
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_ui::ToastKind;

    use super::*;
    use crate::demo::testing::demo_app;

    #[gpui::test]
    async fn only_the_toasts_of_unsaved_files_count_for_their_limit(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        let files: Vec<_> = (0..=MOST_WAITING).map(|at| format!("file {at}")).collect();
        let waiting: Vec<_> = app.update(cx, |app, cx| {
            for line in &files {
                app.pin_toast(ToastKind::Error, line.clone(), cx);
            }
            for line in &files {
                app.show_unsaved_file(line.clone(), cx);
            }
            app.unsaved_files.iter().map(ToString::to_string).collect()
        });
        assert_eq!(waiting, files[..MOST_WAITING]);
    }
}
