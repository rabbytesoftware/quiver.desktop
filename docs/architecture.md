# Architecture

Quiver Desktop is a native Rust application on GPUI. Dependencies point one way; `cargo xtask check-deps`
enforces it (CI runs it) and `cargo xtask check-layout` enforces the file-size and naming rules.

## Crate graph

```
quiver-theme      (tokens, no deps)
quiver-platform   (paths, settings files, keyring, fd limit, menu/window specs)
quiver-core-client(transports, sidecar, remote, ConnectionManager, proxy, WS bridge, console exec, self-announce)
quiver-arrow-host (arrow-app:// protocol, hosts, CSP, injection, registry, helper IPC)  -> core-client
quiver-release    (release resolution, build stamp)                                    -> core-client, platform
quiver-state      (stores, queries, listeners, feature view-models, i18n)              -> core-client, release, arrow-host, platform
quiver-ui         (GPUI Coss component kit + gallery)                                  -> theme, gpui
quiver-e2e        (debug control bridge protocol/server/client/MCP)                    -> no app crates
quiver-app        (views, services glue, binaries)                                     -> everything above
xtask             (check-deps, check-layout, gate)
```

The no-GPUI crates (`theme`, `platform`, `core-client`, `arrow-host`, `release`, `state`) may not depend on
`gpui` or `tauri`. `quiver-app` is the only crate that wires them to the UI.

## Rules

- Files under 300 lines, hard limit 500. No `utils`/`helpers`/`common`/`misc` modules.
- `thiserror` per library crate; `anyhow` only in `quiver-app` and `xtask`.
- No `unwrap`/`expect` outside tests (workspace clippy lints).
- Views hold no business logic: decisions live in `quiver-state`.

## Module mapping (Tauri/React -> Rust)

| Old | New |
| --- | --- |
| `src-tauri/src/connection/*` (local, remote, manager, proxy, bridge, transports) | `quiver-core-client` |
| `src-tauri/src/console.rs` | `quiver-core-client::console`, `quiver-state::console` |
| `src-tauri/src/arrow_app/*` | `quiver-arrow-host` + `quiver-app/src/services/arrow_windows` + `bin/arrow_window` |
| `src-tauri/src/release/*`, `build.rs` | `quiver-release` |
| `src-tauri/src/fdlimit`, `menu.rs`, window config | `quiver-platform` |
| `src-tauri/src/lib.rs` (setup, shutdown) | `quiver-app/src/services/lifecycle.rs`, `main.rs` |
| `src/lib/core-store/*`, `src/lib/*` data layer | `quiver-state` (`domain`, `dto`, `store`, `listeners`, `queries`, `persistence`) |
| `src/index.css` tokens | `quiver-theme` |
| `src/components/ui/*` (Coss) | `quiver-ui` |
| `src/features/<name>` | `quiver-state/src/<name>` (model) + `quiver-app/src/views/<name>` (view) |
| `src/arrow-shim/shim.js` | `quiver-arrow-host/assets/shim.js` |
| `e2e/*` (WebdriverIO) | `quiver-e2e` bridge + `quiver-e2e/tests` |

Features: arrow-app, arrow-details, collection, collections, console, first-launch, home, library, recommended,
remote, search, settings, shell, sidebar.

## Answers from quiver.core

`quiver-state::transport::api` reads every answer, `transport/envelope.rs` holds the envelope: `success`, `error`,
`code`, `detail`, `data`.

- A failure becomes an `ApiError` with the status, `code` and `detail`. `error` is for people and never decides
  anything. A status of 0 means no answer came. An older quiver.core sends no `code`.
- Only a `GET` is retried, and only on a 502 or 504 that Desktop's own proxy marked.
- A body that isn't an envelope reads as no body. A 202 with an envelope keeps its data, such as a job's id.

### Contract examples

`crates/quiver-state/tests/fixtures/contract/` holds quiver.core's example of every body and live message, byte for
byte, and `source.txt` names the commit they come from. The examples change in quiver.core first and are then copied
again.

`tests/contract.rs` has one check for each file, in `tests/contract/`. It fails when the files and the checks aren't
the same set, and runs every check on its file. A check decodes the example and compares it with a whole expected
value. Fields that Desktop's types don't have are ignored. What an arrow prints has no type in Desktop, so those three
are compared as JSON. Requests are compared the other way: what Desktop sends must be the example.

`FakeCoreApi::with_examples` answers with the same files.

## Search

One search has two lanes, and both end in `SearchStore`:

- **Local**: `GET /v0/search`, sent as soon as the words are known. A new answer replaces the one before.
- **Network**: a discovery job, started by Enter or after 600 ms without typing, whose results arrive one by one. They
  have no score, so they stay in the order they arrived.

What the store keeps, and why:

- The local answer can arrive after the network pass has begun. It fills its shelf and never takes the phase back.
- The job's summary is kept in the store, because quiver.core forgets the job 30 seconds after the pass ends.
- `submit_query` and `restore_query` carry the words, not a flag. The field and the page are siblings, and the words may
  change between the request and the moment the page takes it.
- Restoring a page isn't a new search. The local lane runs again, and the network isn't asked.
- New words cancel both lanes. Enter cancels only the network pass, so the local answer that is on its way still counts.
  That is why `Control` has two generation counters.
- Closing the stream is how a pass is cancelled. quiver.core has no request for it.
- Both lanes ask with this computer's platform. The local lane asks for quiver.core's largest `limit`, 100, because
  sorting and narrowing work on the answer Desktop holds.
- For one frame after the route changes, the store may still hold the answer to the words before. The page shows an
  answer only when its words are the store's.

`SearchEntry.namespace` has no version, and `versions` carries them. `installed` means the library holds it. `known`
also covers what the vault has seen. A `ListedArrow` puts the row of the library beside the result, and a card takes its
state and its version from that row.

## Library tree

The saved tree has the order, the folders and what is folded. Each host has its own. A tree knows its host: it is saved
under it, and it ignores a catalog that comes from another. `LibraryTree::follow` is the only way a catalog reaches it:
a row that changed version takes its old place first, and arrows are added and removed after that, only from a catalog
that is `Ready`. A catalog that is still loading, or that failed, would otherwise empty the tree.

## Notes for the views

- A card acts on the version it shows. `TileInput::from_listed` has the namespace of the row, with its version, and a
  view passes it on as it is. The old tiles don't: `listed_input` in `quiver-app/src/views/tiles` replaces it with the
  bare namespace, because the old routes and the old sidebar compare bare ones. The new tiles must not copy that.
- GPUI ends a text in "…" only when its box has a definite width. In a box that shrinks, such as a host's name in the
  sidebar's top row, `TrackedText` paints the text and shortens it.

## Starting the app

The window's thread isn't a thread of the async runtime. `app::run` enters the runtime for its whole life, so a
`tokio::spawn` that a view reaches without a handle doesn't stop the app. GPUI has no HTTP client of its own, so
`app::run` gives it one for remote images.

## Arrow apps

Arrow apps render in a wry child webview embedded over the main window's pane body
(`quiver-app/src/services/arrow_windows/embedded`). See `docs/decision-log.md`.

## E2E

Feature `e2e-bridge` (never in release artifacts) serves a JSON-RPC bridge; `quiver_mcp` exposes it as an MCP
server. See `docs/e2e.md`.
