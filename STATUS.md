WORKING fault found: black window at start on X11
2026-12-24T16:57:13Z

## Faults found so far

**Quiver opens as a black window in about one of four starts on X11** (2 of 8 plain starts of 42ba5067, without the bridge; Xvfb, openbox, lavapipe).

- Steps: start the app and don't touch the mouse. Expected: the first screen. Seen: a window that is mapped and viewable and stays black. One frame is painted, then none, while Core is ready. Moving the pointer over the window draws the page at once.
- Likely place, not proven: gpui 0.2.2, `platform/linux/x11/client.rs`. The frame loop of a window starts with its `MapNotify`. It looks as if that event is read into the connection while another request waits for its answer, and then nobody looks at it until the next event comes.
- Scenarios fail by it at random ("painted (frame 1)"). Nothing in the repository works around it.

## Question

The views do report `tile.<namespace>.badge`: `crates/quiver-app/src/views/tiles/face.rs:38`, a child of the card's badge. `generic_outdated_badge` waits for it and passes against the real Core, and the file has 79 lines. So I'd leave the scenario, `views/README.md` and `docs/e2e.md` as they are. Is another commit meant?
