use super::x_server::XServer;

#[must_use]
pub fn opened_window(known: &[u32]) -> Option<u32> {
    let server = XServer::connect(std::process::id())
        .inspect_err(|error| log::warn!("the X server doesn't say which window opened: {error}"))
        .ok()?;
    server.newest_except(known)
}
