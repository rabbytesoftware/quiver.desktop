use crate::i18n::{en::remote, Params, Translator};
use crate::Error;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AddressProblem {
    Unreachable,
    Certificate { host: String },
}

impl AddressProblem {
    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::Unreachable => tr.t(remote::ADD_HEALTH_ERROR),
            Self::Certificate { host } => certificate_text(tr, host),
        }
    }
}

impl From<Error> for AddressProblem {
    fn from(error: Error) -> Self {
        match error {
            Error::Certificate { host } => Self::Certificate { host },
            _ => Self::Unreachable,
        }
    }
}

pub(super) fn certificate_text(
    tr: &Translator,
    host: &str,
) -> String {
    tr.t_with(
        remote::CERTIFICATE_INVALID,
        &Params::new().with("host", host),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bad_certificate_is_named() {
        let tr = Translator::default();
        let certificate = Error::Certificate { host: "h".into() };
        for (error, wanted) in [
            (certificate, "The certificate of h isn't valid"),
            (
                Error::Backend("down".into()),
                "Couldn't reach that address. Check the URL and try again.",
            ),
        ] {
            assert_eq!(AddressProblem::from(error).text(&tr), wanted);
        }
    }
}
