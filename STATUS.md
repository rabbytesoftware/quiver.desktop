WORKING point 14: Quiver ends when an arrow's window closes on Linux
2026-12-24T19:25Z

No open questions.

# Report

Points of 18:46Z to 18:51Z:
1. When it can't be told which of two saves of one address failed, the person reads "Couldn't save a file" (a new text). A save that finishes later is never said to be lost. With one save under way the name stays. Two such failures are never merged into one.
2. The time of a toast begins when the main window draws it, so a hidden window doesn't use it up. Tested on the model; not tried with a minimized window.
3. A question ends with its window and counts as not confirmed, on Linux and macOS through the same handle as a notice. Seen on Linux by closing the window with its own button. On Windows the task dialog is owned by the window and should go with it (not seen).
4. Tried under openbox and xfwm4: each click behind the alert opened one more. Now a window asks one question at a time, and an invisible X11 window over the one behind takes the clicks, an arrow's page included. Tried again: one alert, no click arrives. Keys still reach the window when it has the focus, so Ctrl-W closes it and the question.
5. No foreign GdkWindow any more. WM_TRANSIENT_FOR is set through x11rb (linux/keeping_over.rs) and a parent that is gone is a logged error; tested with a destroyed parent, and the property read back from a real alert.
6. One walk for each window that opens, no deeper than used (linux/opened_window.rs, x_server.rs). The new window is the newest one of this process with Quiver's class; an arrow's page uses the same id.
7. The page says that it is gone (WindowToHost::Gone), and the task ends then, whoever keeps a sender. Tested with nine windows whose senders are kept: no task is left. With four real arrow windows opened and closed: 4 tasks before, 7 while one is open, 4 after.

Found and fixed on the way: any system alert ended Quiver on Linux, "Remove ...?" too, because GPUI 0.2.2 has no window handle on X11.

Seen with a real page on WebKitGTK 2.52: download.destination() is the path Quiver gave with .part, the file is whole (5,000,000 bytes, compared), and the one-button alert is GTK's: a warning sign, "Couldn't save other.txt", one button "OK" over the whole width, in the middle of the arrow's window, with an empty title bar.

Checks on 1bf5ae31, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2630 passed, 0 failed, 2 ignored (as before)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc, quiver-app and quiver-platform, with stand-in C tools: type-checked, never run
- clippy with all targets for aarch64-apple-darwin, quiver-platform alone: type-checked, never run

Reviews: the last one read c5d97da1 and found four minor points. They are fixed in 1bf5ae31, which was not reviewed again and not tried again with a real window; its tests use a real X server.

Tests of quiver-platform and quiver-app for Linux now need an X server (xvfb-run, as in CI).

Changed macOS code: quiver-platform/src/macos/alert/ (mod.rs, notice.rs, open_sheet.rs), macos/mod.rs, instance/; in quiver-app, not compiled for macOS here: services/native_alert/sheet.rs, embedded/parent/mod.rs, the navigation handler in embedded/page/mod.rs.
Changed Windows code: embedded/native/windows/downloads.rs, services/native_alert/task_dialog.rs, embedded/parent/mod.rs, the same navigation handler.

To see on real machines:
- macOS: that quiver-app compiles; both sheets, also when one ends while a sheet of the page is open; whether WebKit reports refused downloads.
- Windows: the task dialogs and that they go with their window; that a cancelled download can't be resumed; where WebView2 puts its number in a name with several dots (it is found before every dot).
