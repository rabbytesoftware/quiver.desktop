#[derive(Default, Clone, Copy)]
pub struct ReleaseOptions<'a> {
    pub binary_of: Option<&'a str>,
    pub wrong_checksum: bool,
    pub unhealthy: bool,
}
