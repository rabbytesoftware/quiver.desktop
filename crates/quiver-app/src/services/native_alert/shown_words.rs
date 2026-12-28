use gtk::glib::prelude::ObjectExt as _;
use gtk::prelude::DialogExt as _;

const SHOWN: &str = "alert.native.open:";
const NEXT_LINE: &str = "\n";
const ANSWERS: [gtk::ResponseType; 2] = [gtk::ResponseType::Cancel, gtk::ResponseType::Accept];

pub(super) fn words_of(dialog: &gtk::MessageDialog) -> Vec<String> {
    let texts = ["text", "secondary-text"].map(|name| dialog.property::<Option<String>>(name));
    let buttons = ANSWERS.map(|answer| {
        let button = dialog.widget_for_response(answer)?;
        button.property::<Option<String>>("label")
    });
    texts.into_iter().chain(buttons).flatten().collect()
}

pub(super) fn shown_signal(dialog: &gtk::MessageDialog) -> String {
    format!("{SHOWN}{}", words_of(dialog).join(NEXT_LINE))
}
