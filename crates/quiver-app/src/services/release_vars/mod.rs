mod build_info;
mod native_release_source;
mod release_source;

use quiver_state::arrow_details::release_variables::{
    release_variables, ReleaseFailure, ReleaseResolveErrorKind,
};

pub use build_info::BuildInfo;
pub use native_release_source::NativeReleaseSource;
pub use release_source::ReleaseSource;

pub async fn asset_variables(
    source: &dyn ReleaseSource,
    tag: Option<&str>,
    platform: &str,
) -> Result<Vec<(String, String)>, ReleaseFailure> {
    let asset = source
        .resolve_release_asset(tag, platform)
        .await
        .map_err(|e| ReleaseFailure {
            kind: ReleaseResolveErrorKind::parse(e.kind()).unwrap_or(ReleaseResolveErrorKind::Http),
            detail: e.detail().to_owned(),
        })?;
    release_variables(
        &asset.name,
        &asset.tag,
        &asset.url,
        asset.checksum.as_deref().unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use quiver_release::ResolvedAsset;

    use super::*;

    const HOST: &str = "windows/amd64";

    struct Fake {
        reply: Mutex<Option<Result<ResolvedAsset, quiver_release::Error>>>,
        asked: Mutex<Vec<(Option<String>, String)>>,
    }

    impl Fake {
        fn new(reply: Result<ResolvedAsset, quiver_release::Error>) -> Self {
            Self {
                reply: Mutex::new(Some(reply)),
                asked: Mutex::default(),
            }
        }
    }

    #[async_trait]
    impl ReleaseSource for Fake {
        async fn resolve_release_asset(
            &self,
            tag: Option<&str>,
            platform: &str,
        ) -> Result<ResolvedAsset, quiver_release::Error> {
            self.asked
                .lock()
                .unwrap()
                .push((tag.map(str::to_owned), platform.to_owned()));
            self.reply.lock().unwrap().take().unwrap()
        }

        fn build_info(&self) -> BuildInfo {
            BuildInfo::baked()
        }
    }

    fn asset(checksum: Option<&str>) -> ResolvedAsset {
        ResolvedAsset {
            tag: "stable-26.5".into(),
            name: "quiver.tar.gz".into(),
            url: "https://example.test/quiver.tar.gz".into(),
            checksum: checksum.map(str::to_owned),
        }
    }

    #[tokio::test]
    async fn quivers_own_row_gets_the_url_and_the_checksum_for_the_tag_and_the_host() {
        let source = Fake::new(Ok(asset(Some("ab12"))));
        let vars = asset_variables(&source, Some("stable-26.5"), HOST)
            .await
            .unwrap();
        assert_eq!(
            vars,
            vec![
                (
                    "QUIVER_RELEASE_ASSET_URL".to_string(),
                    "https://example.test/quiver.tar.gz".to_string()
                ),
                ("QUIVER_RELEASE_CHECKSUM".to_string(), "ab12".to_string()),
            ]
        );
        assert_eq!(
            *source.asked.lock().unwrap(),
            vec![(Some("stable-26.5".to_string()), HOST.to_string())]
        );
    }

    #[tokio::test]
    async fn an_asset_without_a_published_checksum_is_refused_not_installed_anyway() {
        let source = Fake::new(Ok(asset(None)));
        let failure = asset_variables(&source, None, HOST).await.unwrap_err();
        assert_eq!(failure.kind, ReleaseResolveErrorKind::Unverifiable);
    }

    #[tokio::test]
    async fn a_resolver_failure_keeps_its_kind_and_detail() {
        let source = Fake::new(Err(quiver_release::Error::RateLimited("slow down".into())));
        let failure = asset_variables(&source, None, HOST).await.unwrap_err();
        assert_eq!(failure.kind, ReleaseResolveErrorKind::RateLimited);
        assert_eq!(failure.detail, "slow down");
    }

    #[test]
    fn an_unstamped_build_reports_no_tag_and_no_label() {
        let info = NativeReleaseSource::new().build_info();
        assert_eq!(info.tag, None);
        assert_eq!(info.stamp.label, None);
    }
}
