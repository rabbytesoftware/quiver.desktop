mod dialog_answer;
mod dialog_pace;
mod dialog_text;
mod dialog_turn;
mod dialogs;
mod every_dialog;
mod open_dialog;
mod ui_listener;

use block2::DynBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, ProtocolObject, Sel};
use objc2::{define_class, msg_send, DefinedClass as _, MainThreadOnly};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};
use objc2_web_kit::{WKFrameInfo, WKUIDelegate, WKWebView};

use crate::PageSpeaker;
pub(super) use dialogs::Dialogs;
pub(super) use every_dialog::end_every_dialog;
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

        #[unsafe(method(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn alerts(&self, view: &WKWebView, message: &NSString, _frame: &WKFrameInfo, done: &DynBlock<dyn Fn()>) {
            let done = done.copy();
            self.ivars().dialogs.tell(view, message, move || done.call(()));
        }

        #[unsafe(method(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn confirms(&self, view: &WKWebView, message: &NSString, _frame: &WKFrameInfo, done: &DynBlock<dyn Fn(Bool)>) {
            let done = done.copy();
            self.ivars().dialogs.confirm(view, message, move |agreed| done.call((Bool::new(agreed),)));
        }

        #[unsafe(method(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:))]
        fn prompts(&self, view: &WKWebView, message: &NSString, text: Option<&NSString>, _frame: &WKFrameInfo, done: &DynBlock<dyn Fn(*mut NSString)>) {
            let done = done.copy();
            self.ivars().dialogs.ask(view, message, text, move |answer| {
                let answer = answer.as_deref().map_or(std::ptr::null(), std::ptr::from_ref);
                done.call((answer.cast_mut(),));
            });
        }
    }
);

impl PageUi {
    pub fn on(
        view: &WKWebView,
        speaker: PageSpeaker,
        closed: impl Fn() + 'static,
    ) -> Option<WatchingUi> {
        let inner = unsafe { view.UIDelegate() }?;
        let watch = Self::alloc(view.mtm()).set_ivars(UiListener {
            inner,
            closed: Box::new(closed),
            dialogs: Dialogs::of(speaker),
        });
        let watch: Retained<Self> = unsafe { msg_send![super(watch), init] };
        unsafe { view.setUIDelegate(Some(ProtocolObject::from_ref(&*watch))) };
        Some(watch)
    }

    pub fn end_dialogs(&self) {
        self.ivars().dialogs.end();
    }
}
