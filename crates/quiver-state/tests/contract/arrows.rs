use quiver_state::dto::arrow::{
    ArrowDetailDto, ArrowEventDto, ArrowListResponseItemDto, InferenceDto,
};
use quiver_state::dto::collection::CollectionDetailDto;
use quiver_state::dto::extension::{AcceptedTypeDto, ExtendsDto};
use quiver_state::dto::home::HomeDto;
use quiver_state::dto::platform::PlatformDto;
use quiver_state::dto::search::SearchResultDto;
use quiver_state::dto::usage::UsageDto;

use super::example::read;
use super::methods::game_methods;

const CROWBAR: &str = "github.com/char2cs/crowbar@stable";

fn theme() -> Vec<AcceptedTypeDto> {
    vec![AcceptedTypeDto {
        key: "theme".into(),
        label: "Theme".into(),
        plural: "Themes".into(),
    }]
}

fn extends_crowbar() -> ExtendsDto {
    ExtendsDto {
        parent: "github.com/char2cs/crowbar".into(),
        extension_type: "extension".into(),
    }
}

fn usage() -> UsageDto {
    UsageDto {
        bytes: 412_345_678,
        files: 1204,
        measured_at: "2026-12-23T14:05:00Z".into(),
    }
}

fn assert_found(found: &[SearchResultDto]) {
    assert_eq!(found[0].accepts, Some(theme()));
    assert_eq!((found[0].stars, &found[0].extends), (Some(1240), &None));
    assert_eq!(found[1].extends, Some(extends_crowbar()));
    assert_eq!(found[2].stars, None);
    assert_eq!(found[2].confidence.as_deref(), Some("medium"));
    assert_eq!(found[2].host_confidence.as_deref(), Some("high"));
}

#[test]
fn an_arrow_a_parent_and_an_extension_read_their_new_fields() {
    let game: ArrowDetailDto = read("arrow_detail.json");
    assert_eq!((game.stars, game.usage), (Some(1240), Some(usage())));
    assert_eq!(game.methods, Some(game_methods()));
    assert_eq!(
        (game.extends, game.accepts, game.parent),
        (None, None, None)
    );
    assert_eq!(game.inference.unwrap().platforms.unwrap().len(), 2);

    let parent: ArrowDetailDto = read("arrow_detail_parent.json");
    assert_eq!(parent.accepts, Some(theme()));
    assert_eq!((parent.methods, parent.usage), (Some(vec![]), None));

    let extension: ArrowDetailDto = read("arrow_detail_extension.json");
    assert_eq!(extension.extends, Some(extends_crowbar()));
    assert_eq!(extension.parent.as_deref(), Some(CROWBAR));
    assert_eq!(extension.stars, None);
}

#[test]
fn the_library_reads_its_new_fields() {
    let library: Vec<ArrowListResponseItemDto> = read("arrow_list.json");
    let [crowbar, jira, blender] = library.as_slice() else {
        panic!("three arrows");
    };
    assert_eq!(
        (&crowbar.accepts, crowbar.stars),
        (&Some(theme()), Some(1240))
    );
    assert_eq!(
        crowbar.compatible_os.as_deref().unwrap(),
        ["darwin/arm64", "linux/amd64"]
    );
    assert_eq!(jira.extends, Some(extends_crowbar()));
    assert_eq!((jira.parent.as_deref(), jira.stars), (Some(CROWBAR), None));
    assert_eq!(blender.confidence.as_deref(), Some("medium"));
    assert_eq!(blender.host_confidence.as_deref(), Some("high"));
    assert_eq!(blender.stars, Some(0));
}

#[test]
fn the_live_arrow_messages_read() {
    let upserted: ArrowEventDto = read("arrow_upserted.json");
    assert_eq!(upserted.event, "upserted");
    assert_eq!(upserted.namespace, "github.com/char2cs/crowbar@nightly");
    assert_eq!(upserted.replaces.as_deref(), Some(CROWBAR));
    assert_eq!(upserted.stars, Some(1240));
    let removed: ArrowEventDto = read("arrow_removed.json");
    assert_eq!(
        (removed.event.as_str(), removed.namespace.as_str()),
        ("removed", CROWBAR)
    );
    assert_eq!((removed.replaces, removed.stars), (None, None));
}

#[test]
fn accepted_types_usage_and_platform_read() {
    assert_eq!(read::<Vec<AcceptedTypeDto>>("accepted_types.json"), theme());
    assert_eq!(read::<UsageDto>("usage.json"), usage());
    assert_eq!(read::<PlatformDto>("platform.json").platform, "linux/amd64");
}

#[test]
fn warnings_read_for_each_platform_and_for_the_whole_arrow() {
    let by_platform: InferenceDto = read("inference.json");
    let platforms = by_platform.platforms.unwrap();
    assert_eq!(platforms["darwin/arm64"].confidence, "high");
    assert_eq!(platforms["darwin/arm64"].warnings, Some(vec![]));
    let emulated = Some(vec!["emulated".to_string()]);
    assert_eq!(platforms["windows/arm64"].warnings, emulated);
    assert_eq!(
        (by_platform.warnings, by_platform.general_warnings),
        (emulated, None)
    );
    let general: InferenceDto = read("inference_general_warnings.json");
    assert_eq!(general.general_warnings.unwrap(), ["unpinned_rolling_tag"]);
}

#[test]
fn search_home_and_a_collection_read_the_extension_fields() {
    assert_found(&read::<Vec<SearchResultDto>>("search_results.json"));
    let home: HomeDto = read("home.json");
    assert_found(home.shelves.unwrap()[0].arrows.as_ref().unwrap());
    let collection: CollectionDetailDto = read("collection_detail.json");
    assert_eq!(collection.arrows[0].accepts, Some(theme()));
    assert_eq!(collection.arrows[1].extends, Some(extends_crowbar()));
    assert_eq!(
        (&collection.arrows[2].extends, collection.arrows[2].resolved),
        (&None, false)
    );
}
