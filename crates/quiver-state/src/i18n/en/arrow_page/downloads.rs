use crate::i18n::message::{Key, Message};

pub const VERB_INSTALL: Key = Key::new("downloads.verb.install");
pub const VERB_UPDATE: Key = Key::new("downloads.verb.update");
pub const VERB_SWITCH: Key = Key::new("downloads.verb.switch");
pub const STAGE_WAITING: Key = Key::new("downloads.stage.waiting");
pub const STAGE_DOWNLOADING: Key = Key::new("downloads.stage.downloading");
pub const STAGE_PAUSED: Key = Key::new("downloads.stage.paused");
pub const STAGE_INSTALLING: Key = Key::new("downloads.stage.installing");
pub const STAGE_UPDATING: Key = Key::new("downloads.stage.updating");
pub const WAITING_FOR: Key = Key::new("downloads.waitingFor");
pub const STAGE_SWITCHING: Key = Key::new("downloads.stage.switching");
pub const PAUSE: Key = Key::new("downloads.pause");
pub const RESUME: Key = Key::new("downloads.resume");
pub const CANCEL: Key = Key::new("downloads.cancel");
pub const NOW: Key = Key::new("downloads.now");
pub const FINISHED_INSTALLED: Key = Key::new("downloads.finished.installed");
pub const FINISHED_UPDATED: Key = Key::new("downloads.finished.updated");
pub const FINISHED_SWITCHED: Key = Key::new("downloads.finished.switched");
pub const FINISHED_FAILED: Key = Key::new("downloads.finished.failed");
pub const RATE: Key = Key::new("downloads.rate");
pub const SECONDS_LEFT: Key = Key::new("downloads.secondsLeft");
pub const MINUTES_LEFT: Key = Key::new("downloads.minutesLeft");
pub const HOURS_LEFT: Key = Key::new("downloads.hoursLeft");
pub const STEP: Key = Key::new("downloads.step");
pub const OF_TOTAL: Key = Key::new("downloads.ofTotal");
pub const TODAY: Key = Key::new("downloads.finished.today");
pub const YESTERDAY: Key = Key::new("downloads.finished.yesterday");
pub const ON_DATE: Key = Key::new("downloads.finished.onDate");
pub const NEXT: Key = Key::new("downloads.next");
pub const QUEUE: Key = Key::new("downloads.queue");
pub const FINISHED: Key = Key::new("downloads.finished");
pub const CLEAR: Key = Key::new("downloads.clear");
pub const NOTHING: Key = Key::new("downloads.nothing");
pub const CANCEL_DOWNLOAD: Key = Key::new("downloads.cancelDownload");
pub const REMOVE_FROM_QUEUE: Key = Key::new("downloads.removeFromQueue");
pub const NOT_PAUSED: Key = Key::new("downloads.notPaused");
pub const NOT_RESUMED: Key = Key::new("downloads.notResumed");
pub const NOT_NOW: Key = Key::new("downloads.notNow");
pub const NOT_CANCELLED: Key = Key::new("downloads.notCancelled");
pub const NOT_MOVED: Key = Key::new("downloads.notMoved");
pub const NOT_CLEARED: Key = Key::new("downloads.notCleared");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (VERB_INSTALL, Message::Text("Install")),
    (VERB_UPDATE, Message::Text("Update")),
    (VERB_SWITCH, Message::Text("Switch")),
    (STAGE_WAITING, Message::Text("Waiting")),
    (STAGE_DOWNLOADING, Message::Text("Downloading")),
    (STAGE_PAUSED, Message::Text("Paused")),
    (STAGE_INSTALLING, Message::Text("Installing")),
    (STAGE_UPDATING, Message::Text("Updating")),
    (STAGE_SWITCHING, Message::Text("Switching")),
    (WAITING_FOR, Message::Text("Waiting for {name} to close")),
    (PAUSE, Message::Text("Pause")),
    (RESUME, Message::Text("Resume")),
    (CANCEL, Message::Text("Cancel")),
    (NOW, Message::Text("Download now")),
    (FINISHED_INSTALLED, Message::Text("Installed")),
    (FINISHED_UPDATED, Message::Text("Updated")),
    (FINISHED_SWITCHED, Message::Text("Switched")),
    (FINISHED_FAILED, Message::Text("Failed")),
    (RATE, Message::Text("{size}/s")),
    (SECONDS_LEFT, Message::Text("{count} s left")),
    (MINUTES_LEFT, Message::Text("{count} min left")),
    (HOURS_LEFT, Message::Text("{hours} h {minutes} min left")),
    (STEP, Message::Text("{index}/{total} - {title}")),
    (OF_TOTAL, Message::Text("{received} of {total}")),
    (TODAY, Message::Text("Today {time}")),
    (YESTERDAY, Message::Text("Yesterday {time}")),
    (ON_DATE, Message::Text("{date} {time}")),
    (NEXT, Message::Text("Next")),
    (QUEUE, Message::Text("Queue")),
    (FINISHED, Message::Text("Finished")),
    (CLEAR, Message::Text("Clear all")),
    (NOTHING, Message::Text("No downloads")),
    (CANCEL_DOWNLOAD, Message::Text("Cancel download")),
    (REMOVE_FROM_QUEUE, Message::Text("Remove from queue")),
    (NOT_PAUSED, Message::Text("Couldn't pause {name}")),
    (NOT_RESUMED, Message::Text("Couldn't resume {name}")),
    (NOT_NOW, Message::Text("Couldn't download {name} now")),
    (NOT_CANCELLED, Message::Text("Couldn't cancel {name}")),
    (NOT_MOVED, Message::Text("Couldn't move {name}")),
    (
        NOT_CLEARED,
        Message::Text("Couldn't clear the finished downloads"),
    ),
];
