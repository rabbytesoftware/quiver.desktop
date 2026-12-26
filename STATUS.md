STOPPED a731ac72
2026-12-26T01:59:29Z

Everything is committed and pushed. Nothing runs any more.

## Done
- Desktop 2bbcaa80 is merged (d2e2d50c). Tested with Core b2233c69, unchanged.
- One full run of all 63 scenarios, the chat included: 63 passed. That was before a731ac72, which changes only the two new scenarios, `version_picker` and their support code.
- No scenario is red. These were, and pass now: `the_last_version…`, `an_extension_of_the_version_that_leaves…`, both of `parent_update_refused`. `an_update_that_went_well…` failed now and then, and hasn't so far.
- New: `switched_and_removed` (an app is switched, runs, is uninstalled and removed; no folder, entry, command or process is left) and `set_aside` (the older app opens again once the newer one is gone).
- No fault of the app or of Core was found.

## Half done: the repeats
None failed because of the app, Core or a scenario. Passed runs, before a731ac72 and at a731ac72:

| Scenario | Wanted | Before | At a731ac72 |
|---|---|---|---|
| each of the 7 of the `extension_*` files | 10 | 7 | 2 |
| each of the 3 of `parent_removed_from_library` | 20 | 7 | 3 |
| `parent_uninstalled` | 20 | 7 | 3 |
| each of the 2 of `parent_update_refused` | 20 | 7 | 3 |
| `an_update_that_went_well…` | 20 | 7 | 2 |
| `a_build_that_never_becomes_healthy…` | 20 | 7 | 2 |
| `set_aside` | 10 | 7 | 2 |
| `switched_and_removed` | 10 | 6 | 2 |

The first series ended with 104 failed runs that don't count: `inotify: Too many open files`. My way of running many in one box kept a D-Bus and a keyring of each run, until the system had no inotify instance left. With a box of its own for each run nothing is left. In the Docker image `run-native.sh` starts them once, so it isn't touched by this.

## Not tested
- The whole set at a731ac72.
- The tests of the workspace and clippy, also with `e2e-bridge`, since the merge. `cargo fmt --check`, `check-layout`, `check-deps` and `check-ids` were ok before a731ac72; at a731ac72 only the format was applied.
- The Docker image, the workflows on GitHub, Windows and macOS.

## Seen on the way
- Core's `docs/spec/manifests/v0/arrow.md:204` says that `uninstall` may be `[]`. Core refuses that beside an `install` with a `run` step (`missing_pair`, `ruleset/arrow/lifecycle_pairs.go`), as line 1017 of the same file says.
