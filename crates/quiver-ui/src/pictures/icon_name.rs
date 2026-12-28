macro_rules! icon_names {
    ($($stem:literal { $($variant:ident: $weight:ident),+ }),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum IconName {
            $($($variant,)+)*
        }

        impl IconName {
            pub const ALL: &'static [IconName] = &[$($(IconName::$variant,)+)*];

            pub fn path(self) -> &'static str {
                match self {
                    $($(IconName::$variant => {
                        concat!("icons/", stringify!($weight), "/", $stem, ".svg")
                    })+)*
                }
            }

            pub(crate) fn bytes(self) -> &'static [u8] {
                match self {
                    $($(IconName::$variant => include_bytes!(concat!(
                        "../../assets/icons/",
                        stringify!($weight),
                        "/",
                        $stem,
                        ".svg"
                    )),)+)*
                }
            }
        }
    };
}

icon_names! {
    "apple-logo" { AppleLogo: regular },
    "arrow-clockwise" { ArrowClockwise: bold },
    "arrow-counter-clockwise" { ArrowCounterClockwise: regular },
    "arrow-down" { ArrowDown: bold },
    "arrow-left" { ArrowLeft: regular },
    "arrow-line-down" { ArrowLineDown: regular, ArrowLineDownFill: fill },
    "arrow-right" { ArrowRight: regular },
    "arrow-square-out" { ArrowSquareOut: bold },
    "arrow-u-up-left" { ArrowUUpLeft: bold },
    "arrow-up" { ArrowUp: bold },
    "arrows-out-simple" { ArrowsOutSimple: regular },
    "books" { Books: regular, BooksFill: fill },
    "caret-down" { CaretDown: regular },
    "caret-left" { CaretLeft: regular },
    "caret-right" { CaretRight: regular, CaretRightBold: bold },
    "check" { Check: regular, CheckBold: bold },
    "check-circle" { CheckCircle: fill },
    "circle-half" { CircleHalf: fill },
    "cloud" { Cloud: regular, CloudFill: fill },
    "code" { Code: regular },
    "compass" { Compass: regular, CompassFill: fill },
    "copy" { Copy: regular },
    "cpu" { Cpu: regular },
    "desktop" { Desktop: regular, DesktopFill: fill },
    "dots-six-vertical" { DotsSixVertical: bold },
    "dots-three" { DotsThree: bold },
    "download-simple" { DownloadSimple: bold },
    "eye" { Eye: regular },
    "eye-slash" { EyeSlash: regular },
    "fingerprint" { Fingerprint: regular },
    "folder" { Folder: duotone },
    "folder-open" { FolderOpen: duotone },
    "funnel" { Funnel: regular },
    "gauge" { Gauge: regular },
    "gear" { Gear: regular },
    "github-logo" { GithubLogo: regular, GithubLogoBold: bold },
    "gitlab-logo" { GitlabLogo: regular, GitlabLogoBold: bold },
    "globe" { Globe: regular },
    "hard-drive" { HardDrive: regular },
    "hard-drives" { HardDrives: regular },
    "info" { Info: regular },
    "linux-logo" { LinuxLogo: regular },
    "list-bullets" { ListBullets: regular, ListBulletsFill: fill },
    "lock" { Lock: fill },
    "magnifying-glass" { MagnifyingGlass: regular },
    "minus" { Minus: regular },
    "moon" { Moon: fill },
    "paint-brush" { PaintBrush: regular },
    "pause" { Pause: regular, PauseFill: fill },
    "pencil-simple" { PencilSimple: regular },
    "play" { PlayBold: bold, PlayFill: fill },
    "plus" { Plus: regular, PlusBold: bold },
    "prohibit" { Prohibit: regular },
    "puzzle-piece" { PuzzlePiece: regular },
    "share-network" { ShareNetwork: regular },
    "sidebar-simple" { SidebarSimple: regular },
    "stop" { Stop: bold },
    "sun" { Sun: regular },
    "swap" { Swap: regular },
    "terminal" { Terminal: regular },
    "terminal-window" { TerminalWindow: regular },
    "trash" { Trash: regular },
    "warning-circle" { WarningCircle: regular },
    "windows-logo" { WindowsLogo: regular },
    "x" { X: regular, XBold: bold },
    "arrow-up-right" { ArrowUpRight: quiver },
    "update" { Update: quiver },
    "stop-small" { StopSmall: quiver },
    "feather" { Feather: quiver },
    "layers" { Layers: quiver },
    "star" { Star: quiver },
    "os-apple" { OsApple: quiver },
    "os-linux" { OsLinux: quiver },
    "os-windows" { OsWindows: quiver },
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_icon_is_its_own_svg_file() {
        let paths: HashSet<_> = IconName::ALL.iter().map(|name| name.path()).collect();
        assert_eq!(paths.len(), IconName::ALL.len());
        for name in IconName::ALL {
            assert!(name.bytes().starts_with(b"<svg"), "{name:?}");
        }
    }

    #[test]
    fn a_variant_names_its_own_weight() {
        const CASES: &[(IconName, &str)] = &[
            (IconName::Gear, "icons/regular/gear.svg"),
            (IconName::BooksFill, "icons/fill/books.svg"),
            (IconName::CaretRightBold, "icons/bold/caret-right.svg"),
            (IconName::Feather, "icons/quiver/feather.svg"),
        ];
        for (name, path) in CASES {
            assert_eq!(name.path(), *path, "{name:?}");
        }
    }
}
