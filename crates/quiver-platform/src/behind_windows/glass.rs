#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Glass {
    #[default]
    Drawn,
    Missing,
}

impl Glass {
    pub fn drawn_when(is_drawn: bool) -> Self {
        match is_drawn {
            true => Self::Drawn,
            false => Self::Missing,
        }
    }

    pub fn now() -> Self {
        #[cfg(windows)]
        return crate::windows::glass_now();
        #[cfg(not(windows))]
        Self::Drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_is_there_only_when_the_system_draws_it() {
        assert_eq!(Glass::drawn_when(true), Glass::Drawn);
        assert_eq!(Glass::drawn_when(false), Glass::Missing);
    }
}
