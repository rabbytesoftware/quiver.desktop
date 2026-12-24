FINISHED ae922335
2026-12-24T17:09:27Z

Checks on ae922335 (Linux): fmt clean; cargo test --workspace --no-fail-fast 2564 passed, 0 failed, 2 ignored; clippy -D warnings clean; check-layout, check-deps, check-ids ok. 22f55a91 before that: 2547 passed, 0 failed, 1 ignored (without doc tests).

Done
- What is left of a save is refused once its arrow is gone, also when another client removed it. A refusal without a row in the dialog is told in a toast. SavedSettings::save is gone; tests save as the app does.
- One name on a card while its banner loads, fails or is there; a stand-in always has dots. The picture cache keeps answering yes while any size of the picture is left.
- A verb without a step stands in the middle, both ways. The kinds and "no extension" line of an app without extensions. The edge of the side card. One system question at a time.
- Settings and Inspect close when the arrow is gone.
- Right-aligned numbers: the editor wants 10 px after the caret and got 4. The line above the first variable has the distance of the rows.
- Found in the pictures and mended: the name of a large card broke into two rows over the description at 1440; the lists of a README had no text at 800.
- Documents: arrow page, arrow windows, Discover, demo routes. There is no route for methods: Inspect took its place, and an unknown ending shows the page for an arrow that isn't found.

Open
- progress/dot_bar.rs, numbers(): on Downloads at 800 the percentage shrinks to "..." and the size is cut at the right. Which fact should go first when there is no room? I would drop the time left, then the speed.
- views/arrow_page/mod.rs, columns(): stacked, an arrow without a README has about 80 px of empty space above the side card (its margin and the gap of an empty overview). I would leave the empty overview out.
- An app without extensions says "Nothing matches that combination.", the existing text of NO_EXTENSION, although nothing was searched.
- Not tried by hand: a second press while the real GTK question is open (tested with a stand-in). No automatic test covers the README lists or the row distance, only pictures.
- 182156d3 doesn't build its tests alone; the next commit mends it.
