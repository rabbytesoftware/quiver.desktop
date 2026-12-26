use super::{translate_in, Key, Locale, Params, SOURCE_LOCALE};

#[derive(Clone, Copy, Debug)]
pub struct Translator {
    locale: Locale,
}

impl Translator {
    pub const fn new(locale: Locale) -> Self {
        Self { locale }
    }

    pub fn t(
        &self,
        key: Key,
    ) -> String {
        translate_in(self.locale, key, None)
    }

    pub fn t_with(
        &self,
        key: Key,
        params: &Params,
    ) -> String {
        translate_in(self.locale, key, Some(params))
    }

    pub fn t_count(
        &self,
        key: Key,
        count: usize,
    ) -> String {
        self.t_with(key, &Params::count(count))
    }
}

impl Default for Translator {
    fn default() -> Self {
        Self::new(SOURCE_LOCALE)
    }
}
