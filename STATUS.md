WORKING black window and the window's place on Linux
2026-12-24T17:13:27Z

## Faults of the app, the worst first

1. **Quiver opens as a black window in about one of four starts on X11** (2 of 8 plain starts of 42ba5067, without the bridge; Xvfb, openbox, lavapipe).
   Steps: start the app and don't touch the mouse. Expected: the first screen. Seen: a mapped window that stays black. One frame is painted, then none, while Core is ready. Moving the pointer over it draws the page at once.
   Likely place, not proven: gpui 0.2.2, `platform/linux/x11/client.rs`. The frame loop of a window starts with its `MapNotify`, and that event seems to be read into the connection while another request waits for its answer.
   Scenarios fail by it at random ("painted (frame 1)"). Nothing in the repository works around it.
2. **A failed install doesn't show what the program printed.** Core keeps the last lines on the failed step (`output`), and `quiver output` has them. The page says only "Couldn't install E2E Broken: run: process exited with non-zero code: 7". Likely place: `quiver-state/src/arrow_details/run_failure.rs`, which reads the step's `error` alone. `failed_install` stays red for it.
3. **The window doesn't open where it was** (X11, openbox). After a move and a resize the size comes back and the place doesn't: left at 141,110, opened at 135,87, the middle of the screen. Two causes: after a resize the saved place is 1,20, which is the window inside the frame of the window manager (gpui takes `ConfigureNotify` for the place on the screen), and a place saved rightly (61,60 after a plain move) isn't used either. `window_place` stays red for it.
4. **The name on an arrow's banner breaks into a line for each word** ("E2E / Needs / Tool") though there is room, and lies over the description or over the notice of a failure, so neither can be read. Seen at 1200x775.

## Questions

- The views do report `tile.<namespace>.badge`: `crates/quiver-app/src/views/tiles/face.rs:38`. `generic_outdated_badge` waits for it and passes against the real Core, and the file has 79 lines. I'd leave the scenario, `views/README.md` and `docs/e2e.md` as they are. Is another commit meant?
- An arrow that runs and has an update ahead offers no Update anywhere: the banner has Stop, the menu Restart, and Settings says "Update available" without a button (`UpdateStatus::can_update`, `quiver-state/src/arrow_details/.../UpdateStatus`, true only when the main button is Update). Core keeps such an arrow running while it downloads. `update_running` starts the update through Core, as `quiver update` does. Should the page offer it?
