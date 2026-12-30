const WAYLAND_DISPLAY: &str = "WAYLAND_DISPLAY";
const GDK_BACKEND: &str = "GDK_BACKEND";
const X11: &str = "x11";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    Remove(&'static str),
    Set(&'static str, &'static str),
}

const X11_ONLY: [Change; 2] = [
    Change::Remove(WAYLAND_DISPLAY),
    Change::Set(GDK_BACKEND, X11),
];

impl Change {
    fn apply(self) {
        match self {
            Self::Remove(name) => std::env::remove_var(name),
            Self::Set(name, value) => std::env::set_var(name, value),
        }
    }
}

fn changes_on(system: &str) -> &'static [Change] {
    match system {
        "linux" => &X11_ONLY,
        _ => &[],
    }
}

pub fn use_x11() {
    for change in changes_on(std::env::consts::OS) {
        change.apply();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_linux_is_moved_to_x11() {
        assert_eq!(
            changes_on("linux"),
            [
                Change::Remove("WAYLAND_DISPLAY"),
                Change::Set("GDK_BACKEND", "x11"),
            ]
        );
        assert_eq!(changes_on("macos"), []);
        assert_eq!(changes_on("windows"), []);
    }
}
