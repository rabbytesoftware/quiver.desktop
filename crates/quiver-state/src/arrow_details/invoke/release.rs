use super::attempt::Attempt;
use crate::arrow_details::banner::Action;
use crate::arrow_details::release_variables::{
    install_tag_for, is_self_arrow, update_target, ReleaseFailure, ReleaseResolveErrorKind,
};
use crate::domain::{ArrowChannel, ArrowDetail};
use crate::queries::arrow::fetch_channels;
use crate::queries::fetch_platform;
use crate::Error;

fn followed_tag(
    selector: &str,
    channels: &[ArrowChannel],
) -> String {
    let followed = channels
        .iter()
        .find(|channel| channel.name == selector && !channel.latest.is_empty());
    followed.map_or(selector, |channel| &channel.latest).into()
}

fn unread(err: &Error) -> ReleaseFailure {
    ReleaseFailure {
        kind: ReleaseResolveErrorKind::Http,
        detail: err.without_what_core_said(),
    }
}

fn brings_release(
    action: &Action,
    detail: &ArrowDetail,
) -> bool {
    match action {
        Action::Install | Action::Reinstall | Action::Update => true,
        Action::Switch { .. } => detail.state.is_installed(),
        _ => false,
    }
}

impl Attempt<'_> {
    async fn switched_tag(
        &self,
        selector: &str,
    ) -> Result<String, ReleaseFailure> {
        let namespace = &self.request.namespace;
        let read = fetch_channels(self.api.as_ref(), namespace).await;
        let channels = read.map_err(|err| unread(&err))?;
        Ok(followed_tag(selector, &channels))
    }

    async fn wanted_tag(
        &self,
        detail: &ArrowDetail,
    ) -> Result<Option<String>, ReleaseFailure> {
        let ahead = detail.available.as_ref().map(|v| v.reference.as_str());
        match &self.request.action {
            Action::Update => update_target(&detail.namespace, ahead).map(Some),
            Action::Switch { to } => self.switched_tag(to).await.map(Some),
            _ => Ok(install_tag_for(&detail.resolved_ref).map(str::to_string)),
        }
    }

    async fn platform_of_the_steps(&self) -> Result<String, ReleaseFailure> {
        let known = self.starts.host.platform_of(&self.request.host);
        if let Some(platform) = known {
            return Ok(platform);
        }
        let read = fetch_platform(self.api.as_ref()).await;
        read.map_err(|err| unread(&err))
    }

    pub(super) async fn release_variables(
        &self,
        detail: &ArrowDetail,
    ) -> Result<Vec<(String, String)>, ReleaseFailure> {
        let action = &self.request.action;
        if !brings_release(action, detail) || !is_self_arrow(&detail.namespace) {
            return Ok(Vec::new());
        }
        let tag = self.wanted_tag(detail).await?;
        let platform = self.platform_of_the_steps().await?;
        let release = &self.starts.release;
        release.variables(tag.as_deref(), &platform).await
    }
}
