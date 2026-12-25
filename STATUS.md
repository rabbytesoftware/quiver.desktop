WORKING pictures after the first groups
2026-12-25T02:52:00Z
controls 11f0d95d

Tests of quiver-ui (245 + 113) and of quiver-app's lib (792, 1 ignored) are green on it; the whole workspace, clippy and the xtasks haven't
run on it yet. It has entries 1 to 5 and the controls; the blend of hover (entry 6) comes on top of `shared` of "shell".
What it means for the others: `Edge` draws a line outside a box (`card_edge` is gone, shadows take no line any more), text
without a line height is 1.4, tracked text has no ligatures, a press shrinks nothing, `WordButton::disabled`.

## Open questions, with what I do meanwhile
1. Remote rows: 58 from row to row, and name 20 (the tag) + 2 + address 16.8 + 2 x 10 = 58.8. The list has both. I take 58: the
   address has a line of 16 (views/remote/connection_row.rs).
2. The first connection stands at 240.4, 4 px lower than the first row under any other heading (208.2 + 24.2 + 4 = 236.4). I follow the table.
3. Platform of Inspect at y 144.4 fits only an address of two lines; with one line the design's own rule gives 136.7.

## Report
- Boxes: tables at 1384x844 are tests (Settings, all pages; an arrow's Settings; Inspect), within half a pixel: gpui puts every box
  on whole device pixels.
- 1 edges, 2 shadows, 3 line height, 4 letters apart ("Settings", "ft" of Minecraft), 5 dialogs: done, seen in pictures (light).
- 6: press done, hover waits.
- 7, 8, 10, 12, 13, 14, 15, 16, 17, 20: done, the bounds are in the tests or seen; enlarged comparison and dark still to come.
- 9 is of "shell", 11, 18, 19: nothing to change.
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
