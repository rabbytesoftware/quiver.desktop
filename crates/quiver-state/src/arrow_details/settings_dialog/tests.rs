mod version_and_size;

use std::collections::BTreeMap;

use super::*;
use crate::arrow_details::banner::example_game::*;
use crate::arrow_details::banner::Action;
use crate::arrow_details::channel::{ChannelFacts, ChannelKind, ChannelSelection};
use crate::arrow_details::page::NoticeAction;
use crate::arrow_details::removal::Removal;
use crate::arrow_details::tries::{Tried, Tries, TryEnd, TryFailure};
use crate::arrow_details::version::SwitchAffordance;
use crate::domain::{
    AcceptedType, ArrowDependency, ArrowDetail, ArrowEntry, ArrowState, DependencyType,
    DownloadJob, DownloadQueue, DownloadStage, DownloadVerb, Extends, LastReturn, Outcome, Usage,
};
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::{arrow, arrow_settings as keys, downloads};
use crate::i18n::Translator;
use ArrowState as S;

const HOST: &str = "local";
const MAC: &str = "darwin/arm64";
const DOCKER: &str = "github.com/acme/docker@stable";

fn entry(
    namespace: &str,
    name: &str,
    state: ArrowState,
) -> ArrowEntry {
    ArrowEntry {
        namespace: namespace.into(),
        name: name.into(),
        state,
        ..ArrowEntry::default()
    }
}

fn theme(state: ArrowState) -> ArrowEntry {
    ArrowEntry {
        extends: Some(Extends {
            namespace: "github.com/acme/game".into(),
            extension_type: "theme".into(),
        }),
        ..entry("github.com/acme/dusk@stable", "Dusk", state)
    }
}

fn needing_docker() -> ArrowDetail {
    ArrowDetail {
        dependencies: vec![ArrowDependency {
            namespace: DOCKER.into(),
            dep_type: DependencyType::Service,
        }],
        ..game(S::Ready)
    }
}

#[test]
fn a_section_is_there_only_when_it_has_something_to_show() {
    use SettingsSection as T;
    let library = [entry(GAME, "Game", S::Ready), theme(S::Ready)];
    let plain = ArrowDetail {
        variables: vec![],
        ..game(S::Ready)
    };
    let browsed = ArrowDetail {
        user_installed: false,
        ..game(S::Absent)
    };
    let needed = ArrowDetail {
        user_installed: false,
        ..game(S::Ready)
    };
    let needed_and_behind = |state| ArrowDetail {
        user_installed: false,
        ..with_update(state)
    };
    let with_version = vec![T::General, T::Variables, T::Version];
    let own = |name: &str| ArrowDetail {
        namespace: format!("github.com/rabbytesoftware/{name}@stable"),
        ..plain.clone()
    };
    let (desktop, core) = (own("quiver.desktop"), own("quiver.core"));
    for (detail, entries, expected) in [
        (needing_docker(), &library[..], T::ALL.to_vec()),
        (plain, &library[..1], vec![T::General, T::Version]),
        (browsed, &[][..], vec![T::Variables]),
        (needed, &[][..], vec![T::General, T::Variables]),
        (needed_and_behind(S::Running), &[][..], with_version.clone()),
        (needed_and_behind(S::Outdated), &[][..], with_version),
        (needed_and_behind(S::Absent), &[][..], vec![T::Variables]),
        (desktop, &[][..], vec![T::General, T::Version]),
        (core, &[][..], vec![T::General, T::Version]),
        (ArrowDetail::default(), &[][..], vec![]),
    ] {
        assert_eq!(settings_sections(&detail, entries), expected);
    }
}

#[test]
fn an_app_names_its_extensions_with_its_own_word_when_it_has_one() {
    let kind = |plural: &str| AcceptedType {
        plural: plural.into(),
        ..AcceptedType::default()
    };
    for (section, accepts, title) in [
        (SettingsSection::Extensions, vec![kind("Mods")], "Mods"),
        (SettingsSection::Extensions, vec![kind("")], "Extensions"),
        (
            SettingsSection::Extensions,
            vec![kind("Mods"), kind("Maps")],
            "Extensions",
        ),
        (SettingsSection::General, vec![kind("Mods")], "General"),
    ] {
        assert_eq!(section.title(&accepts, &Translator::default()), title);
    }
}

#[test]
fn the_facts_on_disk_leave_out_what_core_does_not_know() {
    let detail = ArrowDetail {
        installed_at: Some("2026-12-18T01:00:00Z".into()),
        last_used_at: Some("not a date".into()),
        installed_commit: "0123456789abcdef".into(),
        ..game(S::Ready)
    };
    let usage = Usage {
        bytes: 1_300_000_000,
        files: 1234,
        ..Usage::default()
    };
    let nothing_measured = Usage::default();
    let read = |usage| {
        InfoLine::all_of(&detail, usage, |_| -5 * 3_600_000)
            .into_iter()
            .map(|line| (line.label, line.value))
            .collect::<Vec<_>>()
    };
    let known = [
        (keys::INSTALLED, "Dec 17, 2026".to_string()),
        (keys::COMMIT, "0123456".to_string()),
    ];
    assert_eq!(read(None), known);
    assert_eq!(read(Some(&nothing_measured)), known);
    assert_eq!(
        read(Some(&usage)),
        [
            known[0].clone(),
            (keys::SIZE, crate::downloads::size_text(usage.bytes)),
            (keys::FILES, "1,234".into()),
            known[1].clone(),
        ]
    );
}

#[test]
fn an_arrow_another_installed_one_needs_cannot_be_uninstalled() {
    let docker = ArrowDetail {
        dependents: vec![GAME.into()],
        ..game(S::Ready)
    };
    for (state, used_by, is_possible) in [(S::Ready, 1, false), (S::Absent, 0, true)] {
        let management = Management::all_of(&docker, None, &[entry(GAME, "Game", state)]);
        assert_eq!(
            management,
            [Management {
                removal: Removal::Uninstall,
                used_by,
            }]
        );
        assert_eq!(management[0].is_possible(), is_possible);
    }
    let kept = ArrowDetail {
        state: S::Absent,
        ..docker
    };
    let leaving = Management {
        removal: Removal::RemoveFromLibrary,
        used_by: 0,
    };
    let read = Management::all_of(&kept, None, &[entry(GAME, "Game", S::Ready)]);
    assert_eq!(read, [leaving]);
    assert_eq!(Management::all_of(&game(S::Running), None, &[]), []);
}

fn lines(
    row: ArrowEntry,
    downloads: &HostDownloads,
    tries: &Tries,
    dependents: &[&str],
) -> Vec<ExtensionLine> {
    let dependents = dependents.iter().map(|&needs_it| needs_it.into());
    let dependents = BTreeMap::from([(row.namespace.clone(), dependents.collect())]);
    let (detail, entries) = (game(S::Ready), [entry(GAME, "Game", S::Ready), row]);
    let input = SettingsInput {
        offset_ms: |_| 0,
        host: HOST,
        platform: MAC,
        detail: &detail,
        fresh_usage: None,
        entries: &entries,
        downloads,
        tries,
        dependents: &dependents,
        has_allowed: false,
        is_leaving: false,
        removals: &BTreeMap::new(),
    };
    SettingsModel::of(&input, &Translator::default()).extensions
}

#[test]
fn an_extension_offers_what_its_state_allows() {
    let left = LastReturn {
        method: "install".into(),
        outcome: Outcome::Failed,
        ..LastReturn::default()
    };
    let half_installed = ArrowEntry {
        last_return: Some(left),
        ..theme(S::Absent)
    };
    let free = Some(Management {
        removal: Removal::Uninstall,
        used_by: 0,
    });
    for (row, button, uninstall, state) in [
        (theme(S::Absent), Some(Action::Install), None, None),
        (half_installed, Some(Action::Install), None, None),
        (theme(S::Outdated), Some(Action::Update), free, None),
        (theme(S::Ready), None, free, None),
        (
            theme(S::Installing),
            None,
            None,
            Some(arrow::STATE_INSTALLING),
        ),
        (theme(S::Running), None, None, Some(arrow::STATE_RUNNING)),
    ] {
        let expected = ExtensionLine {
            is_unfit: false,
            entry: row.clone(),
            button,
            uninstall,
            state: state.map(|state| Translator::default().t(state)),
            notice: None,
        };
        let read = lines(row, &HostDownloads::default(), &Tries::default(), &[]);
        assert_eq!(read, [expected]);
    }
}

#[test]
fn an_extension_another_installed_arrow_needs_cannot_be_uninstalled() {
    for (dependents, used_by) in [(&[GAME][..], 1), (&["github.com/acme/other@stable"], 0)] {
        let (downloads, tries) = (HostDownloads::default(), Tries::default());
        let read = lines(theme(S::Ready), &downloads, &tries, dependents);
        let expected = Management {
            removal: Removal::Uninstall,
            used_by,
        };
        assert_eq!(read[0].uninstall, Some(expected));
    }
}

#[test]
fn an_extension_not_made_for_the_host_says_so_beside_an_install_that_is_off() {
    let made_for = |platform: &str, state| ArrowEntry {
        compatible_os: vec![platform.into()],
        ..theme(state)
    };
    for (row, is_unfit, notice) in [
        (
            made_for("linux/amd64", S::Absent),
            true,
            Some("Not made for macOS · arm64"),
        ),
        (made_for(MAC, S::Absent), false, None),
        (theme(S::Absent), false, None),
        (made_for("linux/amd64", S::Outdated), false, None),
    ] {
        let read = lines(
            row.clone(),
            &HostDownloads::default(),
            &Tries::default(),
            &[],
        );
        let line = read[0].notice.as_ref().map(|notice| notice.line.as_str());
        assert_eq!((read[0].is_unfit, line), (is_unfit, notice), "{row:?}");
    }
}

#[test]
fn an_extension_with_a_job_says_where_it_is_and_offers_nothing() {
    for (stage, state) in [
        (DownloadStage::Queued, downloads::STAGE_WAITING),
        (DownloadStage::Downloading, downloads::STAGE_DOWNLOADING),
        (DownloadStage::Installing, downloads::STAGE_UPDATING),
    ] {
        let queue = with_job(theme(S::Outdated), stage);
        let expected = ExtensionLine {
            is_unfit: false,
            entry: theme(S::Outdated),
            button: None,
            uninstall: None,
            state: Some(Translator::default().t(state)),
            notice: None,
        };
        let read = lines(theme(S::Outdated), &queue, &Tries::default(), &[]);
        assert_eq!(read, [expected], "{stage:?}");
    }
}

#[test]
fn an_extension_whose_job_waits_for_its_app_says_so() {
    let mut queue = with_job(theme(S::Outdated), DownloadStage::Installing);
    queue.queue.jobs[0].waiting_for = Some(theme(S::Outdated).namespace);
    let read = lines(theme(S::Outdated), &queue, &Tries::default(), &[]);
    let name = theme(S::Outdated).name;
    assert_eq!(read[0].state, Some(format!("Waiting for {name} to close")));
}

fn with_job(
    row: ArrowEntry,
    stage: DownloadStage,
) -> HostDownloads {
    let job = DownloadJob {
        namespace: row.namespace,
        verb: DownloadVerb::Update,
        stage,
        position: Some(0),
        ..DownloadJob::default()
    };
    HostDownloads {
        queue: DownloadQueue {
            jobs: vec![job],
            ..DownloadQueue::default()
        },
        ..HostDownloads::default()
    }
}

#[test]
fn an_extension_says_in_its_row_what_core_refused() {
    let row = theme(S::Outdated);
    let tries = Tries::default();
    let turn = tries.begin(HOST, &row.namespace, Tried::Uninstall).unwrap();
    turn.end(TryEnd::Failed(TryFailure::Refused(
        "another arrow needs it".into(),
    )));
    let nothing = HostDownloads::default();
    let failed = with_job(row.clone(), DownloadStage::Failed);
    for (downloads, tries, refusal) in [
        (
            &nothing,
            &tries,
            "Couldn't uninstall Dusk: another arrow needs it",
        ),
        (&failed, &Tries::default(), "Couldn't update Dusk"),
    ] {
        let read = lines(row.clone(), downloads, tries, &[]);
        let line = read[0].notice.as_ref().map(|notice| notice.line.as_str());
        assert_eq!(line, Some(refusal));
        assert_eq!(read[0].button, Some(Action::Update));
    }
}

#[test]
fn the_stored_size_shows_until_the_fresh_one_is_read() {
    let usage = |bytes| Usage {
        bytes,
        ..Usage::default()
    };
    let detail = ArrowDetail {
        usage: Some(usage(1_000)),
        ..game(S::Ready)
    };
    let fresh = usage(2_000);
    for (read, bytes) in [(None, 1_000), (Some(&fresh), 2_000)] {
        let input = SettingsInput {
            offset_ms: |_| 0,
            host: HOST,
            platform: "",
            detail: &detail,
            fresh_usage: read,
            entries: &[],
            downloads: &HostDownloads::default(),
            tries: &Tries::default(),
            dependents: &BTreeMap::new(),
            has_allowed: false,
            is_leaving: false,
            removals: &BTreeMap::new(),
        };
        let model = SettingsModel::of(&input, &Translator::default());
        let size = model.info.iter().find(|line| line.label == keys::SIZE);
        let size = size.map(|line| line.value.clone());
        assert_eq!(size, Some(crate::downloads::size_text(bytes)));
    }
}

#[test]
fn dependencies_are_named_as_the_library_names_them() {
    let entries = [entry(DOCKER, "Docker Engine", S::Ready)];
    let line = |name: &str| DependencyLine {
        namespace: DOCKER.into(),
        name: name.into(),
        icon: None,
        kind: Some(keys::SERVICE),
    };
    let detail = needing_docker();
    assert_eq!(
        DependencyLine::depends_on(&detail, &entries),
        [line("Docker Engine")]
    );
    assert_eq!(DependencyLine::depends_on(&detail, &[]), [line("docker")]);
    let docker = ArrowDetail {
        dependents: vec![GAME.into()],
        ..ArrowDetail::default()
    };
    let used_by = DependencyLine::used_by(&docker, &[entry(GAME, "Game", S::Ready)]);
    assert_eq!(used_by[0].name, "Game");
    assert_eq!(used_by[0].kind, None);
}

fn channels() -> Vec<ChannelFacts> {
    vec![ChannelFacts {
        name: "stable".into(),
        kind: ChannelKind::Ordered,
        latest: "v2".into(),
        members: vec!["v2".into(), "v1".into()],
    }]
}

#[test]
fn a_switch_says_what_becomes_what_and_warns_of_older_data() {
    let detail = ArrowDetail {
        selector: "stable".into(),
        resolved_ref: "v2".into(),
        ..game(S::Ready)
    };
    let tr = Translator::default();
    let mut picked = ChannelSelection::seed("stable", channels());
    let panel =
        |picked: &ChannelSelection, affordance| VersionPanel::of(&detail, affordance, picked, &tr);
    let same = VersionPanel {
        following: "v2 · stable".into(),
        can_pick: true,
        ..VersionPanel::default()
    };
    assert_eq!(panel(&picked, SwitchAffordance::Enabled), same);
    picked.select_version("v1");
    assert_eq!(
        panel(&picked, SwitchAffordance::Enabled),
        VersionPanel {
            target: Some("v1".into()),
            note: Some("Game stable becomes Game v1. Its folder and its data stay.".into()),
            older: Some("Data from the newer version may not open.".into()),
            ..same.clone()
        }
    );
    assert_eq!(
        panel(&picked, SwitchAffordance::Disabled),
        VersionPanel {
            can_pick: false,
            ..same
        }
    );
}

#[test]
fn nothing_that_is_being_removed_offers_its_removal() {
    let theme = theme(S::Ready);
    let detail = game(S::Ready);
    let entries = [entry(GAME, "Game", S::Ready), theme.clone()];
    for (removal, state) in [
        (Removal::Uninstall, Some(arrow::STATE_UNINSTALLING)),
        (Removal::RemoveFromLibrary, None),
    ] {
        let input = SettingsInput {
            offset_ms: |_| 0,
            host: HOST,
            platform: "",
            detail: &detail,
            fresh_usage: None,
            entries: &entries,
            downloads: &HostDownloads::default(),
            tries: &Tries::default(),
            dependents: &BTreeMap::new(),
            has_allowed: false,
            is_leaving: true,
            removals: &BTreeMap::from([(theme.namespace.clone(), removal)]),
        };
        let model = SettingsModel::of(&input, &Translator::default());
        assert_eq!(model.management, []);
        let line = &model.extensions[0];
        assert_eq!(
            (line.uninstall, line.state.clone()),
            (None, state.map(|state| Translator::default().t(state)))
        );
    }
}
