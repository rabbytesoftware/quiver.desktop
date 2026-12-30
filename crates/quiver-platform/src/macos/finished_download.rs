use std::path::Path;

use objc2::rc::autoreleasepool;
use objc2_foundation::{NSDistributedNotificationCenter, NSString};

const FINISHED: &str = "com.apple.DownloadFileFinished";

pub fn announce_finished_download(file: &Path) {
    let file = NSString::from_str(&file.to_string_lossy());
    let finished = NSString::from_str(FINISHED);
    autoreleasepool(|_| unsafe {
        NSDistributedNotificationCenter::defaultCenter()
            .postNotificationName_object(&finished, Some(&file));
    });
}
