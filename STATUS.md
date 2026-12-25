STOPPED f1f1c4a5
2026-12-25T03:50:42Z

Everything is committed and pushed. Nothing is half done, and nothing runs any more.

## Done
- 9184c683 is in the branch, and what it touches is green with Core 42d87223, three times each.
- Extensions: found, installed from their page, without their parent, by type on the page and together in Settings, uninstalled alone and with their parent, stranded by an update of the parent.
- The library: a parent that leaves it in three cases, and where an extension stands. Ten runs each at f1f1c4a5, with Core de393190:

| Scenario | Passed |
|---|---|
| `extension_in_library` (both) | 10 of 10 |
| `parent_removed_from_library::one_of_two_versions…` | 10 of 10 |
| `parent_removed_from_library::the_last_version…` | 0 of 10 |
| `parent_removed_from_library::an_extension_of_the_version_that_leaves…` | 0 of 10 |

- Core's own update: rolled back 20 of 20, a good one 18 of 20, with Core ec65c96d.
- Checks on f1f1c4a5: fmt, clippy (also with `e2e-bridge`), `check-layout`, `check-deps`, `check-ids`: ok. Tests of the workspace: 3297 passed, 0 failed, 62 ignored.

## Red until a mend is in
- `the_last_version…`: the question names no extension, and one that was only added stays.
- `an_extension_of_the_version_that_leaves…`: Core takes the extension along although another version of its parent is there, and nothing says so. `usecases/internal/rowremoval/rowremoval.go:209`.
- `parent_update_refused`, both: the refusal names no extension.
- `an_update_that_went_well…`, now and then: the job says `interrupted`.

## Not tested
- None of these against the mends (own-update, 00779c00, the rule for the library).
- The last full run on the joined Core and Desktop, with the removal scenario, `parent_update_refused` and Core's two updates 20 times each.
- The scenarios of extensions with a Core that also switches versions.
- The scenarios inside the Docker image, the workflows on GitHub since 9184c683, macOS. The Windows check is of ccbb6712; the app's own code hasn't changed since.
- The last commit, f1f1c4a5, holds what a reader found in 27c9da2e. It wasn't read again.
