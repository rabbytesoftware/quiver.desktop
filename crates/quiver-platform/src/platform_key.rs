pub fn go_platform(
    os: &str,
    arch: &str,
) -> String {
    let os = match os {
        "macos" => "darwin",
        other => other,
    };
    let arch = match arch {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{os}/{arch}")
}

pub fn platform_key() -> String {
    go_platform(std::env::consts::OS, std::env::consts::ARCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_every_supported_platform() {
        assert_eq!(go_platform("linux", "x86_64"), "linux/amd64");
        assert_eq!(go_platform("linux", "aarch64"), "linux/arm64");
        assert_eq!(go_platform("windows", "x86_64"), "windows/amd64");
        assert_eq!(go_platform("windows", "aarch64"), "windows/arm64");
        assert_eq!(go_platform("macos", "x86_64"), "darwin/amd64");
        assert_eq!(go_platform("macos", "aarch64"), "darwin/arm64");
    }

    #[test]
    fn passes_through_an_unrecognised_os_or_arch_raw() {
        assert_eq!(go_platform("freebsd", "x86_64"), "freebsd/amd64");
        assert_eq!(go_platform("linux", "riscv64"), "linux/riscv64");
    }

    #[test]
    fn reports_this_binary_s_own_real_platform() {
        assert_eq!(
            platform_key(),
            go_platform(std::env::consts::OS, std::env::consts::ARCH)
        );
    }
}
