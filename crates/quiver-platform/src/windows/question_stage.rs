#[derive(Default)]
pub(super) enum QuestionStage {
    #[default]
    Asked,
    Shown(isize),
    Over,
}
