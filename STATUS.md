FINISHED 8674cd2f
2026-12-24T18:30:42Z

The review points are done at this hash, and so are the rest and the small points. What is behind it was read twice by somebody who wrote nothing; what was right in both readings is mended. What came after the second reading (a3723616 and later) was read by nobody else.

## Checks of 8674cd2f

| Command | Result |
| --- | --- |
| `cargo test --workspace --no-fail-fast` under Xvfb with lavapipe | 2653 passed, 0 failed, 1 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | no warning |
| `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, with stand-ins for the C compiler and the archiver, nothing linked | no error |
| `cargo xtask check-deps`, `check-layout`, `check-ids` | ok, ok, ok |
| `cargo fmt --all --check` | nothing to change |

e5ae777f with the same commands: 2598 passed, 0 failed, 2 ignored, nothing found by the others.

Not run: the end-to-end scenarios (they compile), anything on macOS, a real Windows. The build script that puts the manifest into quiver-platform's test program acts only on Windows.

## The last review points

- Toast of a check: "Quiver is up to date" only when both parts were checked in that round; otherwise it names the part, "Quiver Core is up to date". An old failure of the other part no longer keeps it back.
- Leaving Settings: the tests draw the shell, type, and go to another page with `navigate`.
- Changes of the config: one queue for each host, owned by the services. A page opened again gets the config after the changes that still wait. Tested with an answer held back. Each request goes to the connection in place at its turn, and only if that is the host it is meant for.
- `engine.rs`: old comment gone, `Rejection`, `ConfigView` and `PatchResult` have a file each.
- `a_start_after_a_stop_is_not_lost_with_the_start_before_it`: the fault was the test's. A stop with no time to wait can end before the first start has noticed it, and the next start then rightly joins the first. The test now waits for the first start to give up. Alone, 20 to 31 of 1500 runs failed before, 0 of 1500 now.

## The points of 18:18

- Escape in the search of Settings and the text of the PATH line are as they were at e5ae777f.
- `row_menu.rs` checks the separator again: the menu begins with "Install" and a separator, and with "Start" and a separator once it is installed. The scenario itself was not run; the same order was seen in the system's menu of the demo ("Start", separator).

## The local Core

- With quiver.core at ef042e40 and the real app: start, quit, start again at once; quit while Core starts (the app ends in 0.1 s, Core when its data is ready, the next Quiver waits for it); a Core started by hand stays after Quiver ends; `stop` and `start` by hand while Quiver runs, the new Core stays; a successor with our id is stopped. Run again at bc832a67; what came after it touches nothing of the local Core. The folder held by somebody else for 65 s: no failure shown, a new Core started after it. That one was run before the last changes.
- A stop left with a Core that migrates, whose sender has gone, is carried out. Tried in two ways: its databases locked, the request sent and the connection closed at once (it ended with 0 as soon as the locks were gone); its process halted while the request was left, then resumed (it ended with 0).
- A successor is ours only by its id, so silence is no longer enough to ask it to stop.
- An update that ends after Quiver has quit leaves a Core that runs. The next Quiver adopts it and never stops it. The decision log says so.
- A Core that has closed its socket and doesn't end is still killed after a minute, one that says "starting" never.

## The shell

- Seen and mended in the pictures: names in the sidebar cut in two fonts, long names of hosts, the Engine page 8 px too high, a long label under its switch at 800, fields without a line for the keyboard.
- Tab and Shift+Tab reach everything on every page at 800x600. A test for each page walks there and back through the shell, checks that every control it stands on is inside the window, and fails when the page doesn't follow. Only the colours in the theme's field are placed with the pointer; presets and buttons do the same by keyboard.
- The Downloads tab isn't shown for a host whose Core has no route for them.
- A Popover in a dialog: the cause was ours, a late layer was drawn without the ids around it.
- quiver-platform's test program named no version of the common controls. It has a manifest now, made with `embed-resource`, the crate GPUI uses for it: a new build dependency of quiver-platform.

## Chosen here

- A change that Core refuses after its page was left is told in a toast, in Core's words. Before, nobody learned of it.
- The text keys of the console that nobody uses are left to the branch that already removes them.

## To check on a Mac

`quiver-platform/src/macos/alert.rs`: one line, it asks `Question::goes_ahead_on_return` whether the button that goes ahead loses its key.
