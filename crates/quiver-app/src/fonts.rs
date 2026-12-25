use std::borrow::Cow;

use gpui::App;

const FILES: [&[u8]; 11] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../assets/fonts/Inter-ExtraBold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-SemiBold.ttf"),
    include_bytes!("../assets/fonts/SpaceGrotesk-Medium.ttf"),
    include_bytes!("../assets/fonts/SpaceGrotesk-SemiBold.ttf"),
    include_bytes!("../assets/fonts/SpaceGrotesk-Bold.ttf"),
];

pub fn load(cx: &mut App) {
    quiver_ui::load_fonts(cx, FILES.iter().map(|f| Cow::Borrowed(*f)).collect());
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASKED_FOR: [u16; 11] = [400, 500, 600, 700, 800, 400, 500, 600, 500, 600, 700];
    const TABLE_RECORDS: usize = 12;
    const RECORD: usize = 16;
    const WEIGHT_CLASS: usize = 4;
    const VALUE_COUNT: usize = 12;
    const VALUES: usize = 14;
    const NOMINAL_VALUE: usize = 8;

    fn short(
        bytes: &[u8],
        at: usize,
    ) -> u16 {
        u16::from_be_bytes([bytes[at], bytes[at + 1]])
    }

    fn long(
        bytes: &[u8],
        at: usize,
    ) -> usize {
        usize::from(short(bytes, at)) << 16 | usize::from(short(bytes, at + 2))
    }

    fn table<'a>(
        font: &'a [u8],
        tag: &str,
    ) -> Option<&'a [u8]> {
        let count = usize::from(short(font, 4));
        let mut records = font[TABLE_RECORDS..].chunks(RECORD).take(count);
        let record = records.find(|record| record.starts_with(tag.as_bytes()))?;
        Some(&font[long(record, 8)..])
    }

    fn weights_in_stat(font: &[u8]) -> Option<Vec<u16>> {
        let stat = table(font, "STAT")?;
        let values = &stat[long(stat, VALUES)..];
        let places = (0..usize::from(short(stat, VALUE_COUNT))).map(|index| 2 * index);
        let weight = |at| short(values, usize::from(short(values, at)) + NOMINAL_VALUE);
        Some(places.map(weight).collect())
    }

    #[test]
    fn every_font_says_the_weight_it_is_asked_for_by() {
        for (font, wanted) in FILES.into_iter().zip(ASKED_FOR) {
            let class = table(font, "OS/2").map(|table| short(table, WEIGHT_CLASS));
            assert_eq!(class, Some(wanted));
            if let Some(weights) = weights_in_stat(font) {
                assert_eq!(weights, [wanted]);
            }
        }
    }
}
