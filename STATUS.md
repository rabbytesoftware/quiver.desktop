FINISHED aec00fc5
2026-12-24T19:54:27Z

Open questions: none.

Checks on aec00fc5 (Linux)
- cargo fmt --all --check: clean
- cargo test --workspace --no-fail-fast: 2605 passed, 0 failed, 2 ignored
- cargo clippy --workspace --all-targets -- -D warnings: clean
- cargo xtask check-layout, check-deps, check-ids: ok
- Repeated: leaving_tests, settings_dialog, removal and starting 30 times each on the code of f1cf1331, last_returns 60 times on that of 956150b1. No hang and no failure.
- A second reader went through 6878404f, 956150b1 and f1cf1331. One finding is mended (an arrow opened without a version, under 27), one doesn't occur with Core (under 28). After that only two clones in a test of stay.rs changed, for clippy.

Done since 3c6f2e7d
27. ArrowsState remembers which rows it had since the last reset. A row counts as gone once the library was read, or once a frame had brought that row. Stay keeps the name of the row it saw last, so this holds also for an arrow that was opened without a version. Tested both ways.
28. A row without a state says so: awaits_state, on ArrowEntry and ArrowDetail. What was read of the arrow then stays as it is, so Settings stays open when a read drops the row, and Offer::of offers nothing for such a row while it has no job. This holds for Home, the menus and the cards too, because they ask the same rule. Two lines changed in quiver-state/src/tile (sources.rs, model/offered.rs), none in views/tiles. Tested with a frame, a reconnect and a Save, and for what a card offers.
   Such a row gets its state from a runtime frame or from a read of the library. Core's upserted frame has no version, so it always leads to such a read. If that read fails, the row offers nothing until the next one works.
29. In claude/atlantis-switch (a938107) the steps of a switch run as an update under the version that is left, with the job's id, and that row stays when they fail. LastReturns asks that row first, and the version that is entered when the first has no run of the job. Tested with the run at either one, with a run of another job, and with a row that is missing.
   What Core doesn't tell: when the step that failed belongs to a dependency that the switch had to install, the job has only the code step_failed and "a step of the arrow failed". Neither names the dependency. The run is on the row of that dependency, and Core takes that row away again when it undoes the switch. Core's sentence shows then. Missing is the namespace of the arrow whose step failed, in the failure of the job, and its last lines, because the row is gone. The Core side was read, not run.

For the merge
- With a Core before cd8b4ce there is no job_id, so every failed job shows Core's sentence. The two belong together.
- claude/atlantis-windows must come with this branch: without 53d71999, Remove from Library ends Quiver on X11, because GPUI 0.2.2 has no handle for its window there. Both branches change SystemAlert, ask_first and gtk_alert.rs.
- error.rs in quiver-core-client is the same file as on claude/atlantis-motion. error.rs in quiver-state differs only by ArrowGone.

Not certain, not done
- self_announce/flow.rs still logs two errors as they are; claude/atlantis-motion mends that file.
- Closing the sheet on macOS is type-checked only. On Windows the task dialog stays and its answer does nothing.
- Not run: the end-to-end scenarios, macOS, Windows, a real Core. No new pictures: nothing drawn has changed since 3c6f2e7d, except that a row without a state offers nothing.
