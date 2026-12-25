use windows::Win32::System::SystemServices::{SS_EDITCONTROL, SS_NOPREFIX};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_DEFPUSHBUTTON, DLGTEMPLATE, DS_MODALFRAME, DS_SETFONT, ES_AUTOHSCROLL, IDCANCEL, IDOK,
    WINDOW_STYLE, WS_BORDER, WS_CAPTION, WS_CHILD, WS_POPUP, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};

pub(super) const TEXT: i32 = 100;
pub(super) const FIELD: i32 = 101;

const FONT: &str = "Segoe UI";
const FONT_SIZE: u16 = 9;
const WIDTH: i16 = 230;
const MARGIN: i16 = 7;
const INSIDE: i16 = WIDTH - 2 * MARGIN;
const LINE: i16 = 8;
const BELOW_THE_TEXT: i16 = 6;
const BELOW_THE_FIELD: i16 = 10;
const CONTROL_HEIGHT: i16 = 14;
const BUTTON_WIDTH: i16 = 50;
const BETWEEN_BUTTONS: i16 = 4;
const FIELD_TOP: i16 = MARGIN + LINE + BELOW_THE_TEXT;
const BUTTONS_TOP: i16 = FIELD_TOP + CONTROL_HEIGHT + BELOW_THE_FIELD;
const CANCEL_LEFT: i16 = WIDTH - MARGIN - BUTTON_WIDTH;
const AGREE_LEFT: i16 = CANCEL_LEFT - BETWEEN_BUTTONS - BUTTON_WIDTH;
const SIZE: [i16; 2] = [WIDTH, BUTTONS_TOP + CONTROL_HEIGHT + MARGIN];
const TEXT_PLACE: [i16; 4] = [MARGIN, MARGIN, INSIDE, LINE];
const FIELD_PLACE: [i16; 4] = [MARGIN, FIELD_TOP, INSIDE, CONTROL_HEIGHT];
const AGREE_PLACE: [i16; 4] = [AGREE_LEFT, BUTTONS_TOP, BUTTON_WIDTH, CONTROL_HEIGHT];
const CANCEL_PLACE: [i16; 4] = [CANCEL_LEFT, BUTTONS_TOP, BUTTON_WIDTH, CONTROL_HEIGHT];
const CONTROLS: u16 = 4;
const NO_MENU: u16 = 0;
const USUAL_CLASS: u16 = 0;
const NO_TITLE: u16 = 0;
const NO_DATA: u16 = 0;
const KNOWN_CLASS: u16 = 0xFFFF;
const BUTTON: u16 = 0x80;
const EDIT: u16 = 0x81;
const STATIC: u16 = 0x82;

pub(super) struct PromptTemplate(Vec<u32>);

impl PromptTemplate {
    pub fn new() -> Self {
        let mut words = opening();
        let text = WINDOW_STYLE(SS_NOPREFIX.0 | SS_EDITCONTROL.0);
        let field = WS_BORDER | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
        let agree = WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32);
        add_control(&mut words, STATIC, TEXT, text, TEXT_PLACE);
        add_control(&mut words, EDIT, FIELD, field, FIELD_PLACE);
        add_control(&mut words, BUTTON, IDOK.0, agree, AGREE_PLACE);
        add_control(&mut words, BUTTON, IDCANCEL.0, WS_TABSTOP, CANCEL_PLACE);
        fill_a_double_word(&mut words);
        let (pairs, _) = words.as_chunks::<2>();
        Self(
            pairs
                .iter()
                .map(|[low, high]| double_word(*low, *high))
                .collect(),
        )
    }

    pub fn start(&self) -> *const DLGTEMPLATE {
        self.0.as_ptr().cast()
    }
}

fn opening() -> Vec<u16> {
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
    let style = style.0 | (DS_MODALFRAME | DS_SETFONT) as u32;
    let mut words = Vec::new();
    add_double_word(&mut words, style);
    add_double_word(&mut words, 0);
    words.push(CONTROLS);
    words.extend([0, 0].map(as_word));
    words.extend(SIZE.map(as_word));
    words.extend([NO_MENU, USUAL_CLASS, NO_TITLE, FONT_SIZE]);
    words.extend(FONT.encode_utf16().chain([0]));
    words
}

fn add_control(
    words: &mut Vec<u16>,
    class: u16,
    id: i32,
    style: WINDOW_STYLE,
    place: [i16; 4],
) {
    fill_a_double_word(words);
    add_double_word(words, (style | WS_CHILD | WS_VISIBLE).0);
    add_double_word(words, 0);
    words.extend(place.map(as_word));
    words.extend([id as u16, KNOWN_CLASS, class, NO_TITLE, NO_DATA]);
}

fn fill_a_double_word(words: &mut Vec<u16>) {
    if !words.len().is_multiple_of(2) {
        words.push(0);
    }
}

fn add_double_word(
    words: &mut Vec<u16>,
    value: u32,
) {
    words.extend([value as u16, (value >> u16::BITS) as u16]);
}

fn double_word(
    low: u16,
    high: u16,
) -> u32 {
    u32::from(low) | u32::from(high) << u16::BITS
}

fn as_word(number: i16) -> u16 {
    number as u16
}
