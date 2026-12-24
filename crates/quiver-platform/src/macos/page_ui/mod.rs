mod ui_listener;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, DefinedClass as _, MainThreadOnly};
use objc2_foundation::{NSObject, NSObjectProtocol};
use objc2_web_kit::{WKUIDelegate, WKWebView};

use ui_listener::UiListener;

pub type WatchingUi = Retained<PageUi>;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "QuiverPageUi"]
    #[thread_kind = MainThreadOnly]
    #[ivars = UiListener]
    pub struct PageUi;

    impl PageUi {
        #[unsafe(method(respondsToSelector:))]
        fn responds_to(&self, selector: Sel) -> bool {
            let own: bool = unsafe { msg_send![super(self), respondsToSelector: selector] };
            own || self.ivars().inner.respondsToSelector(selector)
        }

        #[unsafe(method(forwardingTargetForSelector:))]
        fn forwarding_target(&self, _selector: Sel) -> *const AnyObject {
            let inner: &AnyObject = self.ivars().inner.as_ref();
            inner
        }
    }

    unsafe impl NSObjectProtocol for PageUi {}

    unsafe impl WKUIDelegate for PageUi {
        #[unsafe(method(webViewDidClose:))]
        fn closed(&self, _view: &WKWebView) {
            (self.ivars().closed)();
        }
    }
);

impl PageUi {
    pub fn on(
        view: &WKWebView,
        closed: impl Fn() + 'static,
    ) -> Option<WatchingUi> {
        let inner = unsafe { view.UIDelegate() }?;
        let watch = Self::alloc(view.mtm()).set_ivars(UiListener {
            inner,
            closed: Box::new(closed),
        });
        let watch: Retained<Self> = unsafe { msg_send![super(watch), init] };
        unsafe { view.setUIDelegate(Some(ProtocolObject::from_ref(&*watch))) };
        Some(watch)
    }
}
