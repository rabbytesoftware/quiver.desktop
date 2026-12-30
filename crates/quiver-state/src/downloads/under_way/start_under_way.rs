use crate::domain::DownloadVerb;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartUnderWay {
    pub verb: DownloadVerb,
    pub needs: Vec<String>,
}
