FINISHED 39d95c0c
2026-12-24T21:08:01Z

Points 63 to 67 are done.
- 63: a press where no letter stands keeps its place and its step. When a drag goes on from there, the word or line at that place is taken whole.
- 64: a second or third press counts only within 5 px, on each axis, of the press before it in the log. Else it is a first press.
- 65: a letter is known in quiver-state/src/console/selection/letters.rs. The view hands the function to quiver-ui, which no longer needs unicode-segmentation. The test for the middle is in line_texts.rs.
- 66: entries, places, keys, clipboard, pointer and rig each have their own file in views/console/tests.
- 67: exit errors and error frames lose their escapes in exec_frame.rs.

Checks on 39d95c0c, all passed: cargo fmt --all --check; cargo xtask check-layout, check-deps, check-ids; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace --no-fail-fast (2687 passed, 0 failed, 1 ignored); the end-to-end console scenario 30 of 30 against a real core.

One reader who wrote nothing read up to 26c502ea. Of the six findings five are mended in 39d95c0c, which nobody else has read. Left as it is: when lines arrive between the two presses of a double click, the word of the first press is selected, not the one that moved under the pointer.

Still open for you (51): the second press puts the record back as it was before the first. Without that a word in opened JSON can't be selected by a double click.

Not run: macOS and Windows.
