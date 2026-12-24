use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, DefinedClass as _, MainThreadOnly};
use objc2_foundation::{NSError, NSObject, NSObjectProtocol};
use objc2_web_kit::{WKNavigation, WKNavigationDelegate, WKWebView};

pub type Watching = Retained<LoadWatch>;
type Delegate = Retained<ProtocolObject<dyn WKNavigationDelegate>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loaded {
    Finished,
    Failed,
}

pub struct Watched {
    inner: Delegate,
    report: Box<dyn Fn(Loaded)>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "QuiverLoadWatch"]
    #[thread_kind = MainThreadOnly]
    #[ivars = Watched]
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
            (self.ivars().report)(Loaded::Finished);
        }

        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn never_started(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>, _error: &NSError) {
            (self.ivars().report)(Loaded::Failed);
        }

        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn broke_off(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>, _error: &NSError) {
            (self.ivars().report)(Loaded::Failed);
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn died(&self, view: &WKWebView) {
            unsafe {
                self.ivars().inner.webViewWebContentProcessDidTerminate(view);
            }
            (self.ivars().report)(Loaded::Failed);
        }
    }
);

impl LoadWatch {
    pub fn on(
        view: &WKWebView,
        report: impl Fn(Loaded) + 'static,
    ) -> Option<Watching> {
        let inner = unsafe { view.navigationDelegate() }?;
        let watch = Self::alloc(view.mtm()).set_ivars(Watched {
            inner,
            report: Box::new(report),
        });
        let watch: Retained<Self> = unsafe { msg_send![super(watch), init] };
        unsafe { view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*watch))) };
        Some(watch)
    }
}
