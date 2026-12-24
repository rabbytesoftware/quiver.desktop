const MOST_LINES: usize = 12;
const MOST_CHARACTERS: usize = 600;
const MOST_IN_A_NAME: usize = 60;
const CUT: char = '…';

pub(super) fn body_of(text: &str) -> String {
    cut(text, MOST_LINES, MOST_CHARACTERS)
}

pub(super) fn headline_of(name: &str) -> String {
    cut(name, 1, MOST_IN_A_NAME)
}

fn cut(
    text: &str,
    lines: usize,
    characters: usize,
) -> String {
    let text = text.trim_end();
    let kept: Vec<&str> = text.lines().take(lines).collect();
    let kept = kept.join("\n");
    let is_whole = text.lines().count() <= lines && kept.chars().count() <= characters;
    if is_whole {
        return kept;
    }
    let mut shown: String = kept.chars().take(characters).collect();
    shown.push(CUT);
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_text_is_shown_as_it_is() {
        assert_eq!(body_of("Delete it?\nReally?\n"), "Delete it?\nReally?");
        assert_eq!(headline_of("DOOM"), "DOOM");
        assert_eq!(body_of("one\r\ntwo"), "one\ntwo");
        assert_eq!(body_of(""), "");
    }

    #[test]
    fn a_long_text_never_pushes_the_buttons_off_the_screen() {
        let wide = "ñ".repeat(MOST_CHARACTERS + 1);
        assert_eq!(body_of(&wide), format!("{}…", "ñ".repeat(MOST_CHARACTERS)));
        let tall = "a\n".repeat(MOST_LINES + 1);
        assert_eq!(body_of(&tall), format!("{}…", ["a"; MOST_LINES].join("\n")));
        assert_eq!(headline_of("DOOM\nQuiver asks"), "DOOM…");
    }
}
