mod anchor;
#[cfg(not(target_os = "linux"))]
mod fillable;
#[cfg(target_os = "linux")]
mod gtk_menu;
mod picked;
mod record;
#[cfg(not(target_os = "linux"))]
mod system_menu;

pub use anchor::MenuAnchor;
#[cfg(target_os = "linux")]
pub use gtk_menu::popup;
pub use picked::Picked;
pub use record::{record, MenuRecord};
#[cfg(not(target_os = "linux"))]
pub use system_menu::popup;
