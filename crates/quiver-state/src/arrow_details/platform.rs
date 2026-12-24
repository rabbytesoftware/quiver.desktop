const PLATFORM_SEPARATOR: char = '/';
const SEPARATOR: &str = " · ";

fn os_and_chip(platform: &str) -> (&str, &str) {
    platform
        .split_once(PLATFORM_SEPARATOR)
        .unwrap_or((platform, ""))
}

pub fn os_label(platform: &str) -> &'static str {
    match os_and_chip(platform).0 {
        "darwin" => "Mac",
        "windows" => "PC",
        _ => "computer",
    }
}

pub fn platform_name(platform: &str) -> String {
    let (os, chip) = os_and_chip(platform);
    let os = match os {
        "darwin" => "macOS",
        "linux" => "Linux",
        "windows" => "Windows",
        other => other,
    };
    match chip {
        "" => os.into(),
        "amd64" => format!("{os}{SEPARATOR}x86_64"),
        other => format!("{os}{SEPARATOR}{other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_platform_is_named_in_words() {
        for (platform, machine, name) in [
            ("darwin/arm64", "Mac", "macOS · arm64"),
            ("windows/amd64", "PC", "Windows · x86_64"),
            ("linux", "computer", "Linux"),
            ("freebsd/amd64", "computer", "freebsd · x86_64"),
        ] {
            assert_eq!(
                (os_label(platform), platform_name(platform)),
                (machine, name.into())
            );
        }
    }
}
