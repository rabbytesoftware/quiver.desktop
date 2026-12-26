use quiver_state::first_launch::DataFolder;

use super::{Instance, Start};

#[derive(Debug)]
pub struct Claim {
    pub data_folder: DataFolder,
    pub start: Start<Instance>,
}
