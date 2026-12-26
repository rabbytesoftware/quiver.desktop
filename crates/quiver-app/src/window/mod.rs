mod backing;
mod behind;
mod blur;
mod closing;
#[cfg(windows)]
mod first_picture;
#[cfg(windows)]
mod following_glass;
mod grip;
mod main_window;
mod open;
mod page_look;
mod painter;
mod placing;
mod presenting;
#[cfg(test)]
pub(crate) mod testing;
mod window_buttons;
mod window_care;
mod window_menu;
mod window_plan;

pub use behind::Behind;
pub use closing::quitting::quit_soon;
pub use closing::{close_window, ClosedBy};
#[cfg(windows)]
pub use following_glass::follow_the_glass;
pub use grip::{WindowGrip, WindowPull};
pub use main_window::{bring_main_forward, open_main_window};
pub use open::open_window;
pub use placing::{ScreenSpaces, WindowMemory};
pub use presenting::prepare;
pub use window_buttons::{buttons_of, centred_in, ARROW_HEADER, MAIN_HEADER};
pub use window_menu::open_the_window_menu_by_key;
#[cfg(windows)]
pub use window_menu::Win32Windows;
pub use window_plan::WindowPlan;
