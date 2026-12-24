use gpui::{App, Window};

use crate::surfaces::alerts::alert_answer::AlertAnswer;
use crate::surfaces::alerts::alert_request::AlertRequest;

pub type AnswerFn = Box<dyn FnOnce(AlertAnswer, &mut Window, &mut App)>;

pub trait SystemAlert {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        window: &mut Window,
        cx: &mut App,
    );

    fn withdraw(&self);
}
