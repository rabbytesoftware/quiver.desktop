use quiver_platform::Notice;
use quiver_ui::AlertNotice;

pub(super) fn notice_of(notice: &AlertNotice) -> Notice {
    Notice {
        title: notice.title.to_string(),
        message: notice.message.as_ref().map(ToString::to_string),
        agree: notice.agree.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_keeps_its_title_its_words_and_its_button() {
        for message in [None, Some("No room left.")] {
            let told = notice_of(&AlertNotice {
                title: "Couldn't install osu!".into(),
                message: message.map(Into::into),
                agree: "OK".into(),
            });
            let wanted = Notice {
                title: "Couldn't install osu!".to_owned(),
                message: message.map(ToOwned::to_owned),
                agree: "OK".to_owned(),
            };
            assert_eq!(told, wanted);
        }
    }
}
