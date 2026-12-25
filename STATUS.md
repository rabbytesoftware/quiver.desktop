WORKING the findings of the two reviewers and the notes of 03:19Z and 03:34Z, checks on f58f685f
2026-12-25T03:41:51Z
controls 11f0d95d; base cca4a071 is merged in

On c1588d61: the workspace's tests 3341 passed, 0 failed, 48 ignored (the scenarios of the box and one measurement); clippy -D warnings
over all targets, fmt, check-layout, check-deps and check-ids clean. Clippy with the bridge was clean one commit earlier.
Pictures: after/c1588d61 at a19366fc, automatic theme, light and dark, 1384 and 800, 1000, 1280, 1920 wide.
Two readers who wrote nothing are at it now (rules; list against pictures). What they find comes on top.

## Open questions
1. Placeholder grey: 118 in the light flat theme with 0.8 of the muted ink, the list says 117. No round opacity gives 117.
2. swatch_row.rs: the hairline of a swatch is a shadow with blur 1, written by hand; it doesn't go through the halved blur. Left as it is.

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
