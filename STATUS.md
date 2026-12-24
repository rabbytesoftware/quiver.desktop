FINISHED 3e382953
2026-12-24T19:17:18Z

Open questions: none.

Checks on 3e382953 (Linux)
- cargo fmt --all --check: clean
- cargo test --workspace --no-fail-fast: 2598 passed, 0 failed, 2 ignored
- cargo clippy --workspace --all-targets -- -D warnings: clean
- cargo xtask check-layout, check-deps, check-ids: ok
- Under load: the tests of the settings dialog, removal and starting ran 160 times on 9fdb5834, no hang and no failure.
- A second reader went through every commit; what was right is mended.

Done since 73618b74
14. The notice on the banner leaves the arrow's name out: "Couldn't install: No space left on device". The whole line is in the tooltip, and in what the bridge reports for arrow.notice.
15. When an arrow's row leaves the library, Settings closes, its question ends, what was typed goes and a Save is refused, also when Core still answers with a preview. The rows change before the departure is counted, so a Save can't slip in between. The test answers as Core does, and once with 404. An arrow that was only looked at keeps its Settings, also while the library is read again.
16. A question about Remove or Uninstall ends when its arrow leaves the library, wherever it was asked.
17. Error::without_what_core_said, answered and malformed are taken over from claude/atlantis-motion as they are there, with ApiError::unanswered. The lines you named use it, and the others about answers of Core in the files I touched. The decode error that was cleaned here before is gone again, so one way is left.
18. A read of the reason that failed is tried again only when its job or its arrow's own row changed.
19. Removing or uninstalling an arrow that has left already ends quietly (still_there, RemovalAnswer::Gone).
20. Without a section Settings closes, or doesn't open.
21. The loop over the jobs has a method of its own, ask_for_all.

Pictures (Xvfb, openbox)
- Failed install at 800 (light), 1200 and 1440 (dark), on 6dae3b9c: "Couldn't install: No space left on device" on one line, whole at every width. The demo's data was changed for this only.

For the merge
- claude/atlantis-windows must come with this branch: without 53d71999, Remove from Library ends Quiver on X11, because GPUI 0.2.2 has no handle for its window there. Both branches change SystemAlert, ask_first and gtk_alert.rs.
- error.rs in quiver-core-client is the same file as on claude/atlantis-motion. error.rs in quiver-state differs only by ArrowGone.

Not certain, not done
- An arrow whose question was asked before the library was read isn't watched; a late yes then ends quietly by 19.
- self_announce/flow.rs still logs two errors as they are; claude/atlantis-motion mends that file.
- Closing the sheet on macOS is type-checked only. On Windows the task dialog stays and its answer does nothing.
- Core doesn't say which method a switch runs; an install or an update counts for it.
- Not run: the end-to-end scenarios, macOS, Windows, a real Core.
