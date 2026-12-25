use tokio::sync::mpsc;

use crate::Error;

pub struct StreamResponse {
    pub status: u16,
    pub chunks: mpsc::Receiver<Result<Vec<u8>, Error>>,
}
