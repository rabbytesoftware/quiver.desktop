mod download_name;
mod download_place;
mod download_places;
mod free_space;
mod promised_name;
#[cfg(not(target_os = "linux"))]
mod web_mark;

pub use download_place::DownloadPlace;
pub use download_places::DownloadPlaces;
