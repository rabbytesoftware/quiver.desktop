use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_web_kit::WKUIDelegate;

pub struct UiListener {
    pub(super) inner: Retained<ProtocolObject<dyn WKUIDelegate>>,
    pub(super) closed: Box<dyn Fn()>,
}
