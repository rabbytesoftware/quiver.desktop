FINISHED 400fcb7cfd7d15e3e5b15269c0384a64810103b9
2026-12-24T22:05Z

No open questions.

# Report

Points 38 to 40:
- 38. The test plays the files thread itself. It gets a job only when somebody waits for the files, says then that they are done, and Quiver may end only after that. It fails without end_pages and without wait_for_pages. No file is written. It passed 100 times in a row.
- 39. clean_up_with is split out of end_with, and the test sets up only that. No test calls end_with any more, so none registers the handlers of the signals.
- 40. env -u WAYLAND_DISPLAY in the Makefile (test) and in ci.yml (the Linux job). cargo xtask gate runs the tests too, so it takes the variable away as well. The macOS and Windows job is as it was. CONTRIBUTING.md and the table in README.md say it. Not tried on a Wayland desktop; the changed line of ci.yml has not run on GitHub.

Checks on 400fcb7c, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2886 passed, 0 failed, 1 ignored (a measurement that is run by hand)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo clippy -p quiver-app --all-targets --features e2e-bridge -- -D warnings, as CI has it
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc and for aarch64-apple-darwin, quiver-app and quiver-platform: type-checked, never run, with stand-ins as before

These three commits were not read by a separate reviewer. No macOS or Windows code changed.

# Earlier report, on 3c25c252

Points 34 to 37:
- 34. The windows were taken off the screen already: applicationShouldTerminate, which the Dock and a logout ask too, calls orderOut on each (quiver-platform/src/macos/quitting.rs, it came with motion). That may not have reached the screen, because the main thread waits right after it and no turn of the event loop comes. Now CATransaction::flush sends it at once. Type-checked only: whether the windows really go at once has to be seen on a Mac.
- 35. An answer waits only for the key that gave it (Enter, Space or Escape). Other keys that are held or let go change nothing, and a click counts at once. Tried with a click while Shift was held under openbox and xfwm4, and with each of the three keys held and tapped under openbox.
- 36. Four tests of the wiring: the clean-up waits for the files of the pages; an answer waits for its key; it counts when the dialog loses the keyboard; a click counts at once. I took out end_pages, the key press handler, the focus out handler and the look at the click one by one, and each time a test failed. The events are given to the dialog directly and don't come through the X server. The test of the clean-up writes 64 MB meanwhile, so it proves the wait by the time that takes and not by a signal.
- 37. The test doesn't change the environment any more. It didn't need X11: GPUI's code ends the loop with the last window under Wayland too. It has run under Xvfb only.

Checks on 3c25c252, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2886 passed, 0 failed, 1 ignored (a measurement that is run by hand)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc and for aarch64-apple-darwin, quiver-app, quiver-platform and quiver-ui: type-checked, never run, with stand-ins as before

These three commits were not read by a separate reviewer.

macOS code changed: quiver-platform/src/macos/quitting.rs, and the feature CATransaction of objc2-quartz-core. No Windows code changed.

# Earlier report, on 198a9091

Points 24 to 33:
- 24. claude/atlantis-motion at 89513f4e is merged (433347e6). No test that either side had added is missing. Where the sides met:
  - Toasts: one model for the passing toast, the unsaved files (one after the other, told again when cut short) and the pinned ones with an X. The time of the first two runs only while the main window is the active one.
  - The log file starts after the claim of the data folder, so a second start writes nothing. What a start that is stuck finds out is told to the person, but its debug line goes nowhere.
  - One Question in quiver-platform for both the sheet and motion's task dialog on Windows. notice.rs and open_sheet.rs stay in macos/alert/. The notice about a file on Windows still uses GPUI's prompt.
- 25. kept_focus.rs keeps CameFrom and gives back after the frame that follows the answer, with what_is_left. Tests through window_root: the control stays, goes with the answer, goes during the alert. In an arrow's window: goes with the answer and during the alert, and Reload still reaches the page.
- 26. follow_toast looks away while there is an alert and until the focus is back. Both cases are tested.
- 27. end_the_frame is called all the same, and a dialog that first opens behind an alert records what the guard keeps. The test types into the fields; it doesn't use a real input method.
- 28. On Linux an Enter that was held answered after a quarter of a second, and Quiver's window then got the rest of it as new presses, because GPUI doesn't mark repeats under X11. The GTK dialog now stays until every key is let go. Tried under openbox and xfwm4 with Enter, Space and Escape, held and tapped, and under openbox with Shift tapped meanwhile.
  Windows, from the documentation and GPUI's code, not tried: the dialog ends when the key goes down, so Quiver's window hears the release alone, or repeats with bit 30 of WM_KEYDOWN set. presses.rs ignores both, and a test sends a held press and then a release.
- 29. The wait is in the clean-up now, blocking, at most 3 seconds, after the windows are gone. On macOS and Windows the pages end there directly, because their queue doesn't run any more. One test ends GPUI's real loop with its last window under Xvfb, and one is for all_gone_and_their_files_done. Tried with a Downloads folder that hung for 1.5 seconds: the windows went at once and Quiver ended when the files were done. With one that hung for ever it ended after 3 seconds and said so in the log.
- 30. Tested as asked. A focused window that goes during the walk counts as elsewhere.
- 31. Tested with a block that counts. That test is compiled for macOS here and has never run.
- 32. The UnmapNotify goes to the root as well, tested under Xvfb. Not tried with a taskbar.
- 33. Said in the decision log.

Checks on 198a9091, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2882 passed, 0 failed, 1 ignored (a measurement that is run by hand)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc and for aarch64-apple-darwin, quiver-app, quiver-platform and quiver-ui: type-checked, never run. The C tools and what gpui and gpui_media generate from Apple's headers were stand-ins.

An arrow's window was opened and closed 180 times on the merged code (f20b0340, three X servers at once): no X error, no window left over. The scenario arrow_window was not run again after the merge: claude/atlantis-e2e at 12c9769e and motion conflict in about 20 files, most of them of the scenarios.

One reader who wrote nothing compared the merge with both sides and read the commits up to f20b0340. It found no behaviour lost. Its one fault, Shift ending a held answer, is fixed in 198a9091, which was not reviewed again.

macOS and Windows code changed since the last report: quiver-platform/src/macos/ (alert/, load/, page_saving/place_answer.rs, mod.rs), windows/mod.rs; in quiver-app services/native_alert/sheet.rs and task_dialog.rs, embedded/thread/ui.rs, embedded/mod.rs, window/closing/quitting.rs, window/main_window.rs.

To see on real machines, besides the list below:
- macOS and Windows: quit while a page saves a file, and the file is whole or gone.
- Windows: a question answered with Enter, tapped and held.

# Earlier report, on f5e0fa1c

Points 15 to 23:
- 15. An arrow's page gets the keyboard back when the last alert of its window ends and that window is the active one.
- 16, 17, 18. A window that closes is hidden at once and removed when its page is gone. Nothing waits on the window's thread. Quitting waits at most 3 seconds and says so in the log.
- 19. The order before point 14, in the same boxes: 5 of the first 66 tests ended with a BadWindow (DestroyWindow, UnmapWindow), then I stopped that run. The order now: none of 198.
- 20. Files of a download are looked at, reserved, renamed and removed on a thread of their own, on all three systems (embedded/files_thread.rs, page/downloads/download_desk.rs). Tried on Linux with a Downloads folder on a FUSE mount that was stopped while a page was saving: the page went on, its window went away about 50 ms after it was closed, and the 3 seconds of quitting held. What ended before the page closed still counts.
  Quiver now answers WebKitGTK, WebView2 and WebKit itself, because wry looks at the disk on the thread that draws.
  - On macOS that is new code: quiver-platform/src/macos/page_saving, put in by LoadWatch. Each download is known by its object there. So the guessing about failures without a name (R1) is gone, and with it the text "Couldn't save a file".
  - wry saves everything a page offers when it is given no handler. That default is taken away. On Windows it had also been hiding WebView2's own window for downloads, against what docs/arrow-apps.md says; that window should show now.
  - WebKitGTK has to be 2.40 or later, because the answer comes later.
- 21. Done differently from the note, because a plain present() isn't enough: tried under openbox, xfwm4 and Metacity, the dialog still took the keyboard from another program in all three. Now the dialog takes it only if its own window, or the page in it, has it. Else it is shown without the focus and not modal (xfwm4 gives the focus to every modal window). Tried under all three, with Quiver in front and with another program in front: right in all six. When the X11 id of a window isn't found, its dialog takes the keyboard.
- 22. Only buttons 1 to 3 on the shield count.
- 23. Nothing in a window holds the focus while it has an alert, and AlertGuard returns it afterwards, unless the answer moved it. Dialogs inside the window take none meanwhile. The peeking sidebar stays where it is (shell/peeking.rs, a small change). Tested without a screen; not tried with a real input method.

Note of 20:57Z: OneButton and Setup have files of their own in arrow_windows/tests/. services/arrow_windows/tests.rs held four types, already before this branch, and is split in the same way. The tests themselves are the same.

Found on the way and fixed:
- Closing the main window with an arrow's window open asked to quit more than once.
- The answer to an alert of a window that leaves could count for a new window of the same arrow.
- arrow_windows/mod.rs was over 500 lines; its tests have their own file.

Checks on f5e0fa1c, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2637 passed, 0 failed, 2 ignored (as before)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc, quiver-app and quiver-platform, stand-in C tools: type-checked, never run
- clippy with all targets for aarch64-apple-darwin, quiver-platform and, for the first time, quiver-app: type-checked, never run. The C tools and the files gpui and gpui_media generate from Apple's headers were stand-ins.

Scenario arrow_window of 12c9769e, merged locally with 5a4bfef5, three boxes at once: 198 of 198 passed. 8b8b6bb7 after it changes how alerts take the keyboard and wasn't in that run. The Core was claude/atlantis-corejoin (080fbbb); one test fails with develop. The boxes were made from this machine's system, not from docker/e2e/Dockerfile.

Reviews: three separate ones read everything since 2a270348 except the last two commits, one of text and one that only moves test code. What they found right is fixed.

Merging claude/atlantis-e2e with this branch gives conflicts, among them window/open.rs, window/closing/open_windows.rs, shell/mod.rs and services/arrow_windows/mod.rs. In those four, both sides are kept.

Changed macOS code: quiver-platform/src/macos/ (alert/, page_saving/, load_watch.rs, load_listener.rs, finished_download.rs, mod.rs), instance/; in quiver-app services/native_alert/sheet.rs, embedded/native/macos/, embedded/parent/mod.rs, embedded/page/mod.rs.
Changed Windows code: embedded/native/windows/, services/native_alert/task_dialog.rs, embedded/parent/mod.rs, embedded/page/mod.rs.

To see on real machines:
- macOS: save a file, save the same one twice quickly, close the window while one is being saved, and look at the Dock's stack; both sheets, also when one ends while a sheet of the page is open; whether Cmd-W and Cmd-M in the menu act behind a sheet.
- Windows: save a file and see WebView2's window for downloads; that a cancelled download can't be resumed; the task dialogs and that they go with their window; where WebView2 puts its number in a name with several dots (it is found before every dot).
- Linux: composed text with an input method while a question is open.
