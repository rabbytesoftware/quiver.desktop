FINISHED 14b0c187
2026-12-24T20:03:33Z

Open questions: none.

Checks on 14b0c187 (Linux)
- cargo fmt --all --check: clean
- cargo test --workspace --no-fail-fast: 2608 passed, 0 failed, 2 ignored
- cargo clippy --workspace --all-targets -- -D warnings: clean
- cargo xtask check-layout, check-deps, check-ids: ok
- Repeated on 14b0c187: last_returns 60 times, all tests of quiver-state 20 times. No hang and no failure.
- A second reader went through both commits. Two findings on e33a5f21 are mended in 14b0c187, and nothing was found there.

Done since aec00fc5
30. arrow_details/job_failure makes the reason of a failed job, for the page, Settings (the line of an extension) and Downloads alike. With dependency_failed it reads "Couldn't switch Game: Java couldn't be installed: No space left on device". The name is the one of the library's row, else the namespace, and the reason stands there only when that dependency's row has the run with the job's id. More than one are named one after the other, with a comma between them, each with its own reason. Without a name in the answer Core's sentence stays. The new text is "{name} couldn't be installed" (tries.failed.dependency).
   LastReturns asks each named dependency, and the runs are kept under the job and the row they came from. A later read doesn't take away one that was kept. A dependency's run is asked for also when a later job of the arrow has ended.
   Tested with the row, without it, with the run of another job, with more than one name, with an empty list and with no detail.
   If Core takes the row of the dependency away when it undoes the switch, only its name shows.

For the merge
- With a Core before cd8b4ce there is no job_id, so every failed job shows Core's sentence. The two belong together.
- claude/atlantis-windows must come with this branch: without 53d71999, Remove from Library ends Quiver on X11, because GPUI 0.2.2 has no handle for its window there. Both branches change SystemAlert, ask_first and gtk_alert.rs.
- error.rs in quiver-core-client is the same file as on claude/atlantis-motion. error.rs in quiver-state differs only by ArrowGone.

Not certain, not done
- No Core was seen that sends the dependency of a failed switch yet; this was built on the promise in http-api.md and on the detail that an install sends already.
- self_announce/flow.rs still logs two errors as they are; claude/atlantis-motion mends that file.
- Closing the sheet on macOS is type-checked only. On Windows the task dialog stays and its answer does nothing.
- Not run: the end-to-end scenarios, macOS, Windows, a real Core. No new pictures: only the text of a reason changed since aec00fc5.
