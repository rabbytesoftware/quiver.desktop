use windows::core::Result;
use windows::Win32::Foundation::{HWND, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DrawTextW, GetDC, MapWindowPoints, ReleaseDC, SelectObject, DT_CALCRECT, DT_EDITCONTROL,
    DT_NOPREFIX, DT_WORDBREAK, HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetDlgItem, GetWindow, GetWindowRect, SendMessageW, SetWindowPos, DM_REPOSITION, GW_OWNER,
    IDCANCEL, IDOK, SWP_NOACTIVATE, SWP_NOZORDER, WM_GETFONT,
};

use super::prompt::words_in;
use super::prompt_template::{FIELD, TEXT};

pub(super) fn fit_to_the_text(dialog: HWND) -> Result<()> {
    let text = unsafe { GetDlgItem(Some(dialog), TEXT) }?;
    let mut place = place_in(dialog, text)?;
    let more = height_of_the_words(text, place) - height(place);
    place.bottom += more;
    put(text, place)?;
    for below in [FIELD, IDOK.0, IDCANCEL.0] {
        let control = unsafe { GetDlgItem(Some(dialog), below) }?;
        let mut place = place_in(dialog, control)?;
        place.top += more;
        place.bottom += more;
        put(control, place)?;
    }
    let mut place = on_the_screen(dialog)?;
    place.bottom += more;
    put(dialog, in_the_middle_of_its_owner(dialog, place))?;
    unsafe { SendMessageW(dialog, DM_REPOSITION, None, None) };
    Ok(())
}

fn height_of_the_words(
    text: HWND,
    place: RECT,
) -> i32 {
    let mut words = words_in(text);
    let mut needed = RECT {
        right: place.right - place.left,
        ..RECT::default()
    };
    unsafe {
        let screen = GetDC(Some(text));
        let font = SendMessageW(text, WM_GETFONT, Some(WPARAM(0)), None);
        let before = SelectObject(screen, HGDIOBJ(font.0 as *mut _));
        let how = DT_CALCRECT | DT_WORDBREAK | DT_EDITCONTROL | DT_NOPREFIX;
        DrawTextW(screen, &mut words, &raw mut needed, how);
        SelectObject(screen, before);
        ReleaseDC(Some(text), screen);
    }
    height(needed)
}

fn in_the_middle_of_its_owner(
    dialog: HWND,
    place: RECT,
) -> RECT {
    let Ok(owner) = unsafe { GetWindow(dialog, GW_OWNER) }.and_then(on_the_screen) else {
        return place;
    };
    let (width, height) = (place.right - place.left, height(place));
    let left = (owner.left + owner.right - width) / 2;
    let top = (owner.top + owner.bottom - height) / 2;
    RECT {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn on_the_screen(window: HWND) -> Result<RECT> {
    let mut place = RECT::default();
    unsafe { GetWindowRect(window, &raw mut place) }?;
    Ok(place)
}

fn place_in(
    dialog: HWND,
    control: HWND,
) -> Result<RECT> {
    let place = on_the_screen(control)?;
    let mut corners = [
        POINT {
            x: place.left,
            y: place.top,
        },
        POINT {
            x: place.right,
            y: place.bottom,
        },
    ];
    unsafe { MapWindowPoints(None, Some(dialog), &mut corners) };
    let [first, last] = corners;
    Ok(RECT {
        left: first.x,
        top: first.y,
        right: last.x,
        bottom: last.y,
    })
}

fn put(
    window: HWND,
    place: RECT,
) -> Result<()> {
    let (x, y) = (place.left, place.top);
    let width = place.right - place.left;
    let how = SWP_NOZORDER | SWP_NOACTIVATE;
    unsafe { SetWindowPos(window, None, x, y, width, height(place), how) }
}

fn height(place: RECT) -> i32 {
    place.bottom - place.top
}
