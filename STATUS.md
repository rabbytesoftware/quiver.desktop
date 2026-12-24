FINISHED e4ea4948
2026-12-24T20:28:41Z

Points 38 to 48 are done, each with a test. RoundedRow has a file of its own.

Checks on e4ea4948: see the lines below, taken from the run.
- 30 0
- 2665 0 1
- app 0
- check-deps 0
- check-deps: ok (10 crates)
- check-ids 0
- check-ids: ok
- check-layout 0
- check-layout: ok
- clippy 0
- console::the_build_indicator_and_the_daemon_console
- fmt 0
- on e4ea4948, 0 uncommitted
- tests 0
The end-to-end console scenario ran 30 times against a real core.

Chosen where nothing was said:
- GPUI's and gpui-component's selectable text works by places in the window, so it can't go over rows that aren't drawn. The selection is our own.
- A source that is cut with an ellipsis is copied whole.
- A double click leaves its record as it was. The log's place stays too.
- Selecting gives the prompt the keyboard, so the key for copying arrives. Text selected in the prompt after that is copied instead.
- On macOS Ctrl+C still only cancels, for Cmd+C copies.
- The wash is the panel's own rounded shape cut to its row, not a rounded row, so neighbouring washes have no notch. The test holds the radius for a row at the edge, half in the corner and below it.
- No crate in Cargo.lock reads terminal escapes, so they are read in escapes.rs.
- The output probe says how many commands run; the scenario waits on that.

Not tried: macOS and Windows.
