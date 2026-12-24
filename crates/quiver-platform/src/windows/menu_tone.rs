use std::sync::LazyLock;

use windows::core::{w, PCSTR};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

use crate::Tone;

const SET_PREFERRED_APP_MODE: u16 = 135;
const FLUSH_MENU_THEMES: u16 = 136;
const FORCE_DARK: i32 = 2;
const FORCE_LIGHT: i32 = 3;

type SetPreferredAppMode = unsafe extern "system" fn(i32) -> i32;
type FlushMenuThemes = unsafe extern "system" fn();

struct MenuThemes {
    prefer: SetPreferredAppMode,
    flush: FlushMenuThemes,
}

static MENU_THEMES: LazyLock<Option<MenuThemes>> = LazyLock::new(MenuThemes::find);

impl MenuThemes {
    fn find() -> Option<Self> {
        unsafe {
            let library =
                LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let numbered = |number: u16| PCSTR(usize::from(number) as *const u8);
            let prefer = GetProcAddress(library, numbered(SET_PREFERRED_APP_MODE))?;
            let flush = GetProcAddress(library, numbered(FLUSH_MENU_THEMES))?;
            Some(Self {
                prefer: std::mem::transmute::<
                    unsafe extern "system" fn() -> isize,
                    SetPreferredAppMode,
                >(prefer),
                flush: std::mem::transmute::<unsafe extern "system" fn() -> isize, FlushMenuThemes>(
                    flush,
                ),
            })
        }
    }
}

pub fn wear_menus(tone: Tone) {
    let Some(themes) = MENU_THEMES.as_ref() else {
        return;
    };
    let mode = match tone {
        Tone::Light => FORCE_LIGHT,
        Tone::Dark => FORCE_DARK,
    };
    unsafe {
        (themes.prefer)(mode);
        (themes.flush)();
    }
}
