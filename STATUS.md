FINISHED 73618b74
2026-12-24T18:57:20Z

Open questions
- tiles/large/banner_notice.rs: with one line, the reason still ends early when the arrow's name is long: "Couldn't install Factorio Headless: No space left on ..." at 1440, a word less at 800 and two less at 1200. The whole line is in the tooltip. With a name such as "Game" it fits. I would say only the reason in the notice, because the name stands right above it. Not changed.
- For the merge: native_alert and quiver-ui/surfaces/alerts have changed here (a question can be withdrawn) and on claude/atlantis-windows. Both change SystemAlert, ask_first and gtk_alert.rs. That branch must be in before Linux is released, see below.

Found, and fixed on another branch
- On X11, Remove from Library ends Quiver: gtk_alert.rs, x11_window asks GPUI 0.2.2 for the handle of the window, and its X11 window answers with unimplemented!(). Older than this work (234ed2ce). 53d71999 on claude/atlantis-windows mends it, so it isn't mended here a second time.

Checks on 73618b74 (Linux)
- cargo fmt --all --check: clean
- cargo test --workspace --no-fail-fast: 2588 passed, 0 failed, 2 ignored
- cargo clippy --workspace --all-targets -- -D warnings: clean
- cargo xtask check-layout, check-deps, check-ids: ok
- The tests of the settings dialog under load: 120 runs, no hang and no failure. That was before the last two code commits.
- A second reader went through every commit up to c210a1b4; what was right is mended. The two code commits after that hold those mendings and weren't read again.

Done since 9281bf75
1. A dependency that is installed and has an update shows the section Version.
2. A failed job's notice leaves Core's sentence out when the program gave a reason.
3. The test that hung: GPUI's test dispatcher looks for work first and registers what wakes it after that, so a wake from tokio's thread in between is lost. The app has other dispatchers and can't hang this way. wait_for now waits until a tokio worker comes to rest (WorkerRest). One test waited for the wrong thing and is mended too.
4. The notice takes one line, and its buttons keep their size.
5. and 11. The reason of a failed job is read anew for that job and kept with the downloads, with or without a row in the library. The notice, the sidebar and Downloads take it from there, never from an older run.
6. When an arrow leaves elsewhere, Settings closes, and so does a question about a removal that was asked in it, the app's dialog and the system's. A second click no longer loses hold of the open question.
7. and 10. A read that failed is tried again when the queue or a row changes. "Not found" counts as an answer.
8. A `removed` frame and a leave that succeeded make the page read its detail again. The test of the page is driven by the frame.
9. The log has the arrow and the kind of failure, never what a program printed: a failed start or removal, a malformed runtime frame, and an answer that couldn't be decoded.
12. The times of jobs are compared as moments, also for the latest job of an arrow.
13. Saving starts without the lock that is held while the file is written. SettingsStore had the same fault for every read and no longer keeps its entries locked while it writes.
- The old comment on SettingsStore::open is gone; its reason is in the decision log.
- arrow.settings.update is still the id of the button.

Pictures (Xvfb, openbox)
- Failed install at 800 (light), 1200 (light) and 1440 (dark): one line, cut as said above. Downloads at 800 (dark): "No space left on device".
- Settings of a running dependency with an update (dark): the bridge reports the button Update, and Stop on the banner.
- GTK's question "Remove Plex?" opens and is gone after it was withdrawn. For this the build left out the parent window, because of the end described above.

Not certain, not done
- Withdrawing the sheet on macOS is type-checked only. On Windows GPUI can't close a task dialog from outside: it stays, and its answer does nothing.
- The same lost wake can still hang tests in areas of others: remote/testing.rs until, model/hosts.rs, menus/arrow_asked.rs. model::hosts hung once in 60 runs on ae922335 and once in 180 here, and the_last_host_that_was_chosen_wins failed twice. WorkerRest would serve there as well.
- A question stays open when Settings was closed by hand before the arrow left.
- Not run: the end-to-end scenarios, macOS, Windows, a real Core.
