FINISHED 89513f4e98bedb25e3a84e981bdd664448f63b23
2026-12-24T20:46:50Z

# Report

**1. The flaky test** (`2f89d5c`). Neither a missed press nor an overtaken save. Every test of the app leaked a whole tokio runtime, about 1000 threads and descriptors in one run. Without a free descriptor the theme's save fails, is only logged, and the old choice is read back. With a limit of 700 descriptors the test failed that way (there an earlier save failed too, so the colours were missing as well). The original run itself was not observed. Now a runtime ends with its test: 29 descriptors at the peak, green with a limit of 256. A second flaky test turned up and was mended: `model/hosts.rs`, `the_last_host_that_was_chosen_wins`, counted a request another thread hadn't sent yet. No test uses `debug_bounds` to prove that something is still shown or gone.

**2. Reduced motion** (`bac25bd`, `3bc95f0`, `413be0a`, `04d5756`, `fcdde8f`, `f6071fc`, `4dd95ea`, `5f8cd00`). `WantedMotion` is the one owner, and a glide can only be read with a `Moment`, which asks it. `Repeated` says what is essential. There is no shimmer and no flight of a card in this code. The caret's blinking belongs to gpui-component and stays.

**3. A toast that stays** (`88aee04`, `eb00a62`, `e049a18`). Auto or Pinned, one at a time. The X has the id `remote.toast.close`.

**Merge** (`9008581`). Nine lines of the other side printed what Core answered, or could, and one of them what a person typed; they now go through `Error::without_what_core_said`.

**After the note of 17:36Z**
- W1, W2 (`abac4107`): `quiver_core_client::Error::without_what_core_said`; quiver-state's uses the same words (`answered`). Besides the lines named, also `invoke/starts.rs`, `transport/ws_manager.rs` (now without a query), the two lines about malformed messages, and the errors for a malformed answer in `self_announce/api.rs` and `remote/pairing.rs`, which could quote it.
- W3 (`d50dbabe`): `main` chooses the services and hands them to `run`.
- W4, W7 (`74d35fa6`): `Toast` holds a `Close`. `ToastKeyboard` gives the keyboard back when the X goes, also when another toast covers it. While a second pinned toast is left, the X keeps the keyboard.
- W5 (`1ad6f1ef`): the test asks the model.
- W6 (`ecef8d1f`): what was read is worn also when the watch can't start.

**After the notes of 18:20Z and 18:21Z**
- 1, 7 (`5919402e`): `ToastKeyboard` doesn't record what a dialog had, also not once the dialog is gone. The new test fails without it. `Toast::on_close` takes the focus handle, `close_through` is gone.
- 5 (`48abf61f`): the test looks at whether the page has made its editor: not in Auto, but in Manual.
- 2, 3, 4, 6, 8 (`b4ebad00`): both messages of the transport leave out the query. The status 504 is needed (`extensions/removal.rs`, `TIMED_OUT`), so it stays, and `ApiError::is_unanswered` says that no answer came; then the transport's own text is logged. `malformed` gives serde's kind, line and column. Three texts of log lines in `flow.rs` were shortened.

**After the note of 18:26Z** (`d838a212`): the comment is gone. No other function this work changed has one.

**After the notes of 18:33Z**
- 9 (`8627d5b5`): `malformed` leaves the position out when serde has none.
- 10 (`8627d5b5`): an answer from the wire is never taken for the transport's own. Only the local proxy sets the header, and `TransportCoreApi` doesn't go through it, so nothing needed it there. Tested with a server that answers 502 with the header.
- 11 (`50804b86`): the shell asks `has_open_modal`, which knows what is drawn and not what is in the stack.
- 12 (`50804b86`): mended for every dialog and sheet at once. `BorrowedKeyboard` gives the keyboard back when the last one closes, unless the person moved it. Tested with a dialog, a sheet and the search inspector. The dialogs for adding and renaming a host took the focus themselves before they were drawn; they now name their first field with `first_focus`. In the step for the pairing code that is the code field, which had no focus of its own before.

**After the notes of 18:44Z and 18:45Z** (`cb4e350a`)
- 13: when the opener of a dialog or sheet is gone, the keyboard goes to what stands in its place in the same view: the next control, or the one before when it was the last. With no host left that is the Add button in the empty page. It also works when the opener goes after the dialog has closed, as a removal does.
  - One difference from the note: the views don't say where the keyboard goes. The kit knows what can be pressed in each frame and in which order (`quiver-ui/src/keyboard`), so every dialog and sheet is covered, also one opened over another.
  - Tested in the kit, by removing hosts in Remote one after another, and on an arrow's page whose Start became Stop under a dialog. Without the mechanism these tests don't pass. Not tested on their own: a real uninstall to its end, a row of the sidebar, the large card of Home, the cards, the updates in Settings.
  - "Next" is the next thing that can be pressed, not the next of its kind. After the last app in the sidebar that can be a button below the list; after a card's button that went away it is the next card.
- 14: tested with a dialog and a sheet.
- 15: it is now `record_where_it_is`.

**After the note of 19:00Z** (`282957e6`): `Page` and `Rows` of the keyboard tests have a file each. Nothing else changed.

**After the notes of 19:06Z to 19:21Z**
What was written for 13 (`cb4e350a`) and for the way of 19:07Z (`3ad157bc`) is out again; the places of claude/atlantis-shell are the only owner.
- 16 (`77a48beb`): a click by keyboard counts only when Enter or Space went down on the same control (`presses.rs`, used by `Pressable`, `TreeRow`, `Tile`). `SmallButton` acts when the key goes down, and not on a key that is only held. The mend the folder rows of the sidebar had of their own is gone. On X11 GPUI doesn't say that a key is held, so a held Enter still counts as new presses there.
- 22 (`77a48beb`): `quiver-ui/src/keyboard` and its calls are out.
- 23 (`5bda7778`): 654ac610 is merged (not 86501cee, which came later). `ModalsInWindow` remembers the opener and the places around it (`CameFrom`); `borrowed_keyboard.rs` and `modal_stay.rs` are gone. **One difference:** it still blurs in one case, when nothing had the keyboard before the dialog. Without that the keyboard stays on a field of the closed dialog, and opening it again trips the check that a dialog doesn't take the keyboard itself.
- 24 (`5bda7778`): places are the picture of a card with its buttons, the buttons of a large card, the buttons in a sidebar row, `RowTree`, `ScrollArea`, a dialog or sheet itself, and the shell's page around them all. The rows and the body of Settings name themselves, as before.
- 25, 26 (`5bda7778`): the toast uses `CameFrom` too; a row removed after the system's question leaves the keyboard to its list.
- 27, 28 (`788ea58f`): a place is now a thin node around its container and tracks nothing on it, so a control keeps its handle and a click on empty space goes to what is around.
- 29 (`788ea58f`): tested with the dialog inside the page and outside every place.
- 30 (`788ea58f`): `RowTree` and `CardGrid` also draw the row or card with the keyboard when it is out of view. Tested with a long list and a long grid, scrolled away and back. `a3a072dd`: the grid knows the card by its name and not by its place, so a list that changes meanwhile keeps it. Cost, not measured: while that card is out of view, the grid looks for it through the list on every frame; far down a list of a thousand cards that builds the data of hundreds of them.
- 31 (`788ea58f`): in an arrow's settings the button of an extension has an id for each action. The cards, those of Downloads and the notice on the arrow's page keep their id, because the end-to-end tests use it; their focus goes by their label. `collection.follow` still turns from Follow to Unfollow with the same id; it wasn't on the list.
- In the merge: the line "its answer was ..." in `settings/core/calls.rs` printed Core's words into the log. It now says only whether the change was refused.
- Tests, each with Enter twice and then Tab: a sidebar row, Remove host in the middle, last and only, Start that became Stop, a card, a dialog over a dialog, a toast over a button that has gone, a dialog whose opener goes before it is drawn. After an uninstall the opener, Settings, is still there, so it has the keyboard again and Install isn't pressed.

**After the notes of 20:10Z** (`f0684f2e`)
- 32: the value is taken when the key comes up. The new test closes the dialog without a key and sends a release alone; it fails with the old code.
- 33: each host has one handle for its tab, current or not (`TabHandles`), and the rail is a place. Tested with the tab that becomes the current one and with a removed host.
- 34: header, search, modes and footer of the sidebar are places. Tested with the build's readout that goes by itself.
- 35: `UnloadedTile` tells that it has the keyboard, and is in the test of 36.
- 36: already by name since `a3a072dd`. Tested with a card added first, one removed and the order turned round, each while the card is out of view.
- 37: Follow is `collection.follow`, Unfollow is `collection.unfollow`.
- 38: `load_listener.rs` and `load_watch.rs` stand in `macos/load`. **Not compiled here, please check on the Mac.**
- 39: `has_one` is gone since `a3a072dd`; `is_drawn_in` is `record_drawing`.
- Looked through quiver-app for controls without a place. Found: the edge of the sidebar that is dragged, everything of the sidebar that goes when it is hidden, and Details and Stop in an arrow's own window. There is now a place around the whole main window, and one in the header of an arrow's window. Outside of every place stands only the X of a pinned toast, whose keyboard `ToastKeyboard` gives back, and a dialog, which is a place itself.

**After the notes of 20:11Z** (`5f001728`)
- 32: tested with stand-ins for the system: a question, a menu and a `Select` opened with Enter and answered with Enter, and a question opened with the mouse after another control was pressed by keyboard.
- 40: `CardGrid` and the rows of the sidebar draw what has the keyboard with the ones before and after it, in the order of the list. Tested with the list scrolled away below and above, then Tab and Shift+Tab. No other list keeps its holder.
- The decision log says why a second Enter presses the opener again, and what a held Enter does on X11.

**After the notes of 20:25Z** (`3f2a1db6`)
- 41: `docs/e2e.md` names `collection.unfollow` with `checked`, and the ids of an extension's buttons in an arrow's settings, which had never stood there. No scenario of `crates/quiver-e2e` uses a changed id.
- 42: the test goes on: Enter twice leaves Settings open, then Escape and Tab lead to Inspect, and nothing was installed.

**After the notes of 20:28Z and 20:29Z** (`d92cc3d2`)
- 43: the test compares what has the keyboard right after the removal with the rail's own holder.
- 44: Retry keeps the keyboard when it is scrolled away, because the first row of the tree and the one beside it are always drawn. It stands nowhere else.
- 45: the place around the window can't know where its control stood. Tab from it goes to the window's first control and Shift+Tab to the last, no longer to the X of a toast. In an arrow's window Tab goes on to Details. Tested both.
- 46: a press ends with any release of Enter or Space on its control, also with another key held, and when the control loses the keyboard, is disabled, or the window loses the focus. GPUI has no way to hear every release in a window, so a release on something else isn't heard itself; it needs the keyboard to have moved, and that already ends the press.
- 47: `CardGrid` always draws its first and last card. Tested with two grids and a button before and after them, from far away in both directions, with an empty grid and with one card.
- 48: the same for the tree of the sidebar. The test that a long library draws only what is near now allows the last card.

**After the notes of 20:42Z** (tests only, up to `89513f4e`)
- 49: the test also asserts that the rail's holder isn't that of the whole window, which it takes from the sidebar's grip.
- 50: a toast is pinned in the test, so the order is seen.
- Each mend was taken out once: without the rail's place the first test fails, without the order of the window's place the second does.

## Checks on 89513f4e
- `cargo fmt --all --check`: passed
- `xvfb-run -a cargo test --workspace --no-fail-fast`: 2775 passed, 0 failed, 1 ignored
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo xtask check-layout`, `check-deps`, `check-ids`: passed
- `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, with stand-ins for the C tools: passed
- 23 to 31 were read by somebody who wrote nothing. Mended after it: the card known by its place in the list, and a type in a file with another name. A second reading of that change found no fault. What came after 5f001728 was read by the two reviews up to 6fda2fe6.
- At `d92cc3d2` clippy refused a type in a test; it is mended since `6fda2fe6`.
- At `5bda7778` `check-layout` failed (a test file over 500 lines); it is mended since `788ea58f`.

## Not checked
- macOS: not compiled since e049a18. Behind it now are the merge (`quiver-platform/src/macos/alert.rs`, `services/native_alert/sheet.rs`), `services/motion/mod.rs` and the new folder `quiver-platform/src/macos/load`.
- Windows only compiles; its tests have not run.
- A held key on a real X11 session.
- The end-to-end scenarios were not run, and nobody looked at the toast or the X on a screen.

## Chosen
- The X's resting ink is mixed with the card, not see-through as in Crowbar.
- A pinned toast lets no click through to what is under it.
- While a dialog is open it keeps the Tab key, so the X is reached by keyboard after it closes. The pointer reaches it at any time.
- On Linux GTK now starts with Quiver and not with the first menu. The window doesn't wait for it.
- Dialogs fade with the kit's own glide, not GPUI's `with_animation`.

## The flaky test that was there before
`a_start_after_a_stop_is_not_lost_with_the_start_before_it` in quiver-state is mended by claude/atlantis-shell (`d45c39fc`), which is now merged.
