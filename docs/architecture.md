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

Features: arrow-app, arrow-details, collection, collections, console, home, library, recommended, remote,
search, settings, shell, sidebar.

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

## Arrows in quiver-state

Every decision behind the arrow page, an app's extensions, downloads and saved settings is in `quiver-state`.

| Module | What it decides |
| --- | --- |
| `arrow_details/banner` | The main button, the icon buttons, the menu and the progress block, from the state and the job |
| `arrow_details/invoke` | Every start of a method |
| `arrow_details/version` | Channels, when Switch is offered, and the release of Quiver's own row |
| `arrow_details/variable_form` | The settings form and its limits, filled from what is saved |
| `consent` | Which permissions to ask for, and which an earlier yes covers |
| `extensions` | What is installed in an app, and what removing the app takes with it |
| `downloads` | The queue as the page shows it |
| `saved_settings` | An arrow's values and answers on one host |
| `arrow_app/hosting.rs` | When an arrow's window opens, comes forward and closes |

`arrow_details/old_page` and `arrow_app/old_pane.rs` serve the views from before this design. They go away with them.

### Starting a method

`Starts::start` is the only place that starts a method. It reads the arrow's detail, then checks that an extension has
its app, that the host has a build, that the permissions were agreed to and that the saved values are valid. When one of
these needs the person, it answers with a `StartAnswer` and has sent nothing. The caller asks and calls again with the
answer in the `StartRequest`. Restart asks before it stops anything. If Desktop connects to another host in between,
nothing more is sent, so one host's secrets never reach another.

### Saved settings

Ordinary values and answers are in `arrow-settings.json`. A sensitive value is only in the system's keychain, and the
file says that there is one. A value the keychain refuses is kept in memory until a run was accepted.

After a switch, the file names the account a secret still has. The secret gets its new account at the next chance, so a
locked keychain never loses it. A secret that couldn't be deleted is listed in the file and deleted later.

### Hosts without the new routes

A 404 without a `code` means that the host doesn't have the route. `Host::supports` then says no until the next
connection, and the part isn't shown. A 404 with a `code` is about the arrow or the job.

### Quiver's own row

Nothing in the manifest of Quiver Desktop can name the file to install, so its URL and checksum are found when Install
or Update is clicked. A release without a checksum is refused: quiver.core checks it, and would fail after the app was
already closed.

## Arrow apps

Arrow apps render in a wry child webview embedded over the main window's pane body
(`quiver-app/src/services/arrow_windows/embedded`). See `docs/decision-log.md`.

## E2E

Feature `e2e-bridge` (never in release artifacts) serves a JSON-RPC bridge; `quiver_mcp` exposes it as an MCP
server. See `docs/e2e.md`.
