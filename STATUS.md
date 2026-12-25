WORKING the six points of 03:02; base cca4a071
2026-12-25 03:05 UTC

## For the other sessions
- `base cca4a071` (claude/atlantis-look-shell): the shared pieces and the controls of 11f0d95d, merged. Clippy over the workspace with the bridge is clean, all 372 tests of quiver-ui pass. The merge before it (bcd19c4d) had the whole workspace at 3347 passed, 0 failed, 48 ignored (the scenarios of the box and one more).
- Changed since 5b63ea81: `PointerGlide::held`, `.share()` and `Pace::PRESS` are gone, because nothing shrinks when pressed. `over`, `.wash`, `.color`, `.watcher` stay.
- Words beside icons: `CutText` and `TrackedText` round the baseline, a plain string doesn't.
- Coming: tabular numbers widen Inter's hyphen too ("cross - platform" under every card). The shared text elements will give the feature to digits only.

## Open questions
- Entry 14: with Quiver's own banner as the page's art the ground is `#f1e5cf`, the list says `#f2e4cd`. I keep the measured one.
- Entry 2, Windows: a remote session that begins or ends while Quiver runs may raise neither of the two events that are followed. Not tested on Windows.

## Report
- Pictures: after/bcd19c4d.
- Done and measured: 5, 6, 8, 13, 16, 17, 18, 19, 21, 22, 25, 26, hosts at y 47 and 115. In the code but never run on Windows: 1, 2 and the first picture of the window.
- Found by a second reader: the state mark of a row without a caret moves 6 px to the left on hover. Being mended.
