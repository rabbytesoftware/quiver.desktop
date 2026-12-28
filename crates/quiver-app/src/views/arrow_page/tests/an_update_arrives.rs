use super::*;

#[gpui::test]
async fn the_menu_keeps_its_place_when_an_update_arrives(cx: &mut TestAppContext) {
    const MORE: &str = "arrow.more";
    let method = |name: &str, kind: &str| {
        json!({
            "name": name, "kind": kind, "available_in": ["ready"],
            "consent": {"required": false, "permissions": []}
        })
    };
    let methods = json!([method("execute", "lifecycle"), method("backup", "custom")]);
    let rig = page_shown(&ALONE, json!({ "methods": methods }), cx).await;
    let before = rig.window.debug_bounds(MORE).unwrap();
    let ahead = json!({"ref": "v3", "commit": "c"});
    let extra = json!({"methods": methods, "available": ahead});
    serve(&rig.core, GAME, extra);
    let key = arrow_detail_key(GAME);
    rig.app
        .read_with(rig.window, |app, _| app.services.queries.invalidate(&key));
    let update = "arrow.action.update";
    wait_for(&rig.arrow(), rig.window, |arrow| {
        arrow
            .detail()
            .is_some_and(|detail| detail.available.is_some())
    })
    .await;
    rig.window.run_until_parked();
    assert!(rig.window.debug_bounds(update).is_some());
    assert_eq!(rig.window.debug_bounds(MORE), Some(before));
}
