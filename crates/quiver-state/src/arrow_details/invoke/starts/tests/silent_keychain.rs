use std::time::Duration;

use super::*;

const LONG: Duration = Duration::from_secs(3600);

pub(super) const NOT_AT_ALL: KeychainLimits = KeychainLimits {
    to_end: Duration::ZERO,
    to_run: Duration::ZERO,
};

pub(super) const ONLY_TO_RUN: KeychainLimits = KeychainLimits {
    to_end: Duration::ZERO,
    to_run: LONG,
};

pub(super) fn silent_rig(limits: KeychainLimits) -> (Rig, MemorySecrets) {
    let secrets = MemorySecrets::default();
    let file = Arc::new(MemorySettingsFile::default());
    let saved = SavedSettings::new(file, Arc::new(secrets.clone()));
    (rig_with_limits(saved, limits), secrets)
}

pub(super) async fn filled_rig(limits: KeychainLimits) -> (Rig, MemorySecrets) {
    let (rig, secrets) = silent_rig(limits);
    let port = variable("GAME_PORT", "number", false);
    rig.save(GAME, &port, "25565").await;
    rig.save(GAME, &token(), "hunter2").await;
    (rig, secrets)
}
