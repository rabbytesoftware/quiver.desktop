const TARGET: &str = "targets[";
const END_OF_PLATFORM: &str = "].";
const GROUPS: [&str; 2] = ["lifecycle.", "methods."];
const INDEX: char = '[';
const END_OF_INDEX: char = ']';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Place<'a> {
    pub platform: &'a str,
    pub method: &'a str,
    pub step: Option<usize>,
}

impl<'a> Place<'a> {
    pub fn read(field: &'a str) -> Option<Self> {
        let (platform, rest) = field.strip_prefix(TARGET)?.split_once(END_OF_PLATFORM)?;
        let named = GROUPS.iter().find_map(|group| rest.strip_prefix(group))?;
        let (method, step) = match named.split_once(INDEX) {
            Some((method, rest)) => (method, rest.split_once(END_OF_INDEX)),
            None => (named, None),
        };
        Some(Self {
            platform,
            method,
            step: step.and_then(|(index, _)| index.parse().ok()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_names_the_platform_the_method_and_the_step() {
        let place = |platform, method, step| {
            Some(Place {
                platform,
                method,
                step,
            })
        };
        for (field, expected) in [
            (
                "targets[linux/amd64].lifecycle.install[1].url",
                place("linux/amd64", "install", Some(1)),
            ),
            (
                "targets[windows/arm64].methods.sync[0].command",
                place("windows/arm64", "sync", Some(0)),
            ),
            (
                "targets[linux/amd64].lifecycle.stop",
                place("linux/amd64", "stop", None),
            ),
            ("targets[linux/amd64]", None),
            ("targets[linux/amd64].expose", None),
            ("netbridge", None),
            ("", None),
        ] {
            assert_eq!(Place::read(field), expected, "{field}");
        }
    }
}
