use std::time::Duration;

use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::Home;
use crate::dto::home::{to_home, HomeDto};
use crate::queries::QueryState;
use crate::Result;

pub const POLL: Duration = Duration::from_millis(3000);

pub async fn fetch_home(
    api: &dyn CoreApi,
    shown: Option<Home>,
) -> Result<Home> {
    match api.get::<HomeDto>("/v0/home").await {
        Ok(dto) => Ok(to_home(dto)),
        Err(err) if err.is_not_found() => Ok(Home::default()),
        Err(err) if err.is_not_ready() => Ok(Home {
            refreshing: true,
            ..shown.unwrap_or_default()
        }),
        Err(err) => Err(err),
    }
}

pub fn refetch_interval(read: &QueryState<Home>) -> Option<Duration> {
    let is_incomplete = read.data.as_ref().is_some_and(Home::is_incomplete);
    (is_incomplete || read.error.is_some()).then_some(POLL)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::HomeShelf;

    #[tokio::test]
    async fn maps_the_snapshot() {
        let api = FakeCoreApi::new();
        api.route(Method::Get, "/v0/home", json!({"shelves": [{"id": "s", "title": "T", "refreshed_at": null, "arrows": []}], "refreshing": true}));
        let home = fetch_home(&api, None).await.unwrap();
        assert_eq!(home.shelves.len(), 1);
        assert!(home.refreshing);
    }

    #[tokio::test]
    async fn a_404_has_no_shelves_and_a_503_keeps_what_is_shown() {
        let api = FakeCoreApi::new();
        assert_eq!(fetch_home(&api, None).await.unwrap(), Home::default());
        let shown = Home {
            shelves: vec![shelf(Some("2026-12-25T00:00:00Z"))],
            refreshing: false,
        };
        let starting = Home {
            refreshing: true,
            ..shown.clone()
        };
        api.route_error(Method::Get, "/v0/home", 503, "starting");
        assert_eq!(fetch_home(&api, Some(shown)).await.unwrap(), starting);
        api.route_error(Method::Get, "/v0/home", 500, "boom");
        assert!(fetch_home(&api, None).await.is_err());
    }

    fn shelf(stamp: Option<&str>) -> HomeShelf {
        HomeShelf {
            id: "s".into(),
            title: "S".into(),
            refreshed_at: stamp.map(Into::into),
            arrows: vec![],
        }
    }

    #[test]
    fn it_is_read_again_until_every_shelf_is_stamped_and_after_a_failure() {
        let stamped = shelf(Some("2026-12-25T00:00:00Z"));
        let home = |shelves, refreshing| {
            Some(Home {
                shelves,
                refreshing,
            })
        };
        let failed = Some("refused".to_owned());
        for (data, error, is_read_again) in [
            (home(vec![], true), None, true),
            (home(vec![stamped.clone(), shelf(None)], false), None, true),
            (home(vec![shelf(None)], false), None, true),
            (home(vec![stamped.clone()], true), None, true),
            (home(vec![stamped.clone()], false), None, false),
            (home(vec![stamped], false), failed.clone(), true),
            (None, failed, true),
            (None, None, false),
        ] {
            let read = QueryState {
                data,
                error,
                loading: false,
            };
            let expected = is_read_again.then_some(POLL);
            assert_eq!(refetch_interval(&read), expected, "{read:?}");
        }
    }
}
