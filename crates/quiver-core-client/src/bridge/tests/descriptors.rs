use std::process::Command;

use super::*;

const TEST: &str =
    "bridge::tests::descriptors::a_connection_the_daemon_closes_gives_its_descriptor_back";
const COUNTS: &str = "QUIVER_TEST_COUNTS_DESCRIPTORS";
const CLOSES: usize = 200;

fn open_descriptors() -> usize {
    std::fs::read_dir("/dev/fd").unwrap().count()
}

fn run_in_a_process_of_its_own() {
    let run = Command::new(std::env::current_exe().unwrap())
        .args([TEST, "--exact", "--nocapture"])
        .env(COUNTS, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    let complained = String::from_utf8_lossy(&run.stderr);
    let has_counted = run.status.success() && said.contains("1 passed");
    assert!(has_counted, "{said}{complained}");
}

async fn count_after_every_close() -> Vec<usize> {
    let (listener, transport) = listening().await;
    let manager = WsBridgeManager::new();
    let mut counts = Vec::with_capacity(CLOSES);
    for i in 0..CLOSES {
        let (closed, is_closed) = oneshot::channel();
        let opened = open_bridge(
            &transport,
            format!("c{i}"),
            "/v0/x".to_string(),
            sentinel_sink(closed),
            &manager,
        );
        let (opened, ()) = tokio::join!(opened, accept_then_close(&listener));
        opened.unwrap();
        is_closed.await.unwrap();
        counts.push(open_descriptors());
    }
    counts
}

#[test]
fn a_connection_the_daemon_closes_gives_its_descriptor_back() {
    if std::env::var_os(COUNTS).is_none() {
        run_in_a_process_of_its_own();
        return;
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let counts = runtime.block_on(count_after_every_close());
    assert_eq!(counts, vec![counts[0]; CLOSES]);
}
