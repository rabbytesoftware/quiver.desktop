use super::*;

pub(super) fn minecraft(entry: &ArrowEntry) -> ArrowDetail {
    let methods = vec![
        method(
            "start",
            "Start the server",
            &[ArrowState::Ready],
            start_steps(),
        ),
        method(
            "stop",
            "Stop the server",
            &[ArrowState::Running],
            vec![
                run("Save world", "rcon-cli save-all", "30s"),
                signal("Signal process", SignalKind::Graceful, "10s"),
                run(
                    "Await exit",
                    "while kill -0 {{pid}} 2>/dev/null; do sleep 1; done",
                    "30s",
                ),
            ],
        ),
        method(
            "backup",
            "Snapshot the world directory",
            &[ArrowState::Ready, ArrowState::Running],
            vec![
                run("Freeze world", "rcon-cli save-off", "30s"),
                run(
                    "Copy region files",
                    "cp -r {{workdir}}/world {{backup_dir}}/world-{{timestamp}}",
                    "30s",
                ),
                run(
                    "Compress",
                    "tar -czf {{backup_dir}}/world-{{timestamp}}.tar.gz {{backup_dir}}/world-{{timestamp}}",
                    "30s",
                ),
            ],
        ),
        method(
            "rcon",
            "Open a remote console session",
            &[ArrowState::Running],
            vec![
                run("Connect", "nc {{host}} 25575", "30s"),
                run(
                    "Authenticate",
                    "rcon-cli --password {{RCON_PASSWORD}} login",
                    "30s",
                ),
            ],
        ),
    ];
    let mut d = generic(
        entry,
        vec![target(
            &quiver_platform::platform_key(),
            (4., 8., 40.),
            methods,
        )],
    );
    d.readme = Some(readme_from_environment().unwrap_or_else(|| MINECRAFT_README.into()));
    d.channels = channels();
    d.netbridge = vec![
        port("game", PortProtocol::Tcp, 25565, true),
        port("rcon", PortProtocol::Tcp, 25575, false),
    ];
    d.dependencies = vec![ArrowDependency {
        namespace: "github.com/rabbyte/nats@v2.10.24".into(),
        dep_type: DependencyType::Tool,
    }];
    let mut max_players = variable(
        "MAX_PLAYERS",
        "Maximum concurrent players",
        VariableType::Number,
        Some("20"),
    );
    max_players.min = Some(1.);
    max_players.max = Some(200.);
    let mut difficulty = variable(
        "DIFFICULTY",
        "World difficulty",
        VariableType::Select,
        Some("normal"),
    );
    difficulty.values = Some(
        ["peaceful", "easy", "normal", "hard"]
            .map(String::from)
            .to_vec(),
    );
    d.variables = vec![
        variable(
            "MOTD",
            "Message shown in the server list",
            VariableType::String,
            Some("A Quiver server"),
        ),
        max_players,
        difficulty,
        variable(
            "ONLINE_MODE",
            "Verify players against Mojang auth",
            VariableType::Boolean,
            Some("true"),
        ),
        secret("RCON_PASSWORD", "Password for remote console access"),
    ];
    let mut run = active(
        "start",
        Some(48213),
        &start_steps(),
        &[StepStatus::Completed; 3],
    );
    run.variables = BTreeMap::from([
        ("MOTD".into(), "A Quiver server".into()),
        ("MAX_PLAYERS".into(), "20".into()),
        ("DIFFICULTY".into(), "normal".into()),
        ("ONLINE_MODE".into(), "true".into()),
    ]);
    d.active_run = Some(run);
    d
}

pub(super) fn valheim(entry: &ArrowEntry) -> ArrowDetail {
    let mut d = generic(
        entry,
        vec![target(
            "linux/amd64",
            (4., 8., 20.),
            vec![method(
                "start",
                "Start the server",
                &[ArrowState::Ready],
                start_steps(),
            )],
        )],
    );
    d.netbridge = vec![port("game", PortProtocol::Udp, 2456, true)];
    d.channels = vec![
        ArrowChannel {
            name: "stable".into(),
            kind: ChannelKind::Ordered,
            latest: "v0.218.15".into(),
            count: Some(2),
            members: Some(vec!["v0.218.15".into(), "v0.217.46".into()]),
        },
        moving("last_version_before_the_ashlands_with_crossplay_and_every_mod"),
    ];
    d.variables = vec![
        variable(
            "WORLD_NAME",
            "Name of the world to load or create",
            VariableType::String,
            Some("Dedicated"),
        ),
        secret("SERVER_PASSWORD", "Password required to join"),
    ];
    d
}

pub(super) fn factorio(entry: &ArrowEntry) -> ArrowDetail {
    let mut d = standard(entry);
    let steps = install_steps();
    let mut failed = progress(
        &steps,
        &[
            StepStatus::Completed,
            StepStatus::Completed,
            StepStatus::Failed,
            StepStatus::Pending,
            StepStatus::Pending,
        ],
    );
    failed[2].error = Some("checksum mismatch: expected sha256:9f2c…, got sha256:41ab…".into());
    d.last_return = Some(last_return("install", Outcome::Failed, failed));
    d
}
fn elsewhere() -> Vec<&'static str> {
    let host = quiver_platform::platform_key();
    let host_os = host.split('/').next().unwrap_or_default().to_owned();
    ["linux/amd64", "windows/amd64", "darwin/arm64"]
        .into_iter()
        .filter(|p| !p.starts_with(&format!("{host_os}/")))
        .take(2)
        .collect()
}

pub(super) fn terraria(entry: &ArrowEntry) -> ArrowDetail {
    let mut d = generic(
        entry,
        elsewhere()
            .into_iter()
            .map(|platform| target(platform, (2., 4., 10.), default_methods()))
            .collect(),
    );
    d.netbridge = vec![port("game", PortProtocol::Tcp, 7777, true)];
    d.available = Some(AvailableVersion {
        reference: "v1.4.5.0".into(),
        commit: "7c0de5a1b2c3d4e5f60718293a4b5c6d7e8f9012".into(),
    });
    d.outdated = true;
    d
}

pub(super) fn pixelmon(entry: &ArrowEntry) -> ArrowDetail {
    let mut d = generic(
        entry,
        vec![target(
            &quiver_platform::platform_key(),
            (1., 1., 6.),
            vec![],
        )],
    );
    d.last_return = Some(last_return(
        "install",
        Outcome::Success,
        all_completed(&install_steps()),
    ));
    d
}

pub(super) fn postgres(entry: &ArrowEntry) -> ArrowDetail {
    let mut d = standard(entry);
    d.netbridge = vec![port("sql", PortProtocol::Tcp, 5432, true)];
    d.variables = vec![
        variable(
            "POSTGRES_USER",
            "Superuser name",
            VariableType::String,
            Some("quiver"),
        ),
        secret("POSTGRES_PASSWORD", "Superuser password"),
    ];
    d.last_return = Some(last_return(
        "install",
        Outcome::Success,
        all_completed(&install_steps()),
    ));
    d
}

pub(super) fn redis(entry: &ArrowEntry) -> ArrowDetail {
    use StepStatus::*;
    let mut d = standard(entry);
    d.active_run = Some(active(
        "install",
        None,
        &install_steps(),
        &[Completed, Running, Pending, Pending, Pending],
    ));
    d
}

pub(super) fn caddy(entry: &ArrowEntry) -> ArrowDetail {
    use StepStatus::*;
    let mut d = standard(entry);
    d.active_run = Some(active(
        "update",
        None,
        &update_steps(),
        &[Completed, Running, Pending, Pending],
    ));
    d
}

pub(super) fn grafana(entry: &ArrowEntry) -> ArrowDetail {
    use StepStatus::*;
    let mut d = standard(entry);
    d.active_run = Some(active("stop", None, &stop_steps(), &[Running, Pending]));
    d
}

pub(super) fn nats(entry: &ArrowEntry) -> ArrowDetail {
    use StepStatus::*;
    let mut d = standard(entry);
    d.active_run = Some(active("stop", None, &stop_steps(), &[Completed, Running]));
    d.dependents = vec!["github.com/rabbyte/minecraft@v1.21.4".into()];
    d
}

pub(super) fn on_every_system(entry: &ArrowEntry) -> ArrowDetail {
    let systems = ["linux/amd64", "darwin/arm64", "windows/amd64"];
    let targets = systems.map(|system| target(system, (2., 4., 10.), default_methods()));
    let mut d = generic(entry, targets.into());
    d.variables = long_variables();
    d.channels = vec![moving("every-version-that-has-been-tested-on-all-systems")];
    d.selector = d.channels[0].name.clone();
    d.selector_kind = SelectorKind::Channel;
    d.resolved_ref = d.channels[0].latest.clone();
    d.dependencies = vec![ArrowDependency {
        namespace:
            "github.com/rabbyte/a-tool-that-unpacks-everything-this-one-arrow-ever-needs@stable"
                .into(),
        dep_type: DependencyType::Tool,
    }];
    d.dependents = vec![
        "github.com/rabbyte/another-very-long-repository-name-that-needs-this-one@v1.0.0".into(),
    ];
    d
}

fn moving(name: &str) -> ArrowChannel {
    ArrowChannel {
        name: name.into(),
        kind: ChannelKind::Pointer,
        latest: format!("{name}-2026.12.23"),
        count: None,
        members: None,
    }
}

fn long_variables() -> Vec<ArrowVariable> {
    let mut channel = variable(
        "RELEASE_CHANNEL",
        "Which versions are offered, and how long each of them is kept after a newer one is out",
        VariableType::Select,
        Some("every version, also the ones that are built each night"),
    );
    channel.values = channel.default.clone().map(|only| vec![only]);
    vec![
        variable(
            "FOLDER_FOR_EVERYTHING_THAT_IS_DOWNLOADED",
            "The folder that takes every file this arrow downloads, unpacks or builds, on any of the systems it runs on",
            VariableType::String,
            Some("/srv/quiver/arrows/github.com/rabbyte/a-very-long-repository-name-for-one-arrow/downloads"),
        ),
        channel,
        variable(
            "SECONDS_BEFORE_A_REQUEST_IS_GIVEN_UP",
            "How long a request waits for an answer before it is given up and asked again on the next mirror",
            VariableType::Number,
            Some("86400"),
        ),
        secret(
            "ACCESS_TOKEN",
            "Read with every request, and never written into a log, a manifest or anything else that others could see",
        ),
    ]
}
