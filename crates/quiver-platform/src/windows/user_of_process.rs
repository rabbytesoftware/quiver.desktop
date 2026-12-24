use windows::core::{Owned, Result, PWSTR};
use windows::Win32::Foundation::{LocalFree, HANDLE, HLOCAL};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};

const LONGEST_SID: usize = 68;
const ROOM: usize = size_of::<TOKEN_USER>() + LONGEST_SID;
type Aligned = [u64; ROOM.div_ceil(size_of::<u64>())];

pub(super) fn user_of_process(id: u32) -> Result<String> {
    let process = unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id)?) };
    user_of(*process)
}

pub(super) fn user_of_this_process() -> Result<String> {
    user_of(unsafe { GetCurrentProcess() })
}

fn user_of(process: HANDLE) -> Result<String> {
    let mut token = HANDLE::default();
    unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) }?;
    let token = unsafe { Owned::new(token) };
    let mut answer = Aligned::default();
    let room = u32::try_from(size_of::<Aligned>())?;
    let mut used = 0;
    unsafe {
        let place = Some(answer.as_mut_ptr().cast());
        GetTokenInformation(*token, TokenUser, place, room, &mut used)?;
        let user = &*answer.as_ptr().cast::<TOKEN_USER>();
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut text)?;
        let name = text.to_string();
        LocalFree(Some(HLOCAL(text.0.cast())));
        Ok(name?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_belongs_to_one_user_however_it_is_asked_for() {
        let user = user_of_this_process().unwrap();
        assert!(user.starts_with("S-1-"), "{user}");
        assert_eq!(user_of_process(std::process::id()).unwrap(), user);
    }
}
