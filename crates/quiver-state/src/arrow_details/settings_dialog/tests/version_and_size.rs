use super::*;

#[test]
fn a_switch_to_a_channel_names_the_version_it_goes_to_as_well() {
    let detail = ArrowDetail {
        selector: "v1".into(),
        resolved_ref: "v1".into(),
        ..game(S::Ready)
    };
    let mut picked = ChannelSelection::seed("v1", channels());
    picked.select_version("v2");
    let tr = Translator::default();
    let panel = VersionPanel::of(&detail, SwitchAffordance::Enabled, &picked, &tr);
    let wanted = VersionPanel {
        following: "v1".into(),
        can_pick: true,
        target: Some("stable".into()),
        note: Some("Game v1 becomes Game v2 · stable. Its folder and its data stay.".into()),
        older: None,
    };
    assert_eq!(panel, wanted);
}

#[test]
fn an_arrow_that_is_not_installed_has_no_size() {
    let usage = Usage {
        bytes: 2_000,
        ..Usage::default()
    };
    let detail = ArrowDetail {
        usage: Some(usage),
        ..game(S::Absent)
    };
    let input = SettingsInput {
        offset_ms: |_| 0,
        host: HOST,
        detail: &detail,
        fresh_usage: detail.usage.as_ref(),
        entries: &[],
        downloads: &HostDownloads::default(),
        tries: &Tries::default(),
        dependents: &BTreeMap::new(),
        has_allowed: false,
        is_leaving: false,
        removals: &BTreeMap::new(),
    };
    let info = SettingsModel::of(&input, &Translator::default()).info;
    let sizes = [keys::SIZE, keys::FILES];
    assert_eq!(info.iter().find(|line| sizes.contains(&line.label)), None);
}
