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
answer in the `StartRequest`. Restart asks before it stops anything, and gives up when the stop fails or takes more
than five minutes.

A `StartRequest` names its host. A start takes one `PinnedApi` for that host and uses it to the end, so a switch in
between can't send one host's secrets to another. A request made for another host answers `HostChanged`.

A run or an update of Quiver's own row also carries its release, which `OwnRelease` finds.

### Saved settings

Ordinary values and answers are in `arrow-settings.json`. A sensitive value is only in the system's keychain, and the
file says that there is one. A value the keychain refuses is kept in memory until a run was accepted.

The file also has the library as Desktop last read it. A complete read from that host, together with its download
queue, says what happened to an arrow that was in it and is missing now:

- A job is switching it: it stays in the saved library until the job has ended.
- A finished job switched it, and the version it went to is there: its values move. They replace everything that version
  had, secrets too, as when Desktop sees the switch happen. A finished job counts once. The file lists the finished
  switches of the last queue under `finished_switches`, so an old job that is still in the queue moves nothing.
- One version of the arrow is newly missing and one is new, with nothing saved: it was switched, and its values move. A
  switch doesn't always have a job, for example when the arrow isn't installed.
- Another version of the arrow is still there: its values stay, because it isn't sure what happened. The file lists the
  version under `held`. A held version isn't newly missing at the next read, so it neither stops the switch of another
  version nor gives its values to one that is added later. When it is read again, it is no longer held.
- Known limit: after two switches in one absence, from A to B to C, where C still has held values, A's values are held
  and C keeps its own. Nothing is replaced.
- No version is left in the library: the arrow was removed, and the values, answers and secrets of all its versions are
  deleted, held ones too.

A `removed` message deletes at once. Values of an arrow that was never in the library stay, because they can be filled
in before it is added.

After a switch, the file names the account a secret still has. The secret gets its new account at the next chance, so a
locked keychain never loses it. No secret is written to an account that another version still uses:

- Every rename and every deletion is tried on its own. One that fails waits for the next time and stops no other.
- Saving a sensitive value tries the pending renames first. The value is kept for the next run when the keychain
  refuses it, or when its own account still has the secret of another version.
- A rename waits until its new account is free, so a chain of switches is renamed from its end.
- Two versions that traded places wait for each other, and both secrets can still be read from where they are. A new value
  for one of them replaces its old secret, which frees the account of the other.

The file lists the secrets that have to be deleted. An account goes on that list before a secret is written to it, and
comes off when the file says whose it is. So a secret that was cleared, removed or replaced in between, or that was
written just before Quiver closed, is deleted later. An account that a version still uses is never deleted.

Removing a connection deletes its values, answers and secrets, also those in memory:

1. The file notes `being_removed` for the host. If that fails, the connection stays and the removal is shown as failed.
2. The connection is removed. If that fails, the note is taken off.
3. The file keeps only the secrets to delete, without the note and without waiting for the keychain.

When Quiver closes in between, the next connect finds the note. A host that is still in the list keeps everything and
loses the note. The removal of a host that isn't in the list is finished. A removal that is still under way is left
alone.
 What can't be deleted then is tried again at every connect, for all
hosts in the file, although the host is gone from the list. From the moment it is removed nothing is saved for that host.
A host without the note that is missing from the list keeps everything, because a damaged list reads as an empty one.

The system can show a question for the keychain and keep it open for minutes. Whatever changes whose a secret is holds
`using_keychain` meanwhile, so a switch or a removal waits for a secret that is being written.

- The window's thread never calls what can wait there: `save`, `values_for_run`, `move_to`, `forget`, `keep_library` and
  `settle`. It adds that work to `SavedSettings::in_order` from a task. Work runs there one after the other, off the
  window's thread and off the threads that read messages.
- Messages of a host only add work. A removal never overtakes the switch before it, and a run that follows a switch waits
  until the values have moved.
- Locks are taken in this order, and none is held while one before it is taken: `seen` of a host's messages,
  `using_keychain`, `writing`, and last the ones inside a store, the file or the keychain. `seen` is released before
  `using_keychain` is asked for.

### Hosts without the new routes

A 404 without a `code` means that the host doesn't have the route. `Host::supports` then says no until the next
connection, and the part isn't shown. A 404 with a `code` is about the arrow or the job.

### Connections and the library

- Connecting to another host makes it the active one first, then tells who is active, then how it went. `Host` follows
  the second message, so it never names a host that is no longer active, even when the new one doesn't answer.
- The connection manager doesn't hold its lock while it dials: a reader would wait behind the switch. One switch runs at
  a time, and one that fails to prepare changes nothing.
- The streams are open before the status says ready, because quiver.core doesn't repeat what it sent before.
- `CatalogStatus::Ready` means that the whole library was read from the active host. A live message only changes rows:
  after a failed read the status stays `Error` until a read succeeds.
- A live message has no version, so the library is read again for it. An arrow that the read doesn't list isn't asked
  for twice.
- State for an arrow that isn't in the library yet is kept until its row arrives, for 256 arrows at most.
- The demo doesn't start the local connection. One that fails would clear the rows the demo filled in.

### Socket tests in quiver-core-client

Tests that open a socket take `SOCKET_TESTS` and run one at a time, because the deadlines they use are real and short.
The test that counts open descriptors runs in a process of its own, so no other test changes the count.

- A test that resets a connection does so after the upgrade has finished on both sides. On Windows a reset also throws
  away what was sent before it, and the dial would fail instead.
- A test that waits for a stream to end has a time limit only so that a mistake fails and doesn't hang the run.

### Answers through the local proxy

- A failure of the proxy itself is marked with `x-quiver-proxy`, and only a marked one is tried again. An error that
  quiver.core answered isn't marked. Every answer exposes the header, because a page can't read it otherwise.
- Every answer forbids being shown in a frame. `docs/arrow-apps.md` says why.
- `Host` isn't passed on, because it names the local proxy and not the remote host.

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
