WORKING an extension of the version that leaves
2026-12-25T03:32:48Z

Core de393190 (claude/atlantis-ext-lifecycle), Desktop 9184c683 with the two ids of ccbb6712. Ten runs each.

| Scenario | What it shows | Passed |
|---|---|---|
| `parent_removed_from_library::the_last_version…` | as long as they are installed, Remove isn't offered and Core refuses it with `arrow_installed`; after the uninstall the question names both extensions, the one that was installed and the one that was only added, and all three leave | 0 of 10, waits for the mend |
| `parent_removed_from_library::one_of_two_versions…` | one of two versions leaves; the other and the extension, that was only added, stay | 10 of 10 |
| `extension_in_library::an_extension_stands_under…` | in the sidebar under its parent with nothing between, found by the search, its own page, the badge and the way back lead to the parent | 10 of 10 |
| `extension_in_library::the_page_of_the_library…` | not among the cards of the Library page and not in the number of All | 10 of 10 |

**What is red, and why.** The question is the system's, "Remove E2E Parent? Its files and saved settings will be deleted.", and names no extension. A Yes takes the one that was installed once along and leaves the one that was only added. Desktop looks for rows whose `parent` is the arrow (`quiver-state/src/extensions/removal.rs:21`), Core sends `parent` only for an installed extension but goes by its link when it removes (`usecases/internal/rowremoval/rowremoval.go:209`, `graph/links.go:50`).

**Two versions.** The scenario has an extension that was only added. One that was installed in the version that leaves isn't tried: today its link would take it along with that version. With the new rule it should stay as long as another version is there. Say if you want that as a scenario too.

**The only search field** is the one in the sidebar, the Library page has none.

Also red until their mends are in: `parent_update_refused` (both), and now and then `an_update_that_went_well…`.

## Checks on 40a390d8
fmt, clippy (also with `e2e-bridge`), `check-layout`, `check-deps`, `check-ids`: ok. Tests of the workspace: 3297 passed, 0 failed, 61 ignored. The app's own code is that of ccbb6712, so the Windows check stands. A reader who wrote nothing read up to 883c4d62; the two scenarios as they are now were not read by another.
