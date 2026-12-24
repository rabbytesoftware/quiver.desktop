FINISHED 67915997
2026-12-24T19:53:13Z

The review points are done at this hash, and so are the rest and the small points. What is behind it was read twice by somebody who wrote nothing; what was right in both readings is mended. What came after the second reading (a3723616 and later) was read by nobody else.

## Checks of 67915997

| Command | Result |
| --- | --- |
| `cargo test --workspace --no-fail-fast` under Xvfb with lavapipe | 2672 passed, 0 failed, 1 ignored |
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

## The point of 19:43

14. Settings says why the job of an update failed, in Engine and in General, for Quiver Core and Quiver Desktop.

- `LastJob` (quiver_update/last_job.rs) reads it with the functions of the arrow's page (`failed_job`, `reason_of_job`), so the words are the same: "a file is not the one the manifest names", and for a step "a step of the arrow failed: exit status 1".
- The order is answer, job, last run. Where the row has a job, its last run isn't told by itself any more: every update of such a Core is a job, and the run of an older one came back after a cancelled job.
- It goes when an update is asked for, when a newer job is waiting, running, done or cancelled, and with a change of host.
- Updated since: a newer job tells it. A Core that was replaced without a job tells it by its version: the row has reached what the job was for, or is past it. A release that was taken back, so that an older one is ahead, still counts as failed once a check has found it.
- Tested: each stage of a newer job, a job of another arrow, a failed switch, a closed failure, the order, the versions, a new update that begins, and another host. Not run against a Core that has the queue.
- Chosen here: asking for an update in Settings closes the old failure on the page of the arrow too, for both read the same list. The failure of a switch is left to that page.

## The points of 18:59, 19:06 and 19:08: where the keyboard goes when its control has gone

- 10 and 12: the row holds the keyboard, always the row itself, and the page only when the row isn't drawn any more. Enter and Space do nothing there, Tab goes on to the first control. A control that is only disabled keeps the keyboard. `HeldPlace` and `focus_next` are gone, and `tab_place.rs` knows nothing of Settings.
- Tested: Enter twice and Space twice on Retry with a newer version known, in Engine and in General, starts no update; the same on a reset in Engine leaves the switch alone (General has no reset); a disabled control beside, still disabled and enabled again. The two tests in the app fail when the next control is given the keyboard as before.
- 11 and 13: while the window is in the background every frame notes what has the keyboard in the place, and the note is kept until the window is active. Tested with one control, with two, with a row, and with the keyboard moving on in the background; the last fails when only the first note is kept.
- All of it is in the decision log.

## The points of 18:50

6. A place that isn't drawn takes nothing; the next wider one does. Tested with a row that isn't built and one that is built and not drawn, in both orders of registration.
7. The blank line in `lib.rs` is gone.
8. Replaced by point 12. If somebody named another place in the meantime, `KeepsPlace` does nothing: tested with a container around the page, the widest case. What a removed host in Remote control does is left to claude/atlantis-motion; until that is merged the page holds the keyboard.
9. The border of a field is measured too. Tested with a click half a pixel inside its edge.

The test of 9 fails with the code taken back.

## The point of 18:47

`NearTheEdge` has a file of its own with its test, `near_the_edge.rs`. The other files changed since e5ae777f were looked through for the same: a stand-in type in the tests of `cut_text.rs` and an alias in those of `quiver_updates.rs` are gone too.

## The points of 18:32 and 18:35

1. `CutText` stands in the gallery, on the page "navigation", with a name that fits and one that is cut. Looked at in the running gallery.
2. A swatch, a `PickerButton` and the knob are pressed with Enter and with Space in tests.
3. A scroll area sets an earlier wish to scroll aside before its content is laid out and gives it back afterwards. Tested with a button and a search above a list, by Tab and by click, and with a page that still brings such a search into view.
4. A disabled button stays in the order of Tab, though Tab doesn't stop there. Tested with "More presets" pressed to the last page and with adding and removing a dot at the limit.
5. What is under the pointer moves only when it is cut. Tested with a field near the edge and one that is cut, by click and by keyboard.

Found with point 4 and mended too: a control that goes away when it is pressed, such as the reset of a setting, lost the place as well. How it is mended now stands under 12 above. Tested in the kit and with a reset in Engine.

With the code of points 3 to 5 taken back, their tests fail.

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
