use super::*;
use crate::arrow_details::banner::example_game::*;
use crate::arrow_details::banner::{action_row, Action};
use crate::arrow_details::channel::{ChannelFacts, ChannelKind, ChannelSelection};
use crate::arrow_details::removal::Removal;
use crate::arrow_details::version::SwitchAffordance;
use crate::domain::{
    AcceptedType, ArrowDependency, ArrowDetail, ArrowEntry, ArrowState, DependencyType, Extends,
    Usage,
};
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::Translator;
use ArrowState as S;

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
    let own = ArrowDetail {
        namespace: "github.com/rabbytesoftware/quiver.core@stable".into(),
        ..plain.clone()
    };
    for (detail, entries, expected) in [
        (needing_docker(), &library[..], T::ALL.to_vec()),
        (plain, &library[..1], vec![T::General, T::Version]),
        (browsed, &[][..], vec![T::Variables]),
        (own, &[][..], vec![T::General]),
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
        installed_at: Some("2026-12-17T10:00:00Z".into()),
        last_used_at: Some("not a date".into()),
        installed_commit: "0123456789abcdef".into(),
        ..game(S::Ready)
    };
    let usage = Usage {
        bytes: 1_300_000_000,
        files: 1234,
        ..Usage::default()
    };
    let read = |usage| {
        InfoLine::all_of(&detail, usage)
            .into_iter()
            .map(|line| (line.label, line.value))
            .collect::<Vec<_>>()
    };
    let known = [
        (keys::INSTALLED, "Dec 17, 2026".to_string()),
        (keys::COMMIT, "0123456".to_string()),
    ];
    assert_eq!(read(None), known);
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
        let management = Management::of(&docker, None, &[entry(GAME, "Game", state)]);
        assert_eq!(
            management,
            Some(Management {
                removals: vec![Removal::RemoveFromLibrary, Removal::Uninstall],
                used_by,
            })
        );
        let management = management.unwrap();
        assert!(management.is_possible(Removal::RemoveFromLibrary));
        assert_eq!(management.is_possible(Removal::Uninstall), is_possible);
    }
    let kept = ArrowDetail {
        state: S::Absent,
        ..docker
    };
    let leaving = Management::of(&kept, None, &[entry(GAME, "Game", S::Ready)]).unwrap();
    assert_eq!(leaving.removals, [Removal::RemoveFromLibrary]);
    assert_eq!(Management::of(&game(S::Running), None, &[]), None);
}

#[test]
fn an_extension_offers_what_its_state_allows() {
    let library = |state| [entry(GAME, "Game", S::Ready), theme(state)];
    for (state, button, can_uninstall, has_state) in [
        (S::Absent, Some(Action::Install), false, false),
        (S::Outdated, Some(Action::Update), true, false),
        (S::Ready, None, true, false),
        (S::Installing, None, false, true),
        (S::Running, None, false, true),
    ] {
        let lines = ExtensionLine::all_of(&library(state), GAME);
        assert_eq!(lines.len(), 1);
        let line = &lines[0];
        assert_eq!(line.button, button, "{state:?}");
        assert_eq!(line.can_uninstall, can_uninstall, "{state:?}");
        assert_eq!(line.state.is_some(), has_state, "{state:?}");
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

#[test]
fn an_update_is_offered_only_while_the_banner_offers_it() {
    let downloads = HostDownloads::default();
    for (detail, label, can_update) in [
        (game(S::Ready), keys::UP_TO_DATE, false),
        (with_update(S::Outdated), keys::UPDATE_AVAILABLE, true),
        (with_update(S::Running), keys::UPDATE_AVAILABLE, false),
    ] {
        let row = action_row(&detail, &downloads, PLATFORM, &Translator::default());
        assert_eq!(
            UpdateStatus::of(&detail, &row),
            UpdateStatus { label, can_update }
        );
    }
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
