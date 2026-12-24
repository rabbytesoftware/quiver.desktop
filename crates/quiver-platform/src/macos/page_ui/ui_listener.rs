use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_web_kit::WKUIDelegate;

use super::dialogs::Dialogs;

pub struct UiListener {
    pub(super) inner: Retained<ProtocolObject<dyn WKUIDelegate>>,
    pub(super) closed: Box<dyn Fn()>,
    pub(super) dialogs: Rc<Dialogs>,
}
