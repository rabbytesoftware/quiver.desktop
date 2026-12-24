mod backing;
mod blur;
mod closing;
mod header_press;
mod main_window;
mod open;
mod page_look;
mod placing;
mod presenting;
#[cfg(test)]
pub(crate) mod testing;
mod window_buttons;
mod window_care;
mod window_plan;

pub use backing::backing;
pub use closing::quitting::quit_soon;
pub use closing::{close_window, ClosedBy};
pub use header_press::press_header;
pub use main_window::{bring_main_forward, open_main_window};
pub use open::open_window;
pub use placing::WindowMemory;
pub use presenting::prepare;
pub use window_buttons::{centred_in, ARROW_HEADER, MAIN_HEADER};
pub use window_plan::WindowPlan;
