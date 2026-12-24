WORKING arrow_apps and arrow_window 25 times on b810579e
2026-12-24T22:47:24Z

The whole scenario run was at 5d595d3a. 13b77cbe changes one line of `needs_attention` after it; that scenario and all checks ran again there. The branch holds claude/atlantis-console at 39d95c0c.

## Faults still open, worst first
1. **Quiver ends with `BadWindow` when an arrow's own window closes or its process is gone.** Now and then, not each time: 2 of 25 scenarios in one run of a box, 0 in the last two. It takes the whole app down. The refused X request is number 10, `UnmapWindow`: GTK hides the page's window after its parent is already destroyed. Likely place: `quiver-app/src/services/arrow_windows/embedded/page_guard.rs` (`Destroy` is only posted to the page thread, nobody waits for it). Seen in `arrow_apps::stop_on_the_page…` and `arrow_window::nothing_is_left…`.
2. **The page doesn't say why a Stop was refused.** Core answers with a reason (`…can't be recognised, so it isn't ended…`), the page goes on showing "Quiver lost track of this process. It may still be running.", as before the press. `quiver-state/src/arrow_details/page/notice/mod.rs` gives the standing line before it looks at the last run. `needs_attention` asks for the reason and stays red.
3. **Settings is silent when an update of Core is refused** (wrong checksum), on this branch. With claude/atlantis-shell at 726f6419 on a throwaway merge the scenario is **green**.
4. **No Update button for an arrow that runs**: `update_running`.
5. **A failed install doesn't show the program's last lines in its notice**: `failed_install`.
6. **A name of three words breaks over the text below it on the banner**: `banner_name`.
7. Settings > Engine at 1200 px: the description of PATH runs under the "Set up PATH" button. Seen in a picture, no scenario.

A test of the app that hung once: `settings_dialog::tests::every_section_is_reached_with_the_keyboard` stood still for over ten minutes with every thread idle, in one of five runs of the workspace. Not certain, but the only wait without an end there is `turn_to` (`settings_dialog/testing.rs:22`), which waits for `usage`. I changed nothing there.

## The row after a rolled-back swap: it was Core, and it is mended
- Core 988b0d43, each release with a commit of its own: happened in each of 5 runs, and also with 97e37056, 875c531d and ac36e4a9. After the way back 26.5.90 ran, the row said `resolved_ref: stable-26.5.91`, `outdated: false`, state `ready`, last run `_update` with `success`. self-update.log: "daemon stopping", 30 s later "rolling back to the previous binary", then "new daemon … not healthy".
- The reason: the start filed the running build on the row (`app/container.go:68`), then the jobs were taken up again (`:71`) and `jobrunner/recovery.go` recorded the target of the update over it, because its run had gone through.
- Core ea3bc34d (it holds 8300cb5d): doesn't happen, neither with a commit for each release nor with both releases on the same commit.
- With both releases on one commit ac36e4a9 passed too, so the old stand-in hid it.

## Points of the notes
- **An arrow an older Core started**: new scenario `started_by_an_older_core`. The records are written as stable-2026-10-13 writes them, `id` and `surface` included. It is shown as running, Stop ends it, its process is gone. Green.
- **A number another process has**: `needs_attention`, see 2. The other process is never ended.
- **Refused checksum with the shell branch**: green, see 3. Before each release had its own commit, that branch said "Up to date" while Core offered the release: `quiver_update/release.rs` (`is_same_as`) compares the commit first, Core goes by the name. So two releases from one commit are told differently by the two. Please decide which is right.
- **Console**: merged at 39d95c0c, its scenario passed 30 of 30 runs.

## Changed in the harness
- A press first waits until what changed before is painted in the window it goes to. Before, about 1 in 15 first presses after a restart was lost, because the row moved between looking and pressing. After: 60 of 60.
- What isn't there yet is waited for, what failed isn't tried again, so nothing is pressed twice.
- Every tag in the stand-in has a commit of its own (`fixtures/tag-release.sh`), and `build.sh` stamps a Core with the commit of its tag. Cores built earlier must be built again.

## Scenarios: 41 of 46 pass
- 41 ran against the joined Core 01d459cd. That Core has no download queue (`/v0/download` answers 404), so `queue`, `dependency_job`, `version_picker`, `update_running` and the refused checksum ran against claude/atlantis-downloads ea3bc34d, and the rollback against both.
- Red: 2 to 6 above. No scenario is red for a reason of its own that I know of.

## Checks on 13b77cbe
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, also with `e2e-bridge`: ok
- `xvfb-run -a cargo test --workspace --no-fail-fast`: 2650 passed, 0 failed, 47 ignored (the scenarios among them, they run in the box)
- `cargo xtask check-layout`, `check-deps`, `check-ids`: ok
- `cargo xwin check -p quiver-app --target x86_64-pc-windows-msvc`: ok at c4462b0a; only a scenario changed after it
- Readers who wrote nothing went through the diff up to 5d595d3a; what was right in it is mended, the last of it in 13b77cbe.

## Not done
- The workflows haven't run. macOS wasn't tried.
