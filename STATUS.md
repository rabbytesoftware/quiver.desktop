FINISHED 38702c96
2026-12-24T17:29:06Z

# Report

## Faults that are open, the worst first

1. **A failed install doesn't show what the program printed.** Core keeps the last lines on the failed step and `quiver output` has them. The notice says only "run: process exited with non-zero code: 7". Place: `quiver-state/src/arrow_details/run_failure.rs`. `failed_install` is red for it.
2. **A running arrow can't be updated from the app.** `arrow.settings.update` isn't on the Version page of its Settings. `update_running` presses that id and is red for it. With the update started through Core it passed: the arrow ran on until the download was done.
3. **The name on a banner still breaks into a line for each word at 22f55a91**, and lies over the description, the notice or the progress. Seen at 1200x775 with "E2E Needs Tool" and "E2E Broken", on their own pages.
4. **The console can stay empty.** Once in nine runs Core's log shows the stream `/v0/console/logs` ending 0.4 ms after it was connected. The app opened no other one in 90 seconds, although Core's log went on. The place isn't known. The console is being rebuilt, so look for it there.
5. Small, Core: `quiver output` gives the last 200 lines and has no flag for more. The arrow specification says at the top that `uninstall` may be `[]`; beside an install with a `run` step that is refused.
6. Small, Core: the progress of a download that stalls isn't told to its end, because progress is only sent when bytes come.

## Mended in the app

- The black window at the start on X11. The cause is proven by a trace: GPUI's main thread reads `MapNotify` while it waits for another answer and never looks at it again. 40 of 40 starts paint; before, 2 of 8 didn't.
- The window opens where it was, also after a second restart. Both are in `docs/decision-log.md`, "A window on X11". Tried only with openbox at a scale of 1, not with GNOME, KDE, several screens or another scale.

## Scenarios

38 of the 39 ran, each on a home of its own, against Core ef042e40; `queue`, `dependency_job`, `update_running` and `port_added` against 3313fd10. The last whole run was at 75e1f7cd. After it only `method_beside` and unit tests changed.

- Red for faults 1 and 2: `failed_install`, `update_running`.
- Red in that run and since then right: `method_beside` (my mistake, mended, 3 of 3) and `console` (fault 4, 8 of 9 in all).
- Skipped: `quiver_chat_runs_sandboxed`, there is no checkout of quiver.chat here. The runner calls it a pass.
- The other 34 pass. All twelve new checks exist; ten are green.

## The harness

- No sleep, retry or polling is left in `crates/quiver-e2e` and in the bridge. Waits are on Core's WebSocket, `wait.state` (new), inotify, X events and the end of a process. Still there: `xdotool`'s own pauses between keys and clicks, and the `sleep` loops of the shell scripts in `docker/e2e`, which I didn't touch.
- An arrow's own window: `arrow-window.<ns>`, with `.state`, `.details` and `.stop`.
- `check-ids` reads what is passed to the calls, whatever its first part. `docs/e2e.md` says what it can't see.
- A press on something outside the window is refused. Before, it hit whatever lay there and counted as done.
- A home ends every process that lives in it and removes its folder, also when the scenario fails.
- `tile.<ns>.badge` stays as it is, as answered.

## Checks at 38702c96

- `cargo fmt --all --check`: ok
- `cargo clippy --workspace --all-targets -- -D warnings`: ok. With `-p quiver-app --features e2e-bridge`: ok
- `xvfb-run -a cargo test --workspace --no-fail-fast`: 2566 passed, 0 failed, 1 ignored. Without an app to drive, the scenarios skip themselves there.
- `cargo xtask check-layout`, `check-deps`, `check-ids`: ok

## What I chose, and what isn't certain

- The scenarios ran in namespaces of this machine and not in the Docker box, with the same `run-native.sh`.
- `libc`, `futures-util`, `tokio-tungstenite` and `x11rb` are new for the tests of `quiver-e2e`. All were in `Cargo.lock` already.
- Core takes a running arrow back after it replaced itself, so two scenarios expect "running" instead of "detached". No scenario shows the glyph "needs attention" any more.
- The version picker is expected only of a Core that has the download queue.
- A separate reviewer read the harness at a2dc82f0. The window mend and the last changes have had no second reader.
- Not done: a link in an arrow's README. `page_links` covers the links in its own window.
