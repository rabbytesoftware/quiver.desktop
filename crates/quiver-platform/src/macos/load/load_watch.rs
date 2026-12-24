use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, DefinedClass as _, MainThreadOnly};
use objc2_foundation::{NSError, NSObject, NSObjectProtocol};
use objc2_web_kit::{WKNavigation, WKNavigationDelegate, WKWebView};

use super::load_listener::LoadListener;

pub type Watching = Retained<LoadWatch>;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "QuiverLoadWatch"]
    #[thread_kind = MainThreadOnly]
    #[ivars = LoadListener]
    pub struct LoadWatch;

    impl LoadWatch {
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

    unsafe impl NSObjectProtocol for LoadWatch {}

    unsafe impl WKNavigationDelegate for LoadWatch {
        #[unsafe(method(webView:didFinishNavigation:))]
        fn finished(&self, view: &WKWebView, navigation: Option<&WKNavigation>) {
            unsafe {
                self.ivars().inner.webView_didFinishNavigation(view, navigation);
            }
            (self.ivars().ended)();
        }

        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn never_started(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>, _error: &NSError) {
            (self.ivars().ended)();
        }

        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn broke_off(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>, _error: &NSError) {
            (self.ivars().ended)();
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn died(&self, view: &WKWebView) {
            unsafe {
                self.ivars().inner.webViewWebContentProcessDidTerminate(view);
            }
            (self.ivars().ended)();
        }
    }
);

impl LoadWatch {
    pub fn on(
        view: &WKWebView,
        ended: impl Fn() + 'static,
    ) -> Option<Watching> {
        let inner = unsafe { view.navigationDelegate() }?;
        let watch = Self::alloc(view.mtm()).set_ivars(LoadListener {
            inner,
            ended: Box::new(ended),
        });
        let watch: Retained<Self> = unsafe { msg_send![super(watch), init] };
        unsafe { view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*watch))) };
        Some(watch)
    }
}
