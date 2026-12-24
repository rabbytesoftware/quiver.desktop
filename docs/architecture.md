# Architecture

Quiver Desktop is a native Rust application on GPUI. Dependencies point one way; `cargo xtask check-deps`
enforces it (CI runs it) and `cargo xtask check-layout` enforces the file-size and naming rules.

## Crate graph

```
quiver-theme      (tokens, no deps)
quiver-platform   (paths, settings files, keyring, fd limit, menus, windows and where they open, the pages' native
                   views, the rule for links, names and places of downloads)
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
| `src-tauri/src/arrow_app/*` | `quiver-arrow-host` + `quiver-app/src/services/arrow_windows` + `quiver-app/src/arrow_windows` |
| `src-tauri/src/release/*`, `build.rs` | `quiver-release` |
| `src-tauri/src/fdlimit`, window config | `quiver-platform`, `quiver-app/src/window` |
| `src-tauri/src/menu.rs` | `quiver-app/src/menu`, `quiver-app/src/services/native_menu` |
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

## Arrow apps

Arrow apps render in a wry child webview (`quiver-app/src/services/arrow_windows/embedded`). The webview lies in a
window of its own (`quiver-app/src/arrow_windows`) or, until the screens open those windows, over the main window's pane
body. See `docs/arrow-apps.md` and `docs/decision-log.md`.

| Part of `quiver-app/src` | What it does |
| --- | --- |
| `arrow_windows/` | `OwnWindows`: one window for each arrow, what closing it does, and what a failed page does |
| `services/arrow_windows/` | The supervisor of the pages: one `Window` record and one pump for each |
| `services/arrow_windows/embedded/` | Makes the pages. `launch.rs` and `pages.rs` meet through `PageJob` on the page thread |
| `embedded/page/` | One page. `gate.rs` decides what a page may load, say and ask for, `page_downloads.rs` what it saves |
| `embedded/native/` | One file or folder for each system, all with the same functions |

The layers go one way: `services`, then `window`, then `menu`, then `arrow_windows`. `services` knows no window and no
menu: a page asks through a channel, and a native menu is given its light or dark by the caller.

`quiver-platform` holds what touches AppKit, X11 or Win32 and has no GPUI (`macos/`, `linux/`, `windows/`). `quiver-app`
touches a system directly in four places, because each needs a type of wry, muda or GTK:

- `embedded/parent/x11_lookup.rs`: Xlib, to find a window of this process.
- `embedded/native/windows.rs`: WebView2, for the shortcuts, for a page that closes itself, to hear a page's
  messages, and to free the text those calls return (`take_pwstr`).
- `embedded/native/linux/` and `embedded/photograph.rs`: GTK, gdkx11 and WebKitGTK.
- `services/native_menu/`: the system's menu, through muda or GTK.

## Windows

`quiver-app/src/window/` opens every window and looks after it. `quiver-platform::placement` holds the arithmetic.

| Part | What it does |
| --- | --- |
| `open.rs`, `window_plan.rs` | One way to open a window, for the main one and for an arrow's |
| `main_window.rs` | What only the main window has: the shell, the end of Quiver |
| `backing.rs` | See-through on macOS and Windows, opaque on Linux |
| `blur.rs` | macOS: the blur view, in the app's light or dark |
| `mode.rs` | Light or dark: the person's choice, or the system's while Quiver runs |
| `placing/` | Size, place, screen and maximized, under `quiver-window` and `quiver-window:<namespace>` |
| `closing/` | One way to close a window, by the person or by Quiver, and one way out of Quiver |
| `window_buttons.rs` | macOS: the traffic lights in the middle of a header, 44 px or 46 px high |
| `presenting.rs` | Windows: the switch that turns composition off. It is off |

A window's root paints nothing. What shows behind the content is the theme's to paint. A new window that would lie
exactly on another opens 24 px further down and to the right.

Closing the main window or quitting closes the arrows' windows first, sends no Stop, and ends the Core that Quiver
started. A Core that Quiver only found is left alone. The first Ctrl+C or termination signal quits that way. A second
one ends the process at once, for a quit that hangs. A terminal that hangs up is never a second one.

## E2E

Feature `e2e-bridge` (never in release artifacts) serves a JSON-RPC bridge; `quiver_mcp` exposes it as an MCP
server. See `docs/e2e.md`.
