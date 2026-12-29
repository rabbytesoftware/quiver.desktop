use crate::arrow_details::last_line::last_line;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::dto::output::OutputDto;
use crate::namespace::namespace_segment;
use crate::Result;

pub async fn fetch_last_printed(
    api: &dyn CoreApi,
    row: &str,
    method: &str,
) -> Result<Option<String>> {
    let row = namespace_segment(row);
    let path = format!("/v0/runtime/{row}/output?method={method}");
    match api.get::<OutputDto>(&path).await {
        Ok(output) => Ok(last_line(&output.text)),
        Err(err) if err.is_not_found() => Ok(None),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};

    #[tokio::test]
    async fn the_last_line_is_read_and_a_method_without_output_has_none() {
        const PATH: &str = "/v0/runtime/a%40v1/output";
        let api = FakeCoreApi::new();
        api.route(
            Method::Get,
            PATH,
            json!({"text": "Unpacking\nNo space left\n"}),
        );
        let line = fetch_last_printed(&api, "a@v1", "install").await;
        assert_eq!(line, Ok(Some("No space left".into())));
        assert_eq!(api.calls()[0].path, format!("{PATH}?method=install"));
        api.route_error(Method::Get, PATH, 404, "method has no output");
        assert_eq!(fetch_last_printed(&api, "a@v1", "install").await, Ok(None));
        api.route_error(Method::Get, PATH, 500, "disk");
        assert!(fetch_last_printed(&api, "a@v1", "install").await.is_err());
    }
}
