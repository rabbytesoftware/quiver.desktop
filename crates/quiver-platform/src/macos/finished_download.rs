use std::path::Path;

use objc2_foundation::{NSDistributedNotificationCenter, NSString};

const FINISHED: &str = "com.apple.DownloadFileFinished";

pub fn announce_finished_download(file: &Path) {
    let file = NSString::from_str(&file.to_string_lossy());
    unsafe {
        NSDistributedNotificationCenter::defaultCenter()
            .postNotificationName_object(&NSString::from_str(FINISHED), Some(&file));
    }
}
