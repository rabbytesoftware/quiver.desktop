use std::sync::mpsc::{sync_channel, SyncSender};
use std::thread::{self, JoinHandle};

use windows::core::Result as Answer;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, GetWindowThreadProcessId, PostThreadMessageW, MSG, WM_QUIT,
};

use super::animations::wanted_now;
use super::listening_window::ListeningWindow;
use crate::motion::MotionPreference;
use crate::{Error, Result};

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
        if let (Ok(()), Some(thread)) = (end, self.thread.take()) {
            thread.join().ok();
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
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        unsafe { DispatchMessageW(&message) };
    }
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::Motion(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SendMessageW, WM_SETTINGCHANGE};

    use super::*;

    #[test]
    fn the_setting_is_told_at_once_and_at_each_change_as_long_as_somebody_listens() {
        let (told, tells) = channel();
        let watch = MotionWatch::told_to(move |preference| told.send(preference).unwrap());
        let watch = watch.unwrap();
        let now = wanted_now().unwrap();
        assert_eq!(tells.recv(), Ok(now));
        let window =
            unsafe { FindWindowW(windows::core::w!("STATIC"), windows::core::w!("Quiver")) };
        unsafe { SendMessageW(window.unwrap(), WM_SETTINGCHANGE, None, None) };
        assert_eq!(tells.recv(), Ok(now));
        drop(watch);
        assert!(tells.recv().is_err());
    }
}
