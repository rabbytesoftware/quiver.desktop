WORKING 22 done 77a48beb, then 23 24 25 26 after claude/atlantis-shell
2026-12-24T19:18:53Z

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

**After the notes of 19:06Z to 19:17Z** (in work)
- 16 (`77a48beb`): a click by keyboard counts only when Enter or Space went down on the same control, in `Pressable`, `TreeRow` and `Tile`. `SmallButton` acts when the key goes down and no longer on a key that is only held. The sidebar had a mend of its own for this in its folder rows; it is gone. On X11 GPUI doesn't say that a key is held, so there a held Enter still counts as new presses.
- 22 (`77a48beb`): `quiver-ui/src/keyboard`, its `control_drawn` calls and its tests are out. Until 23 is done, the keyboard of a dialog whose opener went stays on what is gone, as at `8627d5b5`.
- A card's button whose word changes (Start, Stop) is another control for the keyboard, so Enter on Start's place doesn't stop.
- 23, 24, 25, 26: wait for claude/atlantis-shell to finish. Nothing speaks against them.

## Checks on 282957e6
- `cargo fmt --all --check`: passed
- `xvfb-run -a cargo test --workspace --no-fail-fast`: 2626 passed, 0 failed, 2 ignored
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo xtask check-layout`, `check-deps`, `check-ids`: passed
- `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, with stand-ins for the C tools: passed
- Two separate readings of the diff, both before e049a18; what came later was not read by anyone else.

## Not checked
- macOS: compiled and tested by you at e049a18; its files have not changed since, but `services/motion/mod.rs`, which uses them, has.
- Windows only compiles; its test has not run.
- The end-to-end scenarios were not run, and nobody looked at the toast or the X on a screen.

## Chosen
- The X's resting ink is mixed with the card, not see-through as in Crowbar.
- A pinned toast lets no click through to what is under it.
- While a dialog is open it keeps the Tab key, so the X is reached by keyboard after it closes. The pointer reaches it at any time.
- On Linux GTK now starts with Quiver and not with the first menu. The window doesn't wait for it.
- Dialogs fade with the kit's own glide, not GPUI's `with_animation`.

## A flaky test that was there before
`quiver-state/src/arrow_details/invoke/starts_tests/silent_keychain.rs:448`, `a_start_after_a_stop_is_not_lost_with_the_start_before_it`, sometimes gets `UnderWay` instead of `Sent`: 2 of 700 runs at e049a18, 2 of 150 later, and once in a full run. That code is the same as at 42ba5067, so it was left alone. It may be a race in how starts are handled and not only a weak test.
