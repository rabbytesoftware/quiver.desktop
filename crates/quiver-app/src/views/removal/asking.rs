use gpui::App;
use quiver_state::extensions::RemovalQuestion;

pub struct Asking {
    pub arrow: String,
    pub question: RemovalQuestion,
    pub on_yes: Box<dyn Fn(&mut App)>,
}
