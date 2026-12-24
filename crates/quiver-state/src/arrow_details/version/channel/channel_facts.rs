use super::ChannelKind;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChannelFacts {
    pub name: String,
    pub kind: ChannelKind,
    pub latest: String,
    pub members: Vec<String>,
}
