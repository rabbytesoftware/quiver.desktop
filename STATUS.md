WORKING a failure whose file isn't certain is told without a name
2026-12-24T18:47Z

No open questions.

# Report

Points of 18:26Z to 18:29Z:
- under_way.rs: a failure that is held is told by a toast when the page closes. A closed window's page is still heard for that until it is gone (last_words.rs); nothing else it asked for is acted on. What the engine breaks off because the page closes isn't told. A second save of the same address doesn't wait: each further failure is told at once with a name that wasn't told yet. Tested as a page whose engine reports no refusals. The price if WebKit does report them is in the decision log.
- The alert ends with its window: OpenNotice, let go before the window closes, closes the GTK dialog and ends the sheet on macOS. The task dialog on Windows is owned by the window and should go with it (not seen). An alert that nobody answered is then told once by a toast.
- Only the toasts of unsaved files count for their limit of five.
- Tried on WebKitGTK 2.52 under Xvfb with openbox, with the real arrow window and page: download.destination() was the path Quiver gave, .../whole ñ.txt.part, then the file had its name and all 5,000,000 bytes, compared with what the page made. The alert is GTK's: a warning sign, "Couldn't save other.txt", one button "OK" over the whole width, in the middle of the arrow's window and above it, with an empty title bar. When the window closed, the alert went and two toasts followed, one after the other.

Found by that try, older than this branch's last points, and fixed:
- Any system alert ended Quiver on Linux, also "Remove ...?": GPUI 0.2.2 has no window handle on X11 (unimplemented!). Each window's X11 id is now looked up when it opens (alert_parents.rs). The question before a removal was seen working again.
- That lookup used Xlib, which ends the process when another program's window closes at the wrong moment. It uses x11rb now (quiver-platform/src/linux/windows_of_process.rs); quiver-app no longer names x11-dl.

Earlier points R1 to R10 are done as reported before. The same name or address within the second is the same file and only logged. At most five files wait for an alert (MOST_AT_ONCE).

Checks on 81bee050, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2622 passed, 0 failed, 2 ignored (as before)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc, quiver-app and quiver-platform, with stand-in C tools: type-checked, never run
- clippy with all targets for aarch64-apple-darwin, quiver-platform alone: type-checked, never run

Reviews: the last one read up to bd297b89 and found four minor points. All are fixed in the last two commits, which were not reviewed again.

Changed macOS code: quiver-platform/src/macos/alert/ (mod.rs, notice.rs, open_sheet.rs), macos/mod.rs, instance/; quiver-app services/native_alert/sheet.rs and the navigation handler in embedded/page/mod.rs. The last two were not compiled for macOS here.
Changed Windows code: embedded/native/windows/downloads.rs, services/native_alert/task_dialog.rs, the same navigation handler.

To see on real machines:
- macOS: that quiver-app compiles; the sheet, also when it ends while a sheet of the page is open; whether WebKit reports refused downloads.
- Windows: the task dialog and that it goes with its window; that a cancelled download can't be resumed; where WebView2 puts its number in a name with several dots (it is found before every dot).
