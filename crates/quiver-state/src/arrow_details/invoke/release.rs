use super::attempt::Attempt;
use crate::arrow_details::banner::Action;
use crate::arrow_details::release_variables::{
    install_tag_for, is_self_arrow, update_target, ReleaseFailure,
};
use crate::domain::ArrowDetail;

fn wanted_tag(
    action: &Action,
    detail: &ArrowDetail,
) -> Result<Option<String>, ReleaseFailure> {
    let ahead = detail.available.as_ref().map(|v| v.reference.as_str());
    match action {
        Action::Update => update_target(&detail.namespace, ahead).map(Some),
        _ => Ok(install_tag_for(&detail.resolved_ref).map(str::to_string)),
    }
}

impl Attempt<'_> {
    pub(super) async fn release_variables(
        &self,
        detail: &ArrowDetail,
    ) -> Result<Vec<(String, String)>, ReleaseFailure> {
        let action = &self.request.action;
        let brings_release = matches!(action, Action::Install | Action::Reinstall | Action::Update);
        if !brings_release || !is_self_arrow(&detail.namespace) {
            return Ok(Vec::new());
        }
        let tag = wanted_tag(action, detail)?;
        self.starts.release.variables(tag.as_deref()).await
    }
}
