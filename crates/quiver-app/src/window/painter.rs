use gpui::GpuSpecs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Painter {
    Adapter,
    Software,
}

impl Painter {
    pub(super) fn of(specs: Option<&GpuSpecs>) -> Self {
        match specs.is_some_and(|specs| specs.is_software_emulated) {
            true => Self::Software,
            false => Self::Adapter,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_painted_by_software_only_when_the_adapter_says_so() {
        let specs = |is_software_emulated| GpuSpecs {
            is_software_emulated,
            ..GpuSpecs::default()
        };
        assert_eq!(Painter::of(Some(&specs(true))), Painter::Software);
        assert_eq!(Painter::of(Some(&specs(false))), Painter::Adapter);
        assert_eq!(Painter::of(None), Painter::Adapter);
    }
}
