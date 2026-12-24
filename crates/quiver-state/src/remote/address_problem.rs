use crate::i18n::{en::remote, Key, Params, Translator};
use crate::Error;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AddressProblem {
    Unreachable,
    Certificate { host: String },
    OnlyOverHttps { host: String },
}

impl AddressProblem {
    pub(super) fn key(&self) -> Key {
        match self {
            Self::Unreachable => remote::ADD_HEALTH_ERROR,
            Self::Certificate { .. } => remote::CERTIFICATE_INVALID,
            Self::OnlyOverHttps { .. } => remote::ONLY_OVER_HTTPS,
        }
    }

    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::Unreachable => tr.t(self.key()),
            Self::Certificate { host } | Self::OnlyOverHttps { host } => {
                tr.t_with(self.key(), &Params::new().with("host", host.as_str()))
            }
        }
    }
}

impl From<Error> for AddressProblem {
    fn from(error: Error) -> Self {
        match error {
            Error::Certificate { host } => Self::Certificate { host },
            Error::OnlyOverHttps { host } => Self::OnlyOverHttps { host },
            _ => Self::Unreachable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_certificate_and_a_core_missing_over_https_are_named() {
        let tr = Translator::default();
        let host = || "h".to_owned();
        for (error, wanted) in [
            (
                Error::Certificate { host: host() },
                "The certificate of h isn't valid",
            ),
            (
                Error::OnlyOverHttps { host: host() },
                "h redirects to https, where no Quiver answers",
            ),
            (
                Error::Backend("down".into()),
                "Couldn't reach that address. Check the URL and try again.",
            ),
        ] {
            assert_eq!(AddressProblem::from(error).text(&tr), wanted);
        }
    }
}
