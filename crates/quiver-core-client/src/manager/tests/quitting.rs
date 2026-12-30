use tokio::time::Instant;

use super::*;
use crate::local::{Computer, Socket};

#[tokio::test(start_paused = true)]
async fn quitting_on_a_remote_never_forgets_the_core_of_this_computer() {
    for (at_the_end, kills) in [(Socket::Answers, 0), (Socket::Silent, 1)] {
        let computer = Arc::new(Computer::without_a_core());
        let local = LocalConnection::on(&computer);
        let harness = harness_on(Box::new(local.clone()), local, None);
        let manager = harness.manager;
        manager.start().await;
        knows(&manager, "lab");
        computer.now(Socket::Silent);
        let lab = StubConnection::boxed_of_kind("lab", ConnectionKind::Remote);
        manager.switch_to("lab", async { Ok(lab) }).await.unwrap();
        let ours = computer.ours();
        assert_eq!(ours.kills(), 0);

        computer.now(at_the_end);
        manager.shutdown().await;

        assert_eq!(ours.kills(), kills);
    }
}

#[tokio::test(start_paused = true)]
async fn quitting_on_this_computer_asks_its_core_for_ten_seconds_and_not_for_twenty() {
    let computer = Arc::new(Computer::whose_core_starts_slowly());
    let local = LocalConnection::on(&computer);
    let manager = harness_on(Box::new(local.clone()), local, None).manager;
    manager.start().await;
    let begun = Instant::now();

    manager.shutdown().await;

    assert_eq!(begun.elapsed().as_secs(), 10);
    assert_eq!(computer.ours().kills(), 0);
}
