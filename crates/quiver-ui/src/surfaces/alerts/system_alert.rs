use gpui::{App, Window};

use crate::surfaces::alerts::alert_answer::AlertAnswer;
use crate::surfaces::alerts::alert_notice::AlertNotice;
use crate::surfaces::alerts::alert_request::AlertRequest;
use crate::surfaces::alerts::alert_sight::AlertSight;
use crate::surfaces::alerts::open_alert::OpenAlert;

pub type AnswerFn = Box<dyn FnOnce(AlertAnswer, &mut Window, &mut App)>;
pub type SightFn = Box<dyn FnOnce(AlertSight, &mut Window, &mut App)>;

pub trait SystemAlert {
    fn ask(
        &self,
        request: AlertRequest,
        on_answer: AnswerFn,
        window: &mut Window,
        cx: &mut App,
    ) -> OpenAlert;

    fn tell(
        &self,
        notice: AlertNotice,
        on_sight: SightFn,
        window: &mut Window,
        cx: &mut App,
    ) -> OpenAlert;
}
