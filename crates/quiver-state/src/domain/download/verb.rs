#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DownloadVerb {
    #[default]
    Install,
    Update,
    Switch,
}

impl DownloadVerb {
    pub fn parse(wire: &str) -> Option<Self> {
        match wire {
            "install" => Some(Self::Install),
            "update" => Some(Self::Update),
            "switch" => Some(Self::Switch),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_verb_of_the_contract_and_nothing_else() {
        let read = ["install", "update", "switch", "uninstall"].map(DownloadVerb::parse);
        assert_eq!(
            read,
            [
                Some(DownloadVerb::Install),
                Some(DownloadVerb::Update),
                Some(DownloadVerb::Switch),
                None,
            ]
        );
    }
}
