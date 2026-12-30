pub(super) enum StubMode {
    Status(u16, String),
    Unreachable,
    BadCertificate(u16),
    Stalls,
}
