#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colour {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Colour {
    pub fn fractions(self) -> [f64; 3] {
        [self.red, self.green, self.blue].map(|part| f64::from(part) / f64::from(u8::MAX))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_given_as_parts_of_one() {
        let colour = Colour {
            red: 255,
            green: 0,
            blue: 51,
        };
        assert_eq!(colour.fractions(), [1.0, 0.0, 0.2]);
    }
}
