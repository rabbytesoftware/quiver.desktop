mod download_id;
mod download_listener;
mod place_answer;

use block2::DynBlock;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{define_class, msg_send, DefinedClass as _, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{
    NSData, NSError, NSObject, NSObjectProtocol, NSString, NSURLResponse, NSURL,
};
use objc2_web_kit::{WKDownload, WKDownloadDelegate};

pub use download_id::DownloadId;
pub use download_listener::DownloadListener;
pub use place_answer::PlaceAnswer;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "QuiverPageSaving"]
    #[thread_kind = MainThreadOnly]
    #[ivars = Box<dyn DownloadListener>]
    pub(super) struct PageSaving;

    unsafe impl NSObjectProtocol for PageSaving {}

    unsafe impl WKDownloadDelegate for PageSaving {
        #[unsafe(method(download:decideDestinationUsingResponse:suggestedFilename:completionHandler:))]
        fn asks_for_a_place(&self, download: &WKDownload, _response: &NSURLResponse, name: &NSString, done: &DynBlock<dyn Fn(*mut NSURL)>) {
            let answer = PlaceAnswer::to(done.copy());
            self.ivars().asks_for_a_place(DownloadId::of(download), address_of(download), name.to_string(), answer);
        }

        #[unsafe(method(downloadDidFinish:))]
        fn has_finished(&self, download: &WKDownload) {
            self.ivars().has_finished(DownloadId::of(download));
        }

        #[unsafe(method(download:didFailWithError:resumeData:))]
        fn has_failed(&self, download: &WKDownload, error: &NSError, _resume: Option<&NSData>) {
            self.ivars().has_failed(DownloadId::of(download), &error.localizedDescription().to_string());
        }
    }
);

impl PageSaving {
    pub fn heard_by(
        listener: impl DownloadListener + 'static,
        on_main: MainThreadMarker,
    ) -> Retained<Self> {
        let saving = Self::alloc(on_main).set_ivars(Box::new(listener));
        unsafe { msg_send![super(saving), init] }
    }

    pub fn answers_for(
        &self,
        download: &WKDownload,
    ) {
        unsafe { download.setDelegate(Some(ProtocolObject::from_ref(self))) };
    }
}

fn address_of(download: &WKDownload) -> String {
    let request = unsafe { download.originalRequest() };
    let address = request.and_then(|request| request.URL());
    let address = address.and_then(|address| address.absoluteString());
    address
        .map(|address| address.to_string())
        .unwrap_or_default()
}
