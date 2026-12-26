use std::cell::OnceCell;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_web_kit::WKNavigationDelegate;

use super::super::page_saving::PageSaving;

pub struct LoadListener {
    pub(super) inner: Retained<ProtocolObject<dyn WKNavigationDelegate>>,
    pub(super) ended: Box<dyn Fn()>,
    pub(super) saving: OnceCell<Retained<PageSaving>>,
}
