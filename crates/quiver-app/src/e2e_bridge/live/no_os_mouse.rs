use super::target::Target;

const ONLY_ON_LINUX: &str = "the bridge has the mouse and the keys of the system on Linux only";

fn refused(
    act: &str,
    target: &Target,
) -> Result<(), String> {
    let (x, y) = target.pixel();
    let window = &target.window;
    Err(format!(
        "no {act} at {x}, {y} of {window:?}: {ONLY_ON_LINUX}"
    ))
}

pub fn check_in_sight(_: &Target) -> Result<(), String> {
    Ok(())
}

pub fn move_to(target: &Target) -> Result<(), String> {
    refused("pointer", target)
}

pub fn click(
    target: &Target,
    double: bool,
) -> Result<(), String> {
    match double {
        true => refused("double click", target),
        false => refused("click", target),
    }
}

pub fn right_click(target: &Target) -> Result<(), String> {
    refused("right click", target)
}

pub fn key(keys: &str) -> Result<(), String> {
    Err(format!("no key {keys:?}: {ONLY_ON_LINUX}"))
}

pub fn scroll(
    target: &Target,
    _: f32,
    _: f32,
) -> Result<(), String> {
    refused("scroll", target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_needs_the_mouse_or_the_keys_of_the_system_says_so() {
        let target = Target {
            window: "Quiver".into(),
            x: 11.6,
            y: 7.0,
        };
        let answers = [
            move_to(&target),
            click(&target, false),
            click(&target, true),
            right_click(&target),
            scroll(&target, 0.0, 40.0),
            key("Return"),
        ];
        let refused = [
            "no pointer at 12, 7 of \"Quiver\"",
            "no click at 12, 7 of \"Quiver\"",
            "no double click at 12, 7 of \"Quiver\"",
            "no right click at 12, 7 of \"Quiver\"",
            "no scroll at 12, 7 of \"Quiver\"",
            "no key \"Return\"",
        ];
        assert_eq!(
            answers,
            refused.map(|what| Err(format!("{what}: {ONLY_ON_LINUX}")))
        );
        assert_eq!(check_in_sight(&target), Ok(()));
    }
}
