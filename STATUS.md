WORKING C1
2026-12-25T03:57:49Z

# Report

- C1, what went from the code so far, each because nothing outside its own tests used it:
  - `quiver-core-client/src/proxy`: it answered the requests of a web page of its own origin. Its 300 seconds live on as `transport::ANSWER_LIMIT`.
  - `quiver-core-client/src/bridge`: it was made at the start and closed at the end, but no stream was ever opened on it.
  - About 60 single items: folders and socket paths in `quiver-platform/paths.rs`, a second set of release errors in `quiver-state/domain/release.rs`, unused query and store functions, and more. The whole list comes with the final report.
- C2: done locally, not pushed yet.
- C3 to C7: the new `check-layout` is written and tested, and kept back until its rules hold.
- Checks on the base: 3328 passed, 0 failed, 48 ignored.

# Open questions

- `docker/native/evidence/*.png`: about 90 screenshots from the time of the change-over. Only the spike picture is named by a document. I leave them; I would delete them.
- 195 unused items in `quiver-ui` and `quiver-theme` (195 lines of the compiler, most of them reachable from the gallery only). They belong to other sessions, so I leave them and list them at the end.
