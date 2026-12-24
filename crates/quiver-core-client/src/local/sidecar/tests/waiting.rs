use std::fmt::Debug;
use std::future::Future;
use std::pin::{pin, Pin};

use crate::local::sidecar::testing::Computer;
use crate::local::sidecar::SidecarManager;

pub async fn goes_on_until<T: Debug>(
    signal: impl Future<Output = ()>,
    waiting: &mut Pin<&mut impl Future<Output = T>>,
) {
    tokio::select! {
        biased;
        ended = waiting => panic!("{ended:?}"),
        () = signal => {}
    }
}

pub async fn still_waits_after(
    looks: usize,
    computer: &Computer,
    sidecar: &SidecarManager,
) {
    let mut starting = pin!(sidecar.ensure_running());
    goes_on_until(computer.is_looked_at(looks), &mut starting).await;
}
