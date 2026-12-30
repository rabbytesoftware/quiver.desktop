use std::ffi::c_void;
use std::ptr;

use windows::core::{Result, BOOL, HSTRING};
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};

use super::user_of_process::user_of_this_process;

pub fn with_rights_for_this_user<Made>(make: impl FnOnce(*mut c_void) -> Made) -> Result<Made> {
    let only_this_user = HSTRING::from(format!("D:P(A;;GA;;;{})", user_of_this_process()?));
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            &only_this_user,
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    }?;
    let mut rights = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>())?,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: BOOL::from(false),
    };
    let made = make(ptr::from_mut(&mut rights).cast());
    unsafe { LocalFree(Some(HLOCAL(descriptor.0))) };
    Ok(made)
}
