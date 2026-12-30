use std::io;

#[derive(Debug)]
pub enum Start<Held> {
    First(io::Result<Held>),
    Second,
    Stuck,
}
