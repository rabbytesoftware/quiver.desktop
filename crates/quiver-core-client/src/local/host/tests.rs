use super::*;

const DEV_CHECKOUT: &str = "/Users/dev/quiver.desktop";

#[test]
fn a_debug_build_scopes_home_under_the_checkout_it_was_built_from() {
    assert_eq!(
        dev_quiver_home("/Users/dev/quiver.desktop", true),
        Some(std::path::PathBuf::from(
            "/Users/dev/quiver.desktop/.quiver"
        ))
    );
}

#[test]
fn a_release_build_never_overrides_the_real_home() {
    assert_eq!(dev_quiver_home("/Users/dev/quiver.desktop", false), None);
}

#[cfg(unix)]
#[test]
fn unix_host_arg_is_the_bare_default_scheme_in_production() {
    assert_eq!(
        LocalHost::Unix("/x/y.sock".into()).host_arg(false),
        "unix://"
    );
}

#[cfg(unix)]
#[test]
fn unix_host_arg_is_the_explicit_short_override_in_a_dev_build() {
    assert_eq!(
        LocalHost::Unix("/tmp/quiver-dev-abc123.sock".into()).host_arg(true),
        "unix:///tmp/quiver-dev-abc123.sock"
    );
}

#[cfg(windows)]
#[test]
fn pipe_host_arg_names_the_pipe_explicitly() {
    assert_eq!(
        LocalHost::Pipe("quiver".into()).host_arg(false),
        "npipe://quiver"
    );
    assert_eq!(
        LocalHost::Pipe("quiver-dev-abc123".into()).host_arg(true),
        "npipe://quiver-dev-abc123"
    );
}

#[cfg(windows)]
#[test]
fn dev_pipe_name_is_none_in_a_release_build() {
    assert_eq!(dev_pipe_name("C:\\dev\\quiver.desktop", false), None);
}

#[cfg(windows)]
#[test]
fn dev_pipe_name_is_stable_per_checkout_and_distinct_between_them() {
    let a = "C:\\dev\\quiver.desktop-a";
    let b = "C:\\dev\\quiver.desktop-b";
    assert_eq!(dev_pipe_name(a, true), dev_pipe_name(a, true));
    assert_ne!(dev_pipe_name(a, true), dev_pipe_name(b, true));
}

#[cfg(windows)]
#[test]
fn dev_pipe_name_never_collides_with_the_shipped_name() {
    let name = dev_pipe_name("C:\\dev\\quiver.desktop", true).unwrap();
    assert_ne!(name, LOCAL_PIPE_NAME);
    assert!(name.starts_with("quiver-dev-"), "got {name:?}");
}

#[cfg(unix)]
#[test]
fn dev_socket_override_is_none_in_a_release_build() {
    assert_eq!(
        dev_socket_override("/Users/dev/quiver.desktop", false),
        None
    );
}

#[cfg(unix)]
#[test]
fn dev_socket_override_is_the_same_path_for_the_same_checkout() {
    let manifest_dir = "/Users/dev/quiver.desktop";
    assert_eq!(
        dev_socket_override(manifest_dir, true),
        dev_socket_override(manifest_dir, true)
    );
}

#[cfg(unix)]
#[test]
fn dev_socket_override_differs_between_checkouts() {
    assert_ne!(
        dev_socket_override("/Users/dev/quiver.desktop-a", true),
        dev_socket_override("/Users/dev/quiver.desktop-b", true)
    );
}

#[cfg(unix)]
#[test]
fn dev_socket_override_stays_well_under_the_unix_socket_path_limit() {
    let long_manifest_dir = "/Users/char2cs/.crowbar/projects/cb81ea03-54b7-4093-8bdd-fdd6b183e91d/github.com/rabbytesoftware/quiver.desktop/feature/remote-control/worktree";
    let path = dev_socket_override(long_manifest_dir, true).expect("must override in a dev build");
    assert!(
        path.to_string_lossy().len() < 100,
        "got a {}-byte path, too close to sockaddr_un's ~104-byte limit: {path:?}",
        path.to_string_lossy().len()
    );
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
