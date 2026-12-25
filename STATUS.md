STOPPED 4b7c4c04cc00a3a9d4408004fbde26dc48f16732
2026-12-25T23:21:54Z

# Report of this session

- Point 1 done: `docker/native/evidence` is gone. The capture scripts and `compare-boards` write into `target/pictures`, `cargo xtask perf` into `target/perf`; git ignores both. The decision log, `docs/e2e.md` and `docs/performance.md` follow; the numbers of the latter stay.
- Found on the way: `check-layout` did not look into TOML, ignore files, JSON, the desktop entry, plist and Markdown, and comments were left there. It sees them now and they are gone; the reasons that no document had yet are in `docs/`. The PR template and the draft reminder named make targets that don't exist; they name `make gate`.
- `core-version.local.example` held nothing but comments and is gone. `make fetch-sidecar` no longer copies it to `core-version.local`; a pin written there by hand works as before.
- Point 2 done: the second reader compared both sides function by function and found no functional regression. Five small notes:
  - a test had gone while its guard stayed (another arrow than Quiver asks for no release): it is back, in `invoke/starts/tests/release.rs`.
  - `gtk_thread.rs`: a job queued after `Settle` now runs after its answer. Jobs queued before it still come first, which is what it promises. Left.
  - `xtask/src/sidecar.rs`: a `core-version.local` that can't be read is an error now, where it was passed over. Left, since the rules forbid dropping it.
  - `transport/http.rs`: a TLS client that can't be built is an error of each request instead of a panic. Left.
  - `quiver-e2e/src/client.rs`: an empty answer to `wait.node` is an error instead of a made-up node. Left.
- Point 3 (full round), on 4b7c4c04:
  - passed: `cargo fmt --all --check`, `cargo deny check`, `cargo audit` (27 allowed warnings), `cargo machete`, `check-deps`, `check-ids`.
  - passed: type check of the whole workspace for x86_64-pc-windows-msvc, of `quiver-app` there also with all targets and `e2e-bridge`, no warning of ours; the crates without GPUI for aarch64-apple-darwin with all targets. Stand-ins took the place of the C compiler, so nothing was linked. `quiver-app` for macOS is not checked.
  - passed: the tests, 3301 passed, 0 failed, 48 ignored (they run in the E2E box only); before this session 3297.
  - passed: clippy for the workspace with all targets, and for `quiver-app` with `e2e-bridge`, warnings as errors.
  - not run: the scenarios of the E2E box, the packaging and signing for macOS.
- Point 4 not begun: no merge was made and nothing is half done in the tree. C3 to C5 are open in the four lines `check-layout` names. A trial merge of f34af5ba, thrown away, had two conflicts in the text: `quiver-platform/src/lib.rs` and `quiver-ui/tests/behaviour/tooltip/mod.rs`; the join has moved to 02e130c1 since.
- Stopped by the note of 23:21Z. No program runs on and nobody watches LEAD.md; a new session has to take it up.
- `check-layout` fails, as expected before the merge, only on `demo/collections.rs:1-2`, `quiver-ui/src/lib.rs:1`, `quiver-theme/src/lib.rs:1`.

# Report of the first session (up to e511168a)

## Done

- C1: `quiver-core-client/src/proxy` (it answered a web page of its own origin; its 300 seconds live on as `transport::ANSWER_LIMIT`), `quiver-core-client/src/bridge` (no stream was ever opened on it) and about 60 single items that only their own tests used. The list is at the end.
- C2: `src-tauri`, the scripts and figures of the former app, the parity checklist and the compiled Python are gone. The documents describe the app as it is.
- C3: outside the folders named under "Half done". New document: `docs/installing.md`.
- C4: outside the two crate attributes named below.
- C5: 76 files split. A file `x.rs` became a folder `x/` whose `mod.rs` names the same types.
- C6: the touched files: levels, flags, named numbers and statuses, errors that were dropped now reach the log.
- C7: `check-layout` sees comments, silenced lints, several types in a file and folders of more than 15 source files, for every file git knows. It does not check that a file bears the name of its type: about 220 files use the short name of their folder, such as `downloads/card.rs`.

A fault of my own, found and mended in 466a3849: since e06f0b26 the jobs of the GTK thread ran inside a future, and the process could abort when GTK turned its loop within a job. A test covers it; it aborts without the fix.

# Open questions

- `quiver-state/src/store/search_pass/mod.rs`, `set_query(next, discover)`: a flag; its callers in `views/search` always say yes. I would drop it.
- `quiver-state/src/console/entries/tone.rs`: `Tone::Ok` is never made, but `views/console/row.rs` names it. I would drop it with the views.
- `quiver-app/src/services/gtk_thread.rs`: a static `OnceLock`, since GTK has one main thread for a process. I would leave it.
- 195 lines of the compiler about unused items in `quiver-ui` and `quiver-theme`, most used by the gallery only. I left them.

# What the search for unused code named outside quiver-ui and quiver-theme

Paths are those of the base. Most of these went; an entry can also have stayed because the tests need it.

- app/bridge/spawn.rs function `spawn_detached` is never used 
- app/model/mod.rs function `handle` is never used 
- app/model/modals.rs method `ids` is never used 
- app/model/route.rs method `screen` is never used 
- app/services/core_api/mod.rs methods `with_retry` and `with_timeout` are never used 
- app/services/lifecycle/mod.rs field `events` is never read 
- app/services/release_vars.rs function `resolve_release_variables` is never used 
- arrow_host/message/headers.rs methods `contains` and `append` are never used 
- arrow_host/ws.rs function `ws_key` is never used 
- core_client/local/config.rs method `host` is never used 
- core_client/self_announce/mod.rs associated items `new`, `with`, and `snapshot` are never used 
- core_client/self_announce/mod.rs struct `MemoryAnnouncedRows` is never constructed 
- core_client/stores/memory.rs associated function `new` is never used 
- core_client/stores/memory.rs associated function `new` is never used 
- core_client/stores/memory.rs struct `MemorySettingsStore` is never constructed 
- platform/error.rs variants `Motion`, `Blur`, `Question`, and `WindowMenu` are n 
- platform/menu.rs method `actions` is never used 
- platform/paths.rs fields `cache` and `quiver_home` are never read 
- platform/paths.rs function `core_binary_in` is never used 
- platform/paths.rs function `default_socket_path` is never used 
- platform/paths.rs methods `cache_dir`, `quiver_home`, `core_binary_dir`, and `c 
- platform/question.rs method `goes_ahead_on_return` is never used 
- platform/question.rs struct `Question` is never constructed 
- platform/settings.rs constant `CONNECTIONS_FILE` is never used 
- platform/settings.rs constant `DEVICE_FILE` is never used 
- platform/settings.rs constant `DEVICE_ID_KEY` is never used 
- platform/settings.rs method `remove` is never used 
- state/arrow_app/hosting.rs method `holds` is never used 
- state/arrow_details/variable_form/mod.rs function `format_number` is never used 
- state/arrow_details/variable_form/variable_draft.rs associated function `of` is never used 
- state/connection/backend.rs struct `BackendPlatform` is never constructed 
- state/console/entries/tone.rs variant `Ok` is never constructed 
- state/core_api/mod.rs variant `Put` is never constructed 
- state/domain/release.rs enum `ReleaseResolveErrorKind` is never used 
- state/domain/release.rs function `is_release_resolve_error` is never used 
- state/domain/release.rs struct `ReleaseResolveError` is never constructed 
- state/domain/release.rs struct `ResolvedReleaseAsset` is never constructed 
- state/dto/arrow_event.rs struct `ArrowEventDto` is never constructed 
- state/dto/manifest.rs fields `namespace`, `name`, `description`, and `tags` are nev 
- state/dto/manifest.rs fields `variables` and `readme` are never read 
- state/dto/search.rs field `query` is never read 
- state/dto/search.rs field `status` is never read 
- state/i18n/format.rs function `format_number_fixed` is never used 
- state/i18n/mod.rs method `locale` is never used 
- state/library/tree.rs method `host` is never used 
- state/observable.rs method `revision` is never used 
- state/persistence/entity_cache.rs associated function `in_memory` is never used 
- state/persistence/entity_stream.rs method `reseed` is never used 
- state/persistence/key_value.rs associated function `new` is never used 
- state/persistence/key_value.rs struct `InMemoryKeyValueStore` is never constructed 
- state/queries/arrow.rs function `is_enabled` is never used 
- state/queries/collection.rs function `is_enabled` is never used 
- state/queries/keys.rs function `arrow_usage_key` is never used 
- state/queries/mutations.rs method `uninstall` is never used 
- state/saved_settings/unsaved_values.rs method `is_empty` is never used 
- state/settings/engine_state.rs constant `PORTS` is never used 
- state/settings/engine_state.rs method `port_was_rejected` is never used 
- state/settings/log_level.rs constant `LEVELS` is never used 
- state/settings/quiver_update/release.rs associated function `named` is never used 
- state/settings/quiver_update/row_reads.rs method `of_another_visit` is never used 
- state/store/search.rs method `phase` is never used 
- state/store/search/field_requests.rs methods `request_restore` and `clear_restore` are never used 
- state/tile/marks/platform_family.rs method `name` is never used 
- state/transport/ws_manager/subscription.rs method `unsubscribe` is never used 
