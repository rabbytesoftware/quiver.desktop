use std::os::windows::io::{AsRawHandle as _, BorrowedHandle};

use windows::core::Result;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

use super::user_of_process::{user_of_process, user_of_this_process};

#[derive(Debug)]
pub struct PipeServer {
    process: u32,
}

impl PipeServer {
    pub fn of(pipe: BorrowedHandle<'_>) -> Result<Self> {
        let mut process = 0;
        unsafe { GetNamedPipeServerProcessId(HANDLE(pipe.as_raw_handle()), &mut process) }?;
        Ok(Self { process })
    }

    pub fn is_run_by_this_user(&self) -> Result<bool> {
        Ok(user_of_process(self.process)? == user_of_this_process()?)
    }

    pub fn let_come_forward(&self) -> Result<()> {
        unsafe { AllowSetForegroundWindow(self.process) }
    }
}
