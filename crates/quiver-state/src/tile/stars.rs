const THOUSAND: f64 = 1e3;
const ONE_DECIMAL_BELOW: f64 = 10.0;
const UNITS: [&str; 4] = ["", "K", "M", "B"];

pub fn stars_text(stars: u64) -> String {
    let mut count = stars as f64;
    let mut unit = 0;
    while count >= THOUSAND && unit + 1 < UNITS.len() {
        count /= THOUSAND;
        unit += 1;
    }
    let digits = match unit > 0 && count < ONE_DECIMAL_BELOW {
        true => (count * 10.0).floor() / 10.0,
        false => count.floor(),
    };
    format!("{digits}{}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_count_is_shortened_and_never_rounded_up() {
        for (stars, text) in [
            (0, "0"),
            (999, "999"),
            (1_000, "1K"),
            (3_460, "3.4K"),
            (9_999, "9.9K"),
            (12_900, "12K"),
            (999_999, "999K"),
            (2_500_000, "2.5M"),
            (7_000_000_000, "7B"),
        ] {
            assert_eq!(stars_text(stars), text);
        }
    }
}
