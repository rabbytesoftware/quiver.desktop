use objc2_foundation::{NSDateFormatter, NSLocale, NSString};

const HOUR_AS_PREFERRED: &str = "j";

pub(super) fn time_format() -> Option<String> {
    let template = NSString::from_str(HOUR_AS_PREFERRED);
    let locale = NSLocale::currentLocale();
    let format =
        NSDateFormatter::dateFormatFromTemplate_options_locale(&template, 0, Some(&locale));
    format.map(|format| format.to_string())
}
