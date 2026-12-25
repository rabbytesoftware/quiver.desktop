WORKING first build of the changes
2026-12-25T02:40:48Z

## Open questions

- 02:36Z b), a shelf of Discover that comes back empty: taking its placeholders away moves what is below. The list names no motion for it. I'd take it away at once when nothing below is in view, and otherwise keep its room until the page is opened again.

## for settings

- `crates/quiver-ui/src/buttons/word_button.rs`: `WordButton` needs a `disabled(bool)` (not pressable, no hover, the look the kit gives to what is disabled). Entry 12 needs it for the three sort words of Search while there is nothing to sort.

## Report

Pictures of today are in `before/` of claude/atlantis-look-lists-pictures. Entries 2 to 8, 10 to 14 and 18 are written and pushed, but not yet compiled as a whole, tested or looked at. The demo has two more variables, `QUIVER_DEMO_STAGE` and `QUIVER_DEMO_PICTURES`; the script of the pictures is on the pictures branch.

02:36Z a): Discover read once when Core became ready. After a 503 or another failure, or with an unstamped shelf while `refreshing` was false, nothing asked again. The feed now asks again every 3 s until every shelf is stamped, and after a failure. Its tests have not run yet.
