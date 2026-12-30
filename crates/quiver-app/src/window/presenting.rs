const COMPOSITION_SWITCH: &str = "GPUI_DISABLE_DIRECT_COMPOSITION";
const SWITCHED_OFF: [&str; 2] = ["1", "true"];
const WANTED: Presenting = Presenting::Composed;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presenting {
    Composed,
    Plain,
}

pub fn prepare() {
    if cfg!(windows) && WANTED == Presenting::Plain {
        std::env::set_var(COMPOSITION_SWITCH, SWITCHED_OFF[0]);
    }
}

pub(super) fn presenting() -> Presenting {
    if !cfg!(windows) {
        return Presenting::Composed;
    }
    switched(std::env::var(COMPOSITION_SWITCH).ok().as_deref())
}

fn switched(value: Option<&str>) -> Presenting {
    if value.is_some_and(|value| SWITCHED_OFF.contains(&value)) {
        return Presenting::Plain;
    }
    Presenting::Composed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composition_is_off_for_the_values_gpui_reads_as_off() {
        for (value, wanted) in [
            (None, Presenting::Composed),
            (Some(""), Presenting::Composed),
            (Some("0"), Presenting::Composed),
            (Some("1"), Presenting::Plain),
            (Some("true"), Presenting::Plain),
        ] {
            assert_eq!(switched(value), wanted, "{value:?}");
        }
    }
}
