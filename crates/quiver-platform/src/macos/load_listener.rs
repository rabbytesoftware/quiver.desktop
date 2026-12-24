use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_web_kit::WKNavigationDelegate;

pub struct LoadListener {
    pub(super) inner: Retained<ProtocolObject<dyn WKNavigationDelegate>>,
    pub(super) ended: Box<dyn Fn()>,
}
