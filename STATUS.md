WORKING fault found: Core keeps the new version on its row after a rolled-back swap
2026-12-24T21:31:51Z

Interim, at 41379d59. Only the rest of point 8 (`console.rs`) is open: it waits until claude/atlantis-console is finished. A second reader went through cb538f9d, and what was found is mended. The last whole run and the checks come after that merge.

## New fault of the app
**Settings doesn't say why an update of Core was refused, with a Core that has the queue.** Core now refuses a wrong checksum as a failed job, before any run. `quiver-state/src/settings/core_update.rs:121` only knows the last run, so no reason is shown and Update is simply offered again. To see it: `update_core::a_release_whose_checksum…`. The scenario stays red until that is mended.

## Points of 19:26Z and 19:35Z
4, 7, 12: both workflows use one action, `.github/actions/e2e-box`. It names `feature/atlantis` and the commit of quiver.chat once, uses `npm ci` and makes the results readable. The workflows haven't run.
5: `version_picker` picks `beta` on the page and in Settings and compares the offered channels with Core.
6: new signal `connection.announced:<id>`, raised when announcing after a switch is over or was left out.
9, 10, 11, 13, 14: done. `qol` is four scenarios now: `readme_width`, `scroll_position`, `search_focus`, `update_button`. A scenario may take 600 seconds, then it fails by name.
15, 19:35Z: every process in the home of a scenario is ended and waited for. Tried with three waiting shells: none was left.
16: `cargo xwin check -p quiver-app --target x86_64-pc-windows-msvc`: ok, at d64b9965.

## Scenarios with Core 4f33dd78 (claude/atlantis-downloads)
One run at d64b9965: 40 of 45 pass. Red: `update_running` (no Update button for a running arrow, known), `banner_name`, `failed_install`, `arrow_apps::stop_on_the_page…` (Quiver ended with `BadWindow`), and the refused checksum above.
