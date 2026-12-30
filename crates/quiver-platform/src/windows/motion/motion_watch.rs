use std::sync::mpsc::{sync_channel, SyncSender};
use std::thread::{self, JoinHandle};

use windows::core::{Error as LastError, Result as Answer};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, GetWindowThreadProcessId, PostThreadMessageW, MSG, WM_QUIT,
};

use super::animations::wanted_now;
use super::listening_window::ListeningWindow;
use crate::motion::MotionPreference;
use crate::{Error, Result};

const ENDED: i32 = 0;
const BROKEN: i32 = -1;

#[derive(Debug)]
pub struct MotionWatch {
    listening: u32,
    thread: Option<JoinHandle<()>>,
}

impl MotionWatch {
    pub fn told_to(tell: impl Fn(MotionPreference) + Send + Sync + 'static) -> Result<Self> {
        tell(wanted_now().map_err(failed)?);
        let (ready, listening) = sync_channel(1);
        let thread = thread::Builder::new()
            .name("quiver-motion".to_owned())
            .spawn(move || listen(tell, &ready))
            .map_err(failed)?;
        let listening = listening.recv().map_err(failed)?.map_err(failed)?;
        Ok(Self {
            listening,
            thread: Some(thread),
        })
    }
}

impl Drop for MotionWatch {
    fn drop(&mut self) {
        let end = unsafe { PostThreadMessageW(self.listening, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Err(error) = end {
            return log::warn!("{}", failed(error));
        }
        let ended = self.thread.take().map(JoinHandle::join);
        if let Some(Err(_)) = ended {
            log::warn!("the thread that hears of settings ended in a panic");
        }
    }
}

fn listen(
    tell: impl Fn(MotionPreference) + 'static,
    ready: &SyncSender<Answer<u32>>,
) {
    let window = ListeningWindow::hearing_of_settings(move || match wanted_now() {
        Ok(preference) => tell(preference),
        Err(error) => log::warn!("{}", failed(error)),
    });
    let thread = window
        .as_ref()
        .map(|window| unsafe { GetWindowThreadProcessId(window.handle, None) });
    if ready.send(thread.map_err(Clone::clone)).is_err() || window.is_err() {
        return;
    }
    let mut message = MSG::default();
    loop {
        match unsafe { GetMessageW(&mut message, None, 0, 0) }.0 {
            ENDED => return,
            BROKEN => return log::warn!("{}", failed(LastError::from_win32())),
            _ => unsafe { DispatchMessageW(&message) },
        };
    }
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::Motion(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, SendMessageW, WM_SETTINGCHANGE};

    use super::*;

    fn next_after(window: Option<HWND>) -> Option<HWND> {
        unsafe { FindWindowExW(None, window, w!("STATIC"), w!("Quiver")) }.ok()
    }

    fn window_of(thread: u32) -> HWND {
        std::iter::successors(next_after(None), |window| next_after(Some(*window)))
            .find(|window| unsafe { GetWindowThreadProcessId(*window, None) } == thread)
            .unwrap()
    }

    #[test]
    fn the_setting_is_told_at_once_and_at_each_change_as_long_as_somebody_listens() {
        let (told, tells) = channel();
        let watch = MotionWatch::told_to(move |preference| told.send(preference).unwrap());
        let watch = watch.unwrap();
        let now = wanted_now().unwrap();
        assert_eq!(tells.recv(), Ok(now));
        let window = window_of(watch.listening);
        unsafe { SendMessageW(window, WM_SETTINGCHANGE, None, None) };
        assert_eq!(tells.recv(), Ok(now));
        drop(watch);
        assert!(tells.recv().is_err());
    }
}
