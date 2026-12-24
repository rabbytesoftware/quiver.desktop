FINISHED 12c9769e
2026-12-24T19:20:17Z

## Faults of the app, the worst first
1. **Quiver itself ends when the window of an arrow closes, now and then.** GDK gets `BadWindow` (request 4 or 10: destroy or unmap a window) and leaves with status 1. Seen on Stop, and when Quiver closes after its Core was killed. The second one, repeated alone: 2 of 30 here, 2 of 24 with the app code of 38702c96, so it is older than this work. To see it: run `arrow_window` about twenty times in three boxes at once. The likely place, not proven: `services/arrow_windows/embedded/mod.rs:122` (`settled`) and `page_guard.rs:19`. When the run ends by itself, `pump.rs` (`window_gone`) lets the page go on another thread, so its `Destroy` can come after the `Settle` that the window waits for. The window is then gone before its page.
2. The streams that lose their first listener (`ws_manager.rs`): mended on the console branch. `console` stays red now and then here until then (2 of 12 with three boxes at once). In the hanging process there was nothing else: every runtime thread was idle, and the socket was closed on both sides.
3. A failed install doesn't show what the program printed (`failed_install`). A running arrow has no Update button (`update_running`). Both known.
4. The name on the banner in several rows (`banner_name`): mended on the page branch. Your `wrapping_box` wasn't tried here. With my own mend of the same kind the scenario is green, and without it red.
5. The name twice on a card whose banner can't be fetched: taken out here as you said. No scenario for it.
6. The raised card in the library: when the address needs two rows, the name lies over the letter (seen with `e2e-slow` on Discover, 194 px wide, `tiles/tile_art.rs`). Shorten the address, or move the letter? That is a question of design.

## Core (ef042e40)
Stop on a `detached` arrow answers 202 and the row becomes `ready`, but the process runs on (`signal: no process for namespace`). It is careful, but the person reads "stopped".

## The points of 18:18Z
1. Every scenario is ignored outside the box and none skips itself. **42 scenarios.** quiver.chat was never checked out for the box, so its scenario had never run. Both workflows and the compose file bring it now, and it passes. The workflows themselves haven't run. Its listening on port 8686 is now expected.
2. All windows of a title are read, and exactly one is asked for. The start counts as over when Quiver knows the arrow is at rest.
3. Done, no branch. It needs the Core with the queue.
4. No sleep and no asking again in the scripts. `run-all.sh` and the shell scenario are gone; that scenario is `headless_update` now. Three arrows that slept wait at a pipe instead.
5. `--delay` is 0. The native menu works with it: `row_menu` passed every time, more than eight runs.
6. to 9. Done.
10. `needs_attention`. This Core gets there only with a row saved by an older Core, so the scenario takes the births out of the store first.
11. Done with x11rb in `quiver-platform`, with a test. `x11-dl` is gone.

## The later notes
- `ws_manager.rs`, the wrapping texts and the cards are as at 38702c96.
- 3d13306f doesn't build by itself: files taken away for the next commit had slipped in. 444db463 and everything after it is whole.
- The line break in typed text: `enter_text` sent Return through the X server and nobody waited for it. The bridge now answers once Quiver got the key. The typed text was right in all 10 runs that got that far, with three boxes at once.
- The status stood still from 17:29Z to 19:13Z because my script for it failed without a word. Mended.

## Checks on 12c9769e
- `cargo fmt --all --check`, clippy for the workspace and for quiver-app with `e2e-bridge`, `check-layout`, `check-deps`, `check-ids`: ok.
- `cargo test --workspace`: 2529 passed, 0 failed, 43 ignored (the 42 scenarios and one older).
- All 42 scenarios: 38 pass. Red: `banner_name` (4), `failed_install` and `update_running` (3), `arrow_window::the_window_leads_to…` (1; it passed in the runs before).
- A second reader went through the changes up to 4d9e3d1e, and what was right is mended. The last two commits had no second reader.
- Not tried: the Docker image itself (its start script was, in part), another window manager, a scale other than 1.
