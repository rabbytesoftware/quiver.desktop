use crate::stores::SettingsStore;
use crate::Result;

const DEVICE_STORE: &str = "device.json";
const DEVICE_ID_KEY: &str = "device_id";

pub(super) fn device_id(settings: &dyn SettingsStore) -> Result<String> {
    if let Some(id) = settings
        .get(DEVICE_STORE, DEVICE_ID_KEY)
        .and_then(|v| v.as_str().map(str::to_string))
    {
        return Ok(id);
    }
    let id = uuid::Uuid::new_v4().to_string();
    settings.set(
        DEVICE_STORE,
        DEVICE_ID_KEY,
        serde_json::Value::String(id.clone()),
    )?;
    Ok(id)
}
