FINISHED 7d565351
2026-12-24T20:53:08Z

Points 49 to 62 are done, and the tests press the system's copy key and expect its line ends.

Checks on 7d565351, all passed: cargo fmt --all --check; cargo xtask check-layout, check-deps, check-ids; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace --no-fail-fast (2683 passed, 0 failed, 1 ignored); the end-to-end console scenario 30 of 30 against a real core. One reader who wrote nothing read up to 0b23d983; its five findings are mended in b2bed34a. Nobody else has read b2bed34a and 7d565351.

What the pictures showed (49): made with the demo under Xvfb, openbox and lavapipe, not in the box, for there is no docker daemon here. At 1440 and 800, light and dark, a selection over several lines and one in a line that wraps stand where they should, and the top corners are clean. One thing wasn't right: quiet text on the selection had a contrast of 1.9 to 1. Selected text now has the ink of plain text.

Please look at this one (51): "no press after the first opens or closes anything". The second press still puts the record back as it was before the first (views/console/selecting.rs, select_a). Without that a double click on a word in opened JSON closes the record and the word is gone. The third press and later ones change nothing.

Chosen:
- 58: log records and frames that can't be read can hold escapes, so they are taken out there too. An unreadable frame that is JSON is written anew without them, so its blanks may differ.
- A source cut with an ellipsis is copied whole.
- On macOS Ctrl+C only cancels.

Not run: macOS and Windows.
