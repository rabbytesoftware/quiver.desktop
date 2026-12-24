use objc2_foundation::{NSDateFormatter, NSLocale, NSString};

use crate::{Error, Result};

const HOUR_AS_PREFERRED: &str = "j";

pub(super) fn time_format() -> Result<String> {
    let template = NSString::from_str(HOUR_AS_PREFERRED);
    let locale = NSLocale::currentLocale();
    let format =
        NSDateFormatter::dateFormatFromTemplate_options_locale(&template, 0, Some(&locale));
    let format = format.map(|format| format.to_string());
    format.ok_or_else(|| Error::TimeFormat(format!("none for {HOUR_AS_PREFERRED}")))
}
