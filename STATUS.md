WORKING C6 and C7
2026-12-25T04:35:13Z

# Report

- C1, what went from the code so far, each because nothing outside its own tests used it:
  - `quiver-core-client/src/proxy`: it answered the requests of a web page of its own origin. Its 300 seconds live on as `transport::ANSWER_LIMIT`.
  - `quiver-core-client/src/bridge`: it was made at the start and closed at the end, but no stream was ever opened on it.
  - About 60 single items: folders and socket paths in `quiver-platform/paths.rs`, a second set of release errors in `quiver-state/domain/release.rs`, unused query and store functions, and more. The whole list comes with the final report.
- C2: done. `src-tauri`, the scripts that built and measured the former app, its figures and the parity checklist are gone. The documents describe the app as it is.
- C3: done outside `views`, `shell`, `demo`, `quiver-ui` and `quiver-theme`, which come last. New document: `docs/installing.md`.
- C4: done, the two crate attributes of `quiver-ui` and `quiver-theme` come last. `clippy.toml` says that tests may unwrap; the test files under `tests/` say that they are tests. `HttpTransport` answers with the reason when there is no TLS backend and no longer panics at the start. `LocalHost` lost a flag. `SystemMenu` took the place of an unsafe function on macOS. The queue of the GTK thread is a tokio channel.
- C5: done, 76 files. A file `x.rs` became a folder `x/` whose `mod.rs` names the same types, so no path outside changed. The fakes of the Core API lie in `core_api/fake/`. The tests of `quiver-ui` and the downloads folder are back under 15 files.
- C6: in progress.
- C7: the new `check-layout` is written and tested, and kept back until its rules hold.
- Checks on the base: 3328 passed, 0 failed, 48 ignored.
- Checks after C1: 3283 passed, 0 failed, 48 ignored. The 45 fewer tested code that went or were renamed or merged.
- Checks after C4: 3280 passed, 0 failed, 48 ignored; clippy clean. `quiver-platform`, `core-client`, `release`, `arrow-host` and `state` type-check for Windows and macOS. `quiver-app` does not build for them here, so its two changed lines in `native_menu/system_menu.rs` for macOS are unchecked.
- Checks after C5: 3281 passed, 0 failed, 48 ignored; clippy clean, also with `e2e-bridge`; the five lower crates type-check for Windows and macOS.

# Open questions

- `quiver-state/src/store/search_pass/mod.rs`, `set_query(next, discover)`: a flag. The only callers are in `views/search`, which I must not touch, and they always say yes. I would drop the flag and the half that searches without the network.
- `quiver-state/src/console/entries/tone.rs`, `Tone::Ok` is never made, but `views/console/row.rs` names it. I would drop it with the views.
- `quiver-app/src/services/gtk_thread.rs` holds a static `OnceLock`: GTK has one main thread for a process. I would leave it.

- `docker/native/evidence/*.png`: about 90 screenshots from the time of the change-over. Only the spike picture is named by a document. I leave them; I would delete them.
- 195 unused items in `quiver-ui` and `quiver-theme` (195 lines of the compiler, most of them reachable from the gallery only). They belong to other sessions, so I leave them and list them at the end.
