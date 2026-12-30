use gpui::{FontFeatures, TextRun, TextStyle};

pub(super) fn runs_of(
    text: &str,
    style: &TextStyle,
) -> Vec<TextRun> {
    let whole = style.to_run(text.len());
    if whole.font.features == FontFeatures::default() {
        return vec![whole];
    }
    let mut runs: Vec<TextRun> = Vec::new();
    let mut was_digit = None;
    for character in text.chars() {
        let is_digit = character.is_ascii_digit();
        if was_digit != Some(is_digit) {
            runs.push(begun(&whole, is_digit));
        }
        was_digit = Some(is_digit);
        grow(&mut runs, character.len_utf8());
    }
    runs
}

fn begun(
    whole: &TextRun,
    is_digit: bool,
) -> TextRun {
    let mut run = whole.clone();
    run.len = 0;
    if !is_digit {
        run.font.features = FontFeatures::default();
    }
    run
}

fn grow(
    runs: &mut [TextRun],
    length: usize,
) {
    if let Some(last) = runs.last_mut() {
        last.len += length;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn lengths(
        text: &str,
        features: FontFeatures,
    ) -> Vec<(usize, bool)> {
        let style = TextStyle {
            font_features: features,
            ..TextStyle::default()
        };
        let runs = runs_of(text, &style).into_iter();
        runs.map(|run| (run.len, run.font.features != FontFeatures::default()))
            .collect()
    }

    #[test]
    fn only_digits_are_as_wide_as_each_other() {
        let tabular = || FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
        assert_eq!(
            lengths("3 of 12 cross-platform", tabular()),
            [(1, true), (4, false), (2, true), (15, false)]
        );
        assert_eq!(lengths("…7", tabular()), [(3, false), (1, true)]);
        assert_eq!(lengths("cross-12", FontFeatures::default()), [(8, false)]);
    }
}
