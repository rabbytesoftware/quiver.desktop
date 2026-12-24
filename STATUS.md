WORKING point 26, checks
2026-12-24T19:42:55Z

Open questions: none.

Checks on 606acf16 (Linux)
- cargo fmt --all --check: clean
- cargo test --workspace --no-fail-fast: 2602 passed, 0 failed, 2 ignored
- cargo clippy --workspace --all-targets -- -D warnings: clean
- cargo xtask check-layout, check-deps, check-ids: ok
- Repeated: leaving_tests, settings_dialog and removal 30 times each on the code of 606acf16; starting 30 times and last_returns 60 times before the last commit. No hang and no failure. One of the new tests failed 5 times in 30 before that, because its row never got a state; the test sends it now.
- A second reader went through both rounds. Three findings are mended; the fourth is named below.

Done since 3e382953
22. A removal counts also after a read that failed. ArrowStore::was_read says that the library was read since the last reset. This differs from "every status but Loading": after a reset and a failed read there are no rows, and nothing may count as gone then.
23. arrow_details/reading/stay.rs, Stay, remembers that an arrow had a row and says when that is over. The question, Settings and Save use it, and it follows the rows themselves. A question asked before the library was read ends as well.
24. An arrow whose row is gone hasn't left while Core says that it is installed or being installed. Settings goes by the detail it shows. The question, and a Save without a row, ask Core. Tested with a reconnect, for ready and installing. If Core can't be asked, the Save is refused with that reason and the question stays.
25. A reason that couldn't be read is asked for again on a new connection, also when the job and the row are the same. The test has the three causes in one table.

For the merge
- claude/atlantis-windows must come with this branch: without 53d71999, Remove from Library ends Quiver on X11, because GPUI 0.2.2 has no handle for its window there. Both branches change SystemAlert, ask_first and gtk_alert.rs.
- error.rs in quiver-core-client is the same file as on claude/atlantis-motion. error.rs in quiver-state differs only by ArrowGone.

Not certain, not done
- After a reset, a failed read and then live frames, a removal isn't noticed until the library is read once. Settings and the question stay open until then.
- A row that came by a frame, with no state for it yet, shows its arrow as not installed. If a read takes the row away just then, Settings closes.
- self_announce/flow.rs still logs two errors as they are; claude/atlantis-motion mends that file.
- Closing the sheet on macOS is type-checked only. On Windows the task dialog stays and its answer does nothing.
- Core doesn't say which method a switch runs; an install or an update counts for it.
- Not run: the end-to-end scenarios, macOS, Windows, a real Core. No new pictures: nothing drawn has changed since 3e382953.
