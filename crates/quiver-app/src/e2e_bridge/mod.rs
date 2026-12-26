#[cfg(feature = "e2e-bridge")]
mod live;
#[cfg(feature = "e2e-bridge")]
pub use live::{
    attach, frame_painted, logged, settle_marker, signal, state_changed, window_closed,
};

#[cfg(not(feature = "e2e-bridge"))]
mod stub;
#[cfg(not(feature = "e2e-bridge"))]
pub use stub::{frame_painted, logged, signal, state_changed, window_closed};
