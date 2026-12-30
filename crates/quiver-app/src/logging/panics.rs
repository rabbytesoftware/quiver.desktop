use std::panic::PanicHookInfo;
use std::thread;
use std::time::SystemTime;

use log::Level;

use super::line;
use super::log_file::LogFile;

const UNNAMED: &str = "?";

pub(super) fn write_to(file: LogFile) {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        log::logger().flush();
        file.append(&[told(panic)]);
        usual(panic);
    }));
}

fn told(panic: &PanicHookInfo) -> String {
    let thread = thread::current();
    let text = format!("thread {}: {panic}", thread.name().unwrap_or(UNNAMED));
    line::of(SystemTime::now(), Level::Error, module_path!(), &text)
}
