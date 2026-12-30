use super::app::App;
use super::arrows::wait_arrow;
use super::core_update::daemons;
use super::daemon::Daemon;
use super::env::{required, Env};
use super::events::process_end::end_of;
use super::events::wait::{within, SHORT};
use super::home::Home;
use super::lifecycle::{execute, install};
use super::procs::alive;

pub struct LeftRunning {
    pub core: Daemon,
    pub namespace: String,
    pub identity: String,
    pub pid: u32,
    pub home: Home,
    pub env: Env,
}

impl LeftRunning {
    pub async fn start(scenario: &str) -> Self {
        let env = Env::load(scenario);
        let namespace = required("QUIVER_E2E_FIXTURE_NS");
        let home = Home::fresh(&env, scenario);
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let core = Daemon::unix(home.socket());
        let identity = install(&core, &namespace).await;
        execute(&core, &identity).await;
        let running = wait_arrow(&core, &identity, "running", |arrow| arrow.pid().is_some());
        let pid = running.await.pid().expect("its process");

        let cores = daemons();
        assert_eq!(cores.len(), 1, "{cores:?}");
        app.quit().await;
        within("Core to end", SHORT, end_of(cores[0])).await;
        assert!(alive(pid), "the arrow ended with Core");
        Self {
            core,
            namespace,
            identity,
            pid,
            home,
            env,
        }
    }
}
