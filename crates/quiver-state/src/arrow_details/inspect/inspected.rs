use super::{MethodGroup, PlatformChoice};
use crate::domain::{is_inferred, target_for_platform, ArrowDetail};
use crate::i18n::en::arrow_page::inspect as keys;
use crate::i18n::{Params, Translator};

const SHOWN_COMMIT: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspected {
    pub platform: String,
    pub choices: Vec<PlatformChoice>,
    pub groups: Vec<MethodGroup>,
    pub foot: [String; 3],
}

fn foot(
    detail: &ArrowDetail,
    tr: &Translator,
) -> [String; 3] {
    let license = match detail.license.as_str() {
        "" => tr.t(keys::NO_LICENSE),
        license => tr.t_with(keys::LICENSE, &Params::new().with("license", license)),
    };
    let origin = match is_inferred(detail.origin) {
        true => keys::MADE,
        false => keys::WRITTEN,
    };
    let commit: String = detail.installed_commit.chars().take(SHOWN_COMMIT).collect();
    let commit = match commit.is_empty() {
        true => tr.t(keys::NOT_INSTALLED),
        false => tr.t_with(keys::COMMIT, &Params::new().with("commit", commit)),
    };
    [license, tr.t(origin), commit]
}

impl Inspected {
    pub fn of(
        detail: &ArrowDetail,
        host_platform: &str,
        picked: Option<&str>,
        tr: &Translator,
    ) -> Self {
        let choices = PlatformChoice::all_of(detail, host_platform, tr);
        let asked = picked.unwrap_or(host_platform);
        let platform = target_for_platform(&detail.targets, asked)
            .map(|target| target.platform.clone())
            .unwrap_or_default();
        Self {
            groups: MethodGroup::all_of(detail, &platform, tr),
            foot: foot(detail, tr),
            choices,
            platform,
        }
    }
}
