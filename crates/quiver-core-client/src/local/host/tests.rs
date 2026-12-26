use super::*;

const DEV_CHECKOUT: &str = "/Users/dev/quiver.desktop";
const ANOTHER_CHECKOUT: &str = "/Users/dev/quiver.desktop-b";
#[cfg(unix)]
const LONGEST_SOCKET_PATH: usize = 100;

#[test]
fn a_debug_build_scopes_home_under_the_checkout_it_was_built_from() {
    let home = dev_quiver_home(DEV_CHECKOUT);
    assert_eq!(home, Path::new(DEV_CHECKOUT).join(".quiver"));
}

#[cfg(unix)]
#[test]
fn unix_host_arg_is_the_bare_default_scheme_in_production() {
    let host = LocalHost::Unix("/x/y.sock".into());
    assert_eq!(host.address_core_would_take(), "unix://");
}

#[cfg(unix)]
#[test]
fn a_release_build_has_the_socket_in_the_real_home() {
    let LocalHost::Unix(path) = local_host(None);
    assert!(path.ends_with("/.quiver/quiver.sock"), "{path}");
}

#[cfg(unix)]
#[test]
fn unix_host_arg_is_the_explicit_short_override_in_a_dev_build() {
    let host = LocalHost::Unix("/tmp/quiver-dev-abc123.sock".into());
    assert_eq!(host.address(), "unix:///tmp/quiver-dev-abc123.sock");
}

#[cfg(windows)]
#[test]
fn pipe_host_arg_names_the_pipe_explicitly() {
    for name in ["quiver", "quiver-dev-abc123"] {
        let host = LocalHost::Pipe(name.into());
        let address = format!("npipe://{name}");
        assert_eq!(host.address(), address);
        assert_eq!(host.address_core_would_take(), address);
    }
}

#[cfg(windows)]
#[test]
fn a_shipped_build_has_the_pipe_of_core_and_a_dev_build_never_does() {
    assert_eq!(local_host(None), LocalHost::Pipe("quiver".into()));
    assert_ne!(local_host(Some(DEV_CHECKOUT)), local_host(None));
}

#[test]
fn every_checkout_has_an_address_of_its_own() {
    assert_ne!(
        local_host(Some(DEV_CHECKOUT)),
        local_host(Some(ANOTHER_CHECKOUT))
    );
}

#[cfg(unix)]
#[test]
fn dev_socket_override_stays_well_under_the_unix_socket_path_limit() {
    let long = "/Users/char2cs/.crowbar/projects/cb81ea03-54b7-4093-8bdd-fdd6b183e91d/github.com/rabbytesoftware/quiver.desktop/feature/remote-control/worktree";
    let host = local_host(Some(long));
    let LocalHost::Unix(path) = &host;
    assert!(path.len() < LONGEST_SOCKET_PATH, "{path}");
}

#[test]
fn the_local_daemon_address_is_the_same_on_every_construction() {
    assert_eq!(
        local_host(Some(DEV_CHECKOUT)),
        local_host(Some(DEV_CHECKOUT)),
        "a local address that changes per construction spawns a daemon per \
			 construction and orphans the last one"
    );
}

#[test]
fn the_local_daemon_address_is_the_documented_one_for_this_platform() {
    let host = local_host(Some(DEV_CHECKOUT));
    #[cfg(unix)]
    assert!(
        matches!(&host, LocalHost::Unix(p) if p.contains("quiver-dev-") && p.ends_with(".sock")),
        "unix addresses the dev-scoped override under test; got {host:?}"
    );
    #[cfg(windows)]
    assert!(
        matches!(&host, LocalHost::Pipe(n) if n.starts_with("quiver-dev-")),
        "windows addresses the dev-scoped pipe under test; got {host:?}"
    );
}
