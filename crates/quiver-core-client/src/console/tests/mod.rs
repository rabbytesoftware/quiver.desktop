mod collect;
mod exec;
mod runs;
mod scripted;
mod splitting;

use std::result::Result;
use std::sync::{Arc, Mutex as StdMutex};

use super::exec::MAX_ERROR_BODY_BYTES;
use super::splitter::MAX_FRAME_BYTES;
use super::*;
use crate::Error;
use collect::Collect;
use scripted::Scripted;

fn sink() -> (Collect, Arc<StdMutex<Vec<String>>>) {
    let seen = Arc::new(StdMutex::new(Vec::new()));
    (Collect(Arc::clone(&seen)), seen)
}

fn ok(s: &str) -> Result<Vec<u8>, Error> {
    Ok(s.as_bytes().to_vec())
}
