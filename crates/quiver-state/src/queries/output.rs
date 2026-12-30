use crate::arrow_details::last_line::last_line;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::LastReturn;
use crate::dto::output::OutputDto;
use crate::namespace::namespace_segment;
use crate::Result;

pub async fn fetch_last_printed(
    api: &dyn CoreApi,
    row: &str,
    run: &LastReturn,
) -> Result<Option<String>> {
    let row = namespace_segment(row);
    let path = format!("/v0/runtime/{row}/output?method={}", run.method_name());
    match api.get::<OutputDto>(&path).await {
        Ok(output) if output.is_of(run) => Ok(last_line(&output.text)),
        Ok(_) => Ok(None),
        Err(err) if err.is_not_found() => Ok(None),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};

    const PATH: &str = "/v0/runtime/a%40v1/output";

    fn install() -> LastReturn {
        LastReturn {
            execution_id: Some("2".into()),
            method: "_install".into(),
            ..LastReturn::default()
        }
    }

    #[tokio::test]
    async fn what_another_run_printed_is_not_taken_for_its_own() {
        let line = Some("No space left".to_owned());
        for (id, expected) in [
            (json!("2"), line.clone()),
            (json!("1"), None),
            (json!(null), line),
        ] {
            let api = FakeCoreApi::new();
            let output = json!({"text": "No space left\n", "execution_id": id});
            api.route(Method::Get, PATH, output);
            let read = fetch_last_printed(&api, "a@v1", &install()).await;
            assert_eq!(read, Ok(expected), "{id}");
        }
    }

    #[tokio::test]
    async fn the_last_line_is_read_and_a_method_without_output_has_none() {
        let api = FakeCoreApi::new();
        api.route(
            Method::Get,
            PATH,
            json!({"text": "Unpacking\nNo space left\n"}),
        );
        let line = fetch_last_printed(&api, "a@v1", &install()).await;
        assert_eq!(line, Ok(Some("No space left".into())));
        assert_eq!(api.calls()[0].path, format!("{PATH}?method=install"));
        api.route_error(Method::Get, PATH, 404, "method has no output");
        assert_eq!(fetch_last_printed(&api, "a@v1", &install()).await, Ok(None));
        api.route_error(Method::Get, PATH, 500, "disk");
        assert!(fetch_last_printed(&api, "a@v1", &install()).await.is_err());
    }
}
