use gpui::{Context, FocusHandle, Window};

use crate::surfaces::modals::open_modals;

pub(crate) struct ModalStay {
    popup: FocusHandle,
}

impl ModalStay {
    pub(crate) fn begin(
        popup: FocusHandle,
        window: &Window,
        cx: &Context<Self>,
    ) -> Self {
        let window = window.window_handle();
        cx.on_release(move |stay, cx| {
            let popup = stay.popup.clone();
            cx.defer(move |cx| {
                let told = window.update(cx, |_, window, cx| {
                    open_modals::closed(&popup, window, cx);
                });
                if told.is_err() {
                    log::debug!("the window closed with its dialog");
                }
            });
        })
        .detach();
        Self { popup }
    }
}
