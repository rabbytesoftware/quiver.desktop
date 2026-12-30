use std::fmt;

use crate::hidden::Hidden;

pub const PAIRING_CODE_LENGTH: usize = 6;

#[derive(Clone, PartialEq, Eq, Default)]
pub struct PairingCode {
    digits: String,
}

impl fmt::Debug for PairingCode {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.debug_tuple("PairingCode").field(&Hidden).finish()
    }
}

impl PairingCode {
    pub fn typed(text: &str) -> Self {
        let digits = text.chars().filter(char::is_ascii_digit);
        Self {
            digits: digits.take(PAIRING_CODE_LENGTH).collect(),
        }
    }

    pub fn digits(&self) -> &str {
        &self.digits
    }

    pub fn is_complete(&self) -> bool {
        self.digits.len() == PAIRING_CODE_LENGTH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_not_told() {
        let code = PairingCode::typed("123456");
        assert_eq!(format!("{code:?}"), "PairingCode([hidden])");
    }

    #[test]
    fn a_code_is_the_first_six_digits_of_what_was_typed_or_pasted() {
        for (text, digits, is_complete) in [
            ("", "", false),
            ("48a1", "481", false),
            ("481-920", "481920", true),
            (" 481 920 77", "481920", true),
        ] {
            let code = PairingCode::typed(text);
            assert_eq!((code.digits(), code.is_complete()), (digits, is_complete));
        }
    }
}
