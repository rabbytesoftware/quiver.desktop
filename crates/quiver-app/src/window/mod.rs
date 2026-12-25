mod backing;
mod blur;
mod closing;
mod grip;
mod main_window;
mod open;
mod page_look;
mod placing;
mod presenting;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(windows)]
mod win32_window;
mod window_buttons;
mod window_care;
mod window_menu;
mod window_plan;

pub use backing::backing;
pub use closing::quitting::quit_soon;
pub use closing::{close_window, ClosedBy};
pub use grip::{WindowGrip, WindowPull};
pub use main_window::{bring_main_forward, open_main_window};
pub use open::open_window;
pub use placing::{ScreenSpaces, WindowMemory};
pub use presenting::prepare;
#[cfg(windows)]
pub use win32_window::win32_window;
pub use window_buttons::{buttons_of, centred_in, ARROW_HEADER, MAIN_HEADER};
pub use window_menu::open_the_window_menu_by_key;
pub use window_plan::WindowPlan;
