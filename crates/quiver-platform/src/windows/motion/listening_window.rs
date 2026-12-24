use std::ptr;

use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, SetWindowLongPtrW,
    GWLP_USERDATA, GWLP_WNDPROC, WINDOW_EX_STYLE, WINDOW_LONG_PTR_INDEX, WM_SETTINGCHANGE,
    WS_POPUP,
};

type Act = Box<dyn Fn()>;
type Procedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

pub(super) struct ListeningWindow {
    pub handle: HWND,
    own_procedure: isize,
    _act: Box<Act>,
}

impl ListeningWindow {
    pub fn hearing_of_settings(act: impl Fn() + 'static) -> Result<Self> {
        let act: Box<Act> = Box::new(Box::new(act));
        let handle = never_shown()?;
        set(handle, GWLP_USERDATA, ptr::from_ref::<Act>(&act) as isize);
        let procedure: Procedure = hear;
        Ok(Self {
            handle,
            own_procedure: set(handle, GWLP_WNDPROC, procedure as usize as isize),
            _act: act,
        })
    }
}

impl Drop for ListeningWindow {
    fn drop(&mut self) {
        set(self.handle, GWLP_WNDPROC, self.own_procedure);
        let _nothing_left_to_do = unsafe { DestroyWindow(self.handle) };
    }
}

fn never_shown() -> Result<HWND> {
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            w!("Quiver"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )
    }
}

fn set(
    window: HWND,
    what: WINDOW_LONG_PTR_INDEX,
    to: isize,
) -> isize {
    unsafe { SetWindowLongPtrW(window, what, to) }
}

unsafe extern "system" fn hear(
    window: HWND,
    message: u32,
    which: WPARAM,
    detail: LPARAM,
) -> LRESULT {
    let act = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Act;
    if let (WM_SETTINGCHANGE, Some(act)) = (message, unsafe { act.as_ref() }) {
        act();
    }
    unsafe { DefWindowProcW(window, message, which, detail) }
}
