use std::os::windows::io::{AsRawHandle as _, BorrowedHandle};

use windows::core::Result;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

pub fn let_come_forward(pipe: BorrowedHandle<'_>) -> Result<()> {
    let mut listener = 0;
    unsafe {
        GetNamedPipeServerProcessId(HANDLE(pipe.as_raw_handle()), &mut listener)?;
        AllowSetForegroundWindow(listener)
    }
}
