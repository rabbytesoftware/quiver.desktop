WORKING entry 6 and the baseline of plain text, waiting for `base` of "shell"
2026-12-25T02:59:49Z
controls 11f0d95d

On `05e73dff` (controls and three small commits): the whole workspace 3313 passed, 0 failed, 48 ignored; clippy -D warnings, fmt, check-layout, check-deps and
check-ids clean. Pictures: after/05e73dff at 33222e1c, light and dark.
What it means for the others: `Edge` draws a line outside a box (`card_edge` is gone, shadows take no line any more), text
without a line height is 1.4, tracked text has no ligatures, a press shrinks nothing, `WordButton::disabled`.

## Report
- Boxes: tables at 1384x844 are tests (Settings, all pages; an arrow's Settings; Inspect), within half a pixel: gpui puts every box
  on whole device pixels.
- 1 edges, 2 shadows, 3 line height, 4 letters apart ("Settings", "ft" of Minecraft), 5 dialogs: done, seen in pictures (light).
- 6: press done, hover waits.
- 7, 8, 10, 12, 13, 14, 15, 16, 17, 20: done, the bounds are in the tests or seen; enlarged comparison and dark still to come.
- 9 is of "shell", 11, 18, 19: nothing to change.
- Seen enlarged against the list: "Settings" has its ink at x 339 to 500 (list: 339 to 500), the name in an arrow's Settings at 138 to 165 of
  the window (list: 139 to 165), steps of Inspect 57 apart, connections at 240 and 298, a toast 37.5 high.
- Platform of Inspect: 144.4 with an address of two lines, drawn by the demo (three systems) and tested.
- A long name pushed the rows of an arrow's Settings out of the dialog, before this work too: mended and tested. The X of a toast is in its middle again.
- Title of a dialog: one line, cut with an ellipsis; tested with three titles at 1384, 800 and 420.
- inspect-manifest: the demo never got an answer; it has a manifest now. While the real app waits the box is empty, as before.
- own-window: taken again.
- Bold titles on Windows: second way. Neither the font's repository (master 03507d02) nor its newest release 2.0.0
  (zip sha256 53b41557...cabffd) has a static SemiBold; their statics are Light, Regular, Medium, Bold, without a STAT table. Our file has one more
  STAT value (wght 600, under its own name "SemiBold"); only STAT and head (checksum) differ. sha256 71cf826c...a0f3f38. Not seen on Windows.

## for lists
- views/search/parts/top.rs:38 has an auto margin beside a gap (the cause of entry 12).
## for page
- quiver-ui/src/tiles/large/large_card.rs:206,217 has the same pair.
