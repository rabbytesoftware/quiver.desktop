use super::*;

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
