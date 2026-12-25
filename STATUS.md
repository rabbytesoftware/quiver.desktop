STOPPED 8c637cb0
2026-12-25T03:50:52Z
controls 11f0d95d; base cca4a071 is merged in

Nothing is half done. The last commit, 8c637cb0, had only its own tests: the 6 of settings_dialog::places passed.
Not run on 8c637cb0: the workspace's tests, clippy, fmt --check, check-layout, check-deps, check-ids, the dark pictures of what it changes.

The last commit with every check is f58f685f: 3343 passed, 0 failed, 48 ignored, three times in a row; clippy -D warnings over all targets and
with the bridge, fmt, check-layout, check-deps, check-ids clean.
One commit before it, 98fb38a3, one run ended without a result for quiver-app: settings::core::failed_jobs::tests::
a_dependency_that_failed_is_told_with_the_reason_its_own_run_gives ran until the limit of 280 s. It did not come back in 3 whole runs and 32 runs
of its module under load. The cause isn't known.

Pictures at 77560f16: after/f58f685f whole set, light and dark; after/8c637cb0 only the tabs of an arrow's settings with long texts, light.

## The two readers
- Rules: a select or picker button that is disabled forgets the pointer; the demo's own parts are asked for only in the demo; a toast's corner is
  compared exactly; `open_app.rs` is named after its type; unused derives gone; both variables of the demo are in docs/e2e.md. That nothing
  shrinks when pressed is your 03:07 note; the decision log says so now.
- List against pictures: one difference, the text in fields of 32, see 03:19 1.

## Notes since c1588d61
- 03:19 1: done. "20": ink 327 to 337, middle 332, box 316 to 348. gpui paints a layer without the text style around it, so in every dialog the
  line height was 1.618 instead of 1.4; `LayerContent` carries the style now, for layers inside layers too. All fields are one: Engine's ink 145
  to 155 (one lower than before, middle 150 of 132 to 168), remote dialog baseline 263 (was 264).
- 03:19 2: done, the box begins at x 312 (padding 18). 03:19 3: done, `elevation::swatch`.
- 03:34: done. The scroll area has `min_w_0` on this branch since 4603dd36, cca4a071 hasn't. Tested with a long arrow at 1384 and 800; without it
  the test reads a right edge of 1274 instead of 1074.
- 03:44: done in 8c637cb0. General, Variables, Version with another version picked, Dependencies looked at 1384 and 800; Extensions only by test,
  Dependencies only by picture. A long value wraps, a long menu is cut.

## Open questions
1. rows.rs: the label of a row keeps at least a third of it when a value or menu is very long. The third is my choice, the design has no number.

## Report
- 1 to 5: done. A line outside the box is `Edge`, a quad (dialogs, popovers, tooltips, toasts, cards, rows, pills, the ring of Downloads, the
  editor's dots); the blur is halved in one place; 1.4 at the roots; no ligatures where text is tracked ("Settings": ink x 339 to 500, list 339 to 500).
- 6: done. Background, line and ink of buttons, icon buttons, word buttons, chips, selects, rows and the editor's buttons blend over 0.12 s, the
  track of a switch over 0.2 s. Nothing shrinks when pressed.
- 7, 8, 10, 12 to 17, 20: done; the table is in tests, within half a pixel (gpui puts boxes on whole device pixels).
  12: 144.4 with an address of two lines. 16: the text of every field was drawn at 14 instead of 13, that moved and cut numbers.
- 9 is of "shell". 11, 18, 19: nothing to change.
- 03:03: 1 see question 1. 2 done (300 in whole pixels for 299.5). 3 done: "7000" ends at x 1307, 12 px and the letter's own margin before the edge.
  4 done. 5 done, with its key and function. 6 done: the thumb came from a pointer that had left the window. 7 done: one filled shape.
- Baseline of plain text: one element, `words(..)` in quiver-ui, used by all controls and by every page and dialog of this part. Measured on
  tabs, labels, chips, section rows: at 1x all on the designed pixel, at 2x at most one device pixel off (0.5). Left: later lines of a text that
  wraps keep gpui's own rounding; the console's lines weren't measured.
- Titles of dialogs are one line. Manifest, several platforms, the code, removing a host, Quiver's versions: shown by the demo or the tool.
- Bold titles on Windows: second way (no SemiBold in master 03507d02 nor in release 2.0.0, zip sha256 53b41557...cabffd). Our file with one STAT
  value, sha256 71cf826c...a0f3f38. Not seen on Windows.
- Nothing of this was seen on Windows or macOS.

## for the others
- Plain strings beside icons: `quiver_ui::words` keeps wrapping, unlike CutText.
- lists: views/search/parts/top.rs:38 has an auto margin beside a gap. page: quiver-ui/src/tiles/large/large_card.rs:206,217 too.
