#[derive(Clone, Copy)]
pub enum Socket {
    Answers,
    Starts,
    WaitsForFolder,
    Refuses,
    Busy,
    Silent,
}
