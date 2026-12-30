const CHORDS: [(char, &str); 3] = [('q', "ctrl-q"), ('w', "ctrl-w"), ('r', "ctrl-r")];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(in super::super) struct Held {
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
}

const CONTROL_ALONE: Held = Held {
    control: true,
    alt: false,
    shift: false,
};

pub(in super::super) fn chord(
    key: char,
    held: Held,
) -> Option<&'static str> {
    if held != CONTROL_ALONE {
        return None;
    }
    CHORDS
        .iter()
        .find(|(letter, _)| *letter == key.to_ascii_lowercase())
        .map(|(_, chord)| *chord)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_quit_close_and_reload_leave_a_page() {
        for (key, wanted) in [
            ('q', Some("ctrl-q")),
            ('W', Some("ctrl-w")),
            ('r', Some("ctrl-r")),
            ('c', None),
            ('[', None),
        ] {
            assert_eq!(chord(key, CONTROL_ALONE), wanted, "{key}");
        }
    }

    #[test]
    fn a_letter_or_a_wider_chord_stays_in_the_page() {
        for held in [
            Held::default(),
            Held {
                alt: true,
                ..CONTROL_ALONE
            },
            Held {
                shift: true,
                ..CONTROL_ALONE
            },
        ] {
            assert_eq!(chord('w', held), None, "{held:?}");
        }
    }
}
