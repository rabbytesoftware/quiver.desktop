use serde_json::Value;

use crate::core_api::{CoreApi, CoreApiExt};
use crate::dto::config::{to_config_display_rows, ConfigDisplayRow};
use crate::Result;

const CONFIG_PATH: &str = "/v0/config";
const SEARCH_SECTION: &str = "/running/search";

pub async fn running_search_settings(api: &dyn CoreApi) -> Result<Vec<ConfigDisplayRow>> {
    let config: Value = api.get(CONFIG_PATH).await?;
    let section = config.pointer(SEARCH_SECTION).and_then(Value::as_object);
    Ok(section.map(to_config_display_rows).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};

    #[tokio::test]
    async fn the_settings_are_those_core_runs_with() {
        let core = FakeCoreApi::new();
        for (config, rows) in [
            (
                json!({"running": {"search": {"hosts": {"min_stars": 3}}}}),
                vec![ConfigDisplayRow {
                    key: "hosts.min_stars".into(),
                    value: "3".into(),
                }],
            ),
            (json!({"running": {}}), vec![]),
        ] {
            core.route(Method::Get, CONFIG_PATH, config);
            assert_eq!(running_search_settings(&core).await.unwrap(), rows);
        }
    }
}
