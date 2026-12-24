use crate::i18n::{en::home as text, Params, Translator};

const HOST: &str = "host";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeEyebrow {
    pub host: Option<String>,
    pub installed: usize,
}

impl HomeEyebrow {
    pub fn text(
        &self,
        translator: &Translator,
    ) -> String {
        let installed = translator.t_count(text::INSTALLED_COUNT, self.installed);
        let Some(host) = &self.host else {
            return installed;
        };
        let place = translator.t_with(text::ON_HOST, &Params::new().with(HOST, host.clone()));
        format!("{place} · {installed}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_the_host_when_there_is_one_to_name() {
        for (host, installed, expected) in [
            (Some("Workshop"), 14, "On Workshop · 14 arrows installed"),
            (Some("Workshop"), 1, "On Workshop · 1 arrow installed"),
            (None, 0, "0 arrows installed"),
        ] {
            let eyebrow = HomeEyebrow {
                host: host.map(str::to_owned),
                installed,
            };
            assert_eq!(eyebrow.text(&Translator::default()), expected);
        }
    }
}
