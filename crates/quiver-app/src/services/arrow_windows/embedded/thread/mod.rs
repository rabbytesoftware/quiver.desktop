#[cfg(test)]
mod fake;
#[cfg(target_os = "linux")]
mod gtk;
#[cfg(not(target_os = "linux"))]
mod ui;

use super::page_job::PageJob;

#[cfg(test)]
pub(super) use fake::FakeThread;
#[cfg(target_os = "linux")]
pub(super) use gtk::{with_pages, GtkThread};
#[cfg(not(target_os = "linux"))]
pub(super) use ui::UiThread;

pub(crate) trait PageThread: Send + Sync {
    fn post(
        &self,
        job: PageJob,
    );
}
