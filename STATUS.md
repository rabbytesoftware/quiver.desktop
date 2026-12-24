WORKING points 15 to 19
2026-12-24T20:08Z

No open questions.

# Report

Points 8 to 14:
- 8. While a window has an alert, AlertGuard stops every key press, shortcut and key release in it. The dialog gets the focus back when the window is activated and when somebody clicks on the shield. Tested without a screen with a stand-in alert (Tab, Enter as press and release, a shortcut). Tried under openbox and xfwm4 with a real arrow page: with the alert up, clicks, Ctrl-W, Tab and letters did nothing behind it; after the answer the page took them again.
- 9. Each GTK dialog has a WindowGroup of its own. Tried with two arrows that each show a notice and a third without one, under openbox, xfwm4 and Metacity: the third one's page takes clicks.
- 10. The time of a toast runs only while the main window is the active one, and begins again when it comes back. Tested with an inactive window.
- 11, 12, 13. Done.
- 14. Quiver ended when an arrow's window closed on Linux. The reason is proven, and it isn't the order of Destroy and Settle: I found no way for Settle to overtake Destroy. A small program with wry alone ended at a BadWindow after 6 and 25 rounds although the page went first, because GTK's last requests still lay unsent in its buffer when the window was destroyed. With the window gone first it ended in the first round. With the requests answered before the window goes: 576 rounds and no error.
  Now the window waits until GTK's thread has done what was waiting and the X server has answered (gtk_thread.rs, when_at_rest). That is a signal; the limit of one second is gone, so if GTK's thread hung, the window would hang too. An error trap stays on GTK's display, so an error of X is a line in the log and ends nothing.
  Scenario arrow_window of 12c9769e, merged locally with this branch, three boxes at once: 198 of 198 tests passed (3 tests, 22 rounds in each box), no X error in any log. The old code wasn't run in these boxes for comparison. The boxes were made from this machine's system, not from docker/e2e/Dockerfile.
  The test about a killed Core needs a Core that ends what the killed one left: it passes with quiver.core claude/atlantis-corejoin (080fbbb) and fails with develop and with 8e5c1ad, which take the process over again.

A correction: "tried under xfwm4" in the report on 1bf5ae31 was wrong. xfwm4 had ended at its start for want of xfconf, so there was no window manager. The tries above ran with it.

Merging claude/atlantis-e2e with this branch gives conflicts in window/open.rs, window/window_care.rs, services/arrow_windows/state.rs, embedded/parent/arrival.rs (gone here), quiver-platform linux/mod.rs and error.rs, two test files and the decision log. Both branches look up the X11 id of a new window in their own way.

Checks on 2a270348, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2635 passed, 0 failed, 2 ignored (as before)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc, quiver-app and quiver-platform, with stand-in C tools: type-checked, never run
- clippy with all targets for aarch64-apple-darwin, quiver-platform alone: type-checked, never run

Reviews: the last one read f1649942. Its three points are fixed in 2a270348, which was not reviewed again.

Tests of quiver-platform and quiver-app for Linux need an X server (xvfb-run, as in CI).

Changed macOS code: quiver-platform/src/macos/alert/ (mod.rs, notice.rs, open_sheet.rs), macos/mod.rs, instance/; in quiver-app, not compiled for macOS here: services/native_alert/sheet.rs, embedded/parent/mod.rs, the navigation handler in embedded/page/mod.rs.
Changed Windows code: embedded/native/windows/downloads.rs, services/native_alert/task_dialog.rs, embedded/parent/mod.rs, the same navigation handler.

To see on real machines:
- macOS: that quiver-app compiles; both sheets, also when one ends while a sheet of the page is open; whether Cmd-W and Cmd-M in the menu act behind a sheet; whether WebKit reports refused downloads.
- Windows: the task dialogs and that they go with their window; that a cancelled download can't be resumed; where WebView2 puts its number in a name with several dots (it is found before every dot).
