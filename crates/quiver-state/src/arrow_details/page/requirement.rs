use crate::domain::{is_inferred, target_for_platform, ArrowDetail};
use crate::i18n::en::arrow_page::page;
use crate::i18n::Key;

const DECIMALS: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub label: Key,
    pub whole: String,
    pub fraction: String,
    pub unit: Key,
}

impl Requirement {
    fn new(
        label: Key,
        amount: f64,
        unit: Key,
    ) -> Self {
        let text = format!("{amount:.DECIMALS$}");
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        Self {
            label,
            whole: whole.into(),
            fraction: format!(".{fraction}"),
            unit,
        }
    }

    pub fn all_of(
        detail: &ArrowDetail,
        platform: &str,
    ) -> Vec<Self> {
        if is_inferred(detail.origin) {
            return Vec::new();
        }
        let Some(target) = target_for_platform(&detail.targets, platform) else {
            return Vec::new();
        };
        let needs = target.requirement;
        if needs.cpu_cores + needs.memory_gb + needs.disk_gb <= 0.0 {
            return Vec::new();
        }
        vec![
            Self::new(page::CPU, needs.cpu_cores, page::CORES),
            Self::new(page::MEMORY, needs.memory_gb, page::GIGABYTES),
            Self::new(page::DISK, needs.disk_gb, page::GIGABYTES),
        ]
    }
}
