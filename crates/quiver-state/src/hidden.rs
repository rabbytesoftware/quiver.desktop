use std::fmt;

const SHOWN: &str = "[hidden]";

pub(crate) struct Hidden;

impl fmt::Debug for Hidden {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(SHOWN)
    }
}
