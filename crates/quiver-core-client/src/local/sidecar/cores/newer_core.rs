use std::future::Future;
use std::path::{Path, PathBuf};

fn is_as_new(
    installed: Option<u32>,
    bundled: Option<u32>,
) -> bool {
    let both = installed.zip(bundled);
    both.is_some_and(|(installed, bundled)| installed >= bundled)
}

fn told(number: Option<u32>) -> String {
    number.map_or_else(|| "unknown".to_owned(), |number| number.to_string())
}

pub(super) async fn newer_core<Asked: Future<Output = Option<u32>>>(
    installed: PathBuf,
    bundled: PathBuf,
    build_of: impl Fn(&Path) -> Asked,
) -> PathBuf {
    let (own, brought) = tokio::join!(build_of(&installed), build_of(&bundled));
    let (which, program) = match is_as_new(own, brought) {
        true => ("self-installed", installed),
        false => ("bundled", bundled),
    };
    log::info!(
        "[local] using the {which} quiver.core at {}: self-installed build {}, bundled build {}",
        program.display(),
        told(own),
        told(brought)
    );
    program
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_self_installed_core_runs_only_when_it_is_known_to_be_as_new() {
        for (own, brought, chosen) in [
            (Some(257), Some(185), "own"),
            (Some(185), Some(185), "own"),
            (Some(184), Some(185), "brought"),
            (None, Some(185), "brought"),
            (Some(257), None, "brought"),
            (None, None, "brought"),
        ] {
            let build_of = |program: &Path| {
                let number = if program == Path::new("own") {
                    own
                } else {
                    brought
                };
                async move { number }
            };
            let program = newer_core("own".into(), "brought".into(), build_of).await;
            assert_eq!(program, Path::new(chosen), "{own:?} {brought:?}");
        }
    }
}
