mod cut_off;
mod download_desk;
mod ended_download;
mod page_downloads;
mod suggested_name;
mod turn;
mod unanswered;
mod under_way;

pub(super) use cut_off::CutOff;
pub(in crate::services::arrow_windows::embedded) use download_desk::DownloadDesk;
pub(in crate::services::arrow_windows::embedded) use ended_download::EndedDownload;
pub(in crate::services::arrow_windows::embedded) use suggested_name::SuggestedName;
