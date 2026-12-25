WORKING the table of positions; shared 5b63ea81
2026-12-25 02:55 UTC

## For the other sessions
- `shared 5b63ea81` (claude/atlantis-look-shell): clippy clean before its last test changes, all 1739 tests of quiver-ui and quiver-state pass.
  - Placeholder: `quiver_ui::Skeleton::new(width, height)`, radius 3, one band across the window. It takes style calls.
  - Glide: `PointerGlide::over(&id, Pace::CONTROL_HOVER, window, cx)` and `PointerGlide::held(&id, Pace::PRESS, window, cx)`. `.wash(color)`, `.color(rest, there)` or `.share()` give the look, and `.child(glide.watcher())` must go into the control. Paces: `ROW_HOVER` 100, `CONTROL_HOVER` 120, `ROUND_HOVER` 150, `PRESS` 100 ms.
  - Baseline: `CutText` and `TrackedText` round it. A plain string as a child doesn't, because GPUI paints that itself: use one of the two.
- The script for the pictures is `capture_look.py` on claude/atlantis-look-shell-pictures: `python3 capture_look.py --repo <checkout> --out <folder> --only home,loading`.

## For settings
- Words beside icons in its rows and buttons are plain strings and still sit up to 1 px high; see the baseline above.

## Open questions
- Entry 14: with Quiver's own banner as the page's art the ground is `#f1e5cf`, the list says `#f2e4cd`. I keep the measured one: a fixed hue would be a colour by hand.

## Report
- The other entries are written (1, 2, 6, 8, 13 to 19, 21 to 23, 25, 26, 30, 31); quiver-app's tests run now. The Windows code of entries 1 and 2 is type-checked for Windows but was never run there.
