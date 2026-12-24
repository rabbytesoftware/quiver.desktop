use crate::domain::{target_for_platform, ArrowDetail, ArrowState, MethodKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomMethod {
    pub name: String,
    pub available_in: Vec<ArrowState>,
}

impl CustomMethod {
    pub fn is_available_in(
        &self,
        state: ArrowState,
    ) -> bool {
        let state = match state {
            ArrowState::Outdated => ArrowState::Ready,
            other => other,
        };
        self.available_in.contains(&state)
    }
}

fn from_manifest(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<CustomMethod> {
    let Some(target) = target_for_platform(&detail.targets, platform) else {
        return Vec::new();
    };
    let mut methods: Vec<CustomMethod> = target
        .methods
        .iter()
        .map(|method| CustomMethod {
            name: method.name.clone(),
            available_in: method.available_in.clone(),
        })
        .collect();
    methods.sort_by(|a, b| a.name.cmp(&b.name));
    methods
}

pub fn available_methods(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<String> {
    custom_methods(detail, platform)
        .into_iter()
        .filter(|method| method.is_available_in(detail.state))
        .map(|method| method.name)
        .collect()
}

pub fn custom_methods(
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<CustomMethod> {
    let Some(methods) = &detail.methods else {
        return from_manifest(detail, platform);
    };
    methods
        .iter()
        .filter(|method| method.kind == MethodKind::Custom)
        .map(|method| CustomMethod {
            name: method.name.clone(),
            available_in: method.available_in.clone(),
        })
        .collect()
}
