pub(super) struct ScriptSyntax {
    pub marks: &'static [char],
    pub opens_a_block: Option<&'static str>,
}

impl ScriptSyntax {
    pub(super) const SHELL: Self = Self {
        marks: &['#'],
        opens_a_block: None,
    };
    pub(super) const PYTHON: Self = Self {
        opens_a_block: Some("\"\"\""),
        ..Self::SHELL
    };
    pub(super) const NSIS: Self = Self {
        marks: &[';', '#'],
        ..Self::SHELL
    };
    pub(super) const POWER_SHELL: Self = Self {
        opens_a_block: Some("<#"),
        ..Self::SHELL
    };
}
