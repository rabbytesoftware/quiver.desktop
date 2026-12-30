use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;

pub fn show_about_panel() {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(main_thread);
    app.orderFrontStandardAboutPanel(None);
}
