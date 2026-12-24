FINISHED f5e0fa1c1e6117d07b7f348c389036960e92978c
2026-12-24T21:05Z

No open questions.

# Report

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
