#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::arrow_details::invoke) enum LaterClick {
    #[default]
    None,
    Another,
    End,
}
