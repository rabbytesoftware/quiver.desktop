## 16:20Z
From a check on a real Mac (`cargo check -p quiver-app --tests`): crates/quiver-app/src/services/arrow_windows/embedded/page/gate.rs:121 has `#[cfg_attr(target_os = "macos", expect(dead_code))]`, and the compiler says the expectation is unfulfilled when tests are built. No attribute may silence a lint at all: with point 3.4 and 3.5 (the gate registered in one place, the choice a function of the gate) the function is either used on macOS or isn't compiled there. The attribute goes. Look for others of its kind in what you change.

## 16:27Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:36Z
Q for later in your work: crates/quiver-platform doesn't compile its tests alone on macOS (`cargo test -p quiver-platform`): src/macos/quitting.rs:43 calls iter() on an NSArray, which needs the feature NSEnumerator of objc2-foundation; only quiver-app's features hide it. Add the feature to quiver-platform's Cargo.toml.

## 18:18Z
Both questions are answered.
1. page_downloads.rs, came_too_soon: yes, the same name within the second is the same file, with a line in the log.
2. unsaved_files.rs: yes, cap the alerts and log the rest. Name the number as a constant and test the edge. The queue ends when the window closes.
Every fault that is found gets fixed, with a test, also a rare one. Nothing goes on a list of things known and left, except what the points here say to leave.

## 18:26Z
One point on 3c0f6f56. under_way.rs, take_all_that_failed: when WebKit reports no refusals, a real failure is held until the page closes and then never told. Tell what is still held when the page closes, the way unanswered alerts are told by a toast, and don't let a second save of the same address wait behind it. Test it with a page that reports no refusals.
A review of 3c0f6f56 is being read meanwhile; its points may follow.

## 18:28Z
The first review of 3c0f6f56: all earlier points are fixed, two rare faults are left. Fix both with a test.
2. Linux: services/native_alert/gtk_alert.rs:64-81 never closes its dialog when the arrow's window goes, and arrow_windows/telling.rs:29 sends the name on it to the toasts as well. The dialog ends with its window, and a file is told once.
3. arrow_windows/hosting.rs:111 compares toasts_waiting(), which counts every toast, so with five others waiting a failed save is only logged. Count only the toasts of unsaved files.
4. Try a real download on WebKitGTK and say in STATUS.md what you saw: that `download.destination()` is the path Quiver gave, that the file is whole, and how the one-button alert looks.

## 18:29Z
The second review of 3c0f6f56 agrees, and found the same two faults as points 2 and 3. One thing to add to point 2, for macOS: GPUI's window calls `close()` without ending a sheet that is attached to it. End the sheet yourself before the arrow's window closes, so that none is left on the screen.

## 18:46Z
On 81bee050; two reviews of it are being read now, their points may follow.
1. page/downloads/under_way.rs, `tell_the_newest`: when it can't be told which of two saves failed, the toast names the wrong file. Don't name one then: say that a file couldn't be saved, without a name, and say nothing about a save that later finishes. With one save under way the name stays.

## 18:49Z
The behaviour review agrees with 81bee050. Three rare faults are left; fix each, with a test where it can be tested.
2. arrow_windows/hosting.rs `not_saved` and model/toasts/mod.rs `show_and_then`: when an arrow stops by itself while Quiver's main window is closed or hidden, the toast about its file runs out unseen. The time of a toast begins when the main window shows it.
3. native_alert/mod.rs, gtk_alert.rs and sheet.rs, `ask`: a question doesn't end with its window, only a notice does. With the main window closed while "Remove ...?" is up (Ctrl-W, Cmd-W), the alert stays behind and its answer does nothing. A question ends with its window too, and counts as not confirmed.
4. gtk_alert.rs `keep_over`: nothing in Quiver blocks the window behind an alert on Linux. Try under a real window manager whether a second click on Remove opens a second alert over the first. If it does, one question is up at a time and the window behind takes no clicks, as on macOS and Windows.
The rules review is still being read; its points may follow. Then FINISHED with the new hash.

## 18:51Z
From the rules review of 81bee050. Fix each.
5. services/native_alert/gtk_alert.rs:156, `keep_over`: the X11 id of the parent is read on the GPUI thread and used later on the GTK thread. When the window is gone in between, GDK answers null, and the gdkx11 binding makes that a panic in a GTK callback (dev) or undefined behaviour (release). Build no foreign GdkWindow: set WM_TRANSIENT_FOR on the window of the dialog through x11rb in quiver-platform/src/linux/, where a missing parent comes back as an error. Test it with a parent that was destroyed before.
6. quiver-platform/src/linux/windows_of_process.rs, `all`: it asks for the children of windows at depth 4 and never uses them, and the walk runs twice on the UI thread for every window that opens. Walk once, and no deeper than is used.
7. last_words.rs: `LastWords` ends only when every sender of the page is dropped. Make sure that a handler which wry keeps after the page can't leave a task waiting for each window that was opened; test it by opening and closing windows and counting what is left.
Both reviews are now in: points 1 to 7. Then FINISHED with the new hash.

## 19:11Z
From one review of 1bf5ae31; 1 to 7 are mended, the rules review is still being read. Older faults, found now:
8. Linux, services/native_alert/gtk_alert.rs:181-186: the shield takes only the pointer, so keys still reach the window behind a question (a click with openbox or xfwm4, Alt-Tab): Tab, Enter and the shortcuts then start or uninstall something behind "Remove Lab?", and Ctrl+Q quits. While a window has a question, no key press and no release does anything there, and the dialog gets the focus back when its window is activated. As on macOS and Windows.
9. Linux, gtk_alert.rs:133-139: `MODAL` without a group of its own grabs every window of the GTK thread, so while one arrow asks something the page of another arrow takes no click and no key. Give each dialog a `gtk::WindowGroup` of its own, or leave `MODAL` out now that the shield is there. Try it with two arrows that each show a notice.
10. shell/mod.rs:136 with model/toasts/mod.rs:40: a window that is covered goes on drawing on Windows and on Linux with a compositor, so "Couldn't save x" runs out behind an arrow window. Its time runs only while the main window is the active one. Test with an inactive window.
Not here: the Enter that answers a question opens it again, because GPUI clicks when the key is released (installed_alert.rs:37-47). claude/atlantis-motion mends that for every control: a click by keyboard needs its key to go down there. Leave it.

## 19:12Z
The rules review of 1bf5ae31 is read; with 8 to 10 this is all of it. It found 8 and 10 too, and nothing that wouldn't build on macOS or Windows.
To 8: keys typed into an arrow page's own X window never reach GPUI, so a click on the shield also hands the focus back to the dialog. Test the part of GPUI without a screen, with a stand-in alert: Tab, Enter as press and release, and a shortcut do nothing behind an open question.
11. linux/x_server.rs: `LONGEST_CLASS` is also the length that is read for `_NET_WM_PID`; give the two names of their own.
12. quiver-ui's open_questions.rs is tested only from quiver-app (views/alert_in_hand.rs): put a test beside it.
13. docs/decision-log.md says that a toast waits until somebody can see it, and that keys still reach the window: both follow what 8 and 10 change.
Then FINISHED with the new hash.

## 19:21Z
14. Found by the end-to-end session, and the worst one left: on Linux Quiver itself ends (status 1, GDK `BadWindow` on destroy or unmap) now and then when the window of an arrow closes: on Stop, and when Quiver closes after its Core was killed. 2 of 30 runs, also with older code. Likely, not proven: when the run ends by itself, `pump.rs` (`window_gone`) lets the page go on another thread, so the `Destroy` of page_guard.rs:19 can come after the `Settle` that the window waits for (embedded/mod.rs, `settled`); the window is then gone before its page. Prove the reason first. The page is always gone before its window goes, however the closing began, and not by waiting longer. An error of X on a window that has gone doesn't end Quiver. Test the order without a screen, and run the scenario `arrow_window` of claude/atlantis-e2e (12c9769e) at least 60 times, three boxes at once.

## 20:07Z
From the review of the code of 2a270348; 8 to 14 are mended. The review of the behaviour may add to it.
15. An arrow's page doesn't get the keyboard back after an alert. arrow_windows/arrow_view.rs:27-31 focuses the page on activation only when the window has no alert, and nothing does it when the alert ends. On Windows closing the task dialog activates the window while `TaskDialogIndirect` still runs, so the alert is still there when the callback comes, and after "OK" a game gets no keys until the person clicks it. On Linux the same happens when the window manager's focus comes before the answer. When the last alert of a window ends and the window is active, its page gets the focus, after a message and after a question alike. A test without a display: activate while the alert is up, answer it, expect `HostToWindow::Focus`; and with the window not active, expect none.
16. embedded/mod.rs, `settled`: Quiver's own thread waits without a limit for the GTK thread, so a GTK thread that hangs freezes the whole app, Ctrl+Q and SIGTERM included. Keep the order without the wait: the window is hidden at once and closed when the page is told gone, and Quiver's thread goes on. Quitting may wait for the pages, with a limit after which it ends all the same, and says so in the log. Tests: a GTK thread that is held, closing a window and quitting meanwhile; and the order as before.
17. services/gtk_thread.rs:34-44, `when_at_rest`: it runs at the default idle priority, so work of a lower priority can still wait behind it. Its name and the decision log say more than it does: name it for what it guarantees, and test it with work of a lower priority.
18. services/native_alert/gtk_shield.rs has no test of its own; an X server allows one.
19. Run the scenario of 14 once with the old order in the same boxes, for as many rounds as it takes to see the crash, up to 200, so that the 66 clean rounds can be told from luck. If it doesn't show, say so.
Then FINISHED with the hash.

## 20:08Z
From the review of the behaviour of 2a270348; with 15 to 19 this is all of it. Its first and third point are 16 and 15.
To 16: work on files runs on the GTK thread as well (page_downloads.rs, `begin` and `has_ended`: exists, reserve, rename), so a Downloads folder on a stalled network or FUSE mount is enough to hold it. A way that keeps the order: on close the page is stopped and the window taken off the screen at once, `on_window_should_close` answers no, and the window is removed by a task after `settled().await`; on quit the same with a limit.
20. The files of a download are looked at, reserved and renamed on a thread of their own, not on the GTK thread, on each system where they run on a thread that draws.
21. An alert takes the keyboard from other programs: services/native_alert/gtk_alert.rs:136 with gtk_shield.rs:34-40 calls `present_with_time` with the server's time at the first showing, which gets past the window manager's protection. A download that fails in the background then jumps in front of what the person types elsewhere, and their next Enter dismisses it unread. At first plain `present()`; the server's time only when Quiver's window is activated or the shield is clicked.
22. quiver-platform/src/linux/window_shield.rs, `take_clicks`: the wheel counts as a click and pulls the dialog forward. Buttons 1 to 3 only.
23. Linux with an input method: text that is composed goes straight to GPUI's input handler (its linux/x11/window.rs:1018-1026), past quiver-ui/src/surfaces/alerts/alert_guard.rs, into a field behind a question. While a window has an alert nothing in it holds the focus; afterwards it returns to where it was, by the one owner for this. The same for composed text on macOS and Windows, where the system doesn't hold the window anyway.

## 20:57Z
crates/quiver-app/src/arrow_windows/tests.rs declares two types, `OneButton` (line 21) and `Setup` (line 43). A file holds one type and is named after it, test files too: give them files of their own. Then run the checks again and set FINISHED with the new hash.

## 21:00Z
From the review of the behaviour at 332afb25: 15 to 17 and 20 to 23 hold on this branch, nothing is left in it. The review of the code still runs. What is left shows only together with motion, which is agreed and joined before you, so do that here, where you know the windows:
24. Merge claude/atlantis-motion at exactly 89513f4e into this branch with a merge commit. It holds Settings up to 654ac610. Where both made the same thing one owner stays: quiver-ui/src/style/tab_place.rs for the keyboard's place, quiver-ui/src/presses.rs for a press, your way for the alerts, the native windows and the shield. Conflicts to expect: `lib.rs`, `main.rs`, `shell/mod.rs` (both sides), `model/app_model.rs`, `model/toasts/`, `services/native_alert/`, `open_modals.rs` and its tests, quiver-platform (`Cargo.toml`, `error.rs`, `macos/`, `windows/mod.rs`; motion moved files of macos/ into folders, and `notice.rs` and `open_sheet.rs` belong where they are now), `i18n/en/shell/app.rs`, docs. The behaviour of both sides stays, with its tests.
25. quiver-ui/src/surfaces/alerts/alert_guard.rs:44-60 keeps a bare focus handle. When the answer takes the control away (Remove host, remove a row), or it goes while the alert is up (a list that refreshes, Start that becomes Stop), the handle isn't drawn any more, no `on_focus_out` comes, no place takes over, and Tab starts at the top; in an arrow's window Ctrl+W and Ctrl+R are dead until a click. Keep `CameFrom::now` and give back after the frame that follows the answer, with `what_is_left`. Tests through `window_root`, for the main window and an arrow's: the control stays, goes with the answer, goes during the alert.
26. shell/toast_keyboard.rs:25-26: an alert blurs the X of a pinned toast, and the next frame records that the keyboard came from nowhere. `follow_toast` does nothing while there is an alert. A toast that goes during the alert gives back where it came from. Test both.
27. open_modals.rs: `give_the_top_one_the_keyboard` of motion gets your question for `has_an_alert` around `take_the_keyboard`, `end_the_frame` is called all the same. A dialog that first opens during an alert records what the guard remembers, not nothing. Test: a dialog that opens behind a question, composed text, then the answer, then the dialog closed.
28. The Enter that answers a system question doesn't press the button that asked it again (installed_alert.rs): with press and release as separate events, on Linux; for Windows say what its order of events is.
Then the full checks, one reader who wrote nothing and compares the merge with both sides, and FINISHED with the hash.

## 21:03Z
From the review of the code at 332afb25; with 24 to 28 this is all of it. Before or after the merge, as it suits you. Short paths are under crates/quiver-app/src/.
29. MAJOR: on Linux and Windows the wait of 3 seconds at quitting doesn't happen. GPUI 0.2.2 ends its loop when the last window is gone (`linux/x11/client.rs:250`, `windows/platform.rs:718`), so the task in window/closing/quitting.rs:27-42 never goes on, and only `clean_up_first` (window/main_window.rs:99-103) runs, which doesn't wait for the files thread. A finished download can stay as `name.part`, a half one stays behind. Do the bounded wait where it can't be skipped: in the clean-up, blocking, at most 3 seconds, or keep a window until it is over. The person sees the windows go at once in either case. A test that ends the loop as the system does, since `TestAppContext` doesn't, and one for `all_gone_and_their_files_done` (services/arrow_windows/embedded/mod.rs:131-138). docs/decision-log.md:408 is true again then.
30. (21) services/native_alert/gtk_alert.rs:126-150 has no test: under Xvfb with the focus in another window and a parent given, the dialog isn't modal and takes no focus when mapped; with the focus inside the parent it does. When the focused window goes during the walk to its parents, take it for elsewhere, not for ours.
31. quiver-platform/src/macos/page_saving/place_answer.rs: test without a window that it answers exactly once, and null when it is dropped, with a block that counts.
32. quiver-platform/src/linux/hiding.rs:9-16: a window that is minimised is unmapped already, so `UnmapWindow` alone doesn't withdraw it and its entry stays in the taskbar. Send the `UnmapNotify` to the root as ICCCM 4.1.4 asks. Test under Xvfb that it is sent.
33. docs/decision-log.md, the list of unsafe code: the deferral on Windows is completed in a later job; say so.

## 21:42Z
198a9091 is agreed by both reviews and goes to the joining. Rare ones, on top, in small commits. Paths under crates/quiver-app/src/.
34. macOS, quit from the Dock or at logout: `clean_up_first` (window/main_window.rs:99-116) runs while the main window is on screen, so it looks frozen for the shutdown of the local Core and up to 3 seconds more for the files. Take the windows off the screen first, as the menu's Quit does.
35. services/native_alert/answer_on_release.rs: a click with the mouse doesn't wait for any key, only an answer given by a key waits for that key. So a click with Shift or Ctrl held counts at once, and a release that a global shortcut swallowed blocks nothing.
36. The wiring has no test: without `end_pages(&services)` (window/main_window.rs:104) everything stays green, and so it does without `connect_key_press_event` or `connect_focus_out_event` (services/native_alert/gtk_alert.rs:142-175). One test each that fails then; the keys can be sent to the dialog under Xvfb.
37. window/closing/quitting.rs:186: `display::use_x11()` changes the environment while other tests read it. Set it before any thread begins, or give that test a process of its own.
Then the full checks and FINISHED with the hash.

## 21:52Z
38. window/main_window.rs:161 proves the wait at quitting by writing 64 MB and by how long that takes: on a fast disk it can pass without the wait, and on a slow one it is slow. Hold the file's end with a channel the test lets go of once the clean-up has been entered, so that it can only pass when the clean-up waited. 34 to 37 are in; this one goes on top, then FINISHED with the hash.

## 21:53Z
3c25c252 is agreed. With 38, and then it is over:
39. window/main_window.rs:161-171: through `end_with` the test registers the real handlers of SIGTERM, SIGINT and SIGHUP for its whole process, and from then on the test binary ignores Ctrl+C and CI's cancel. Split the clean-up out of `end_with`, so that the test sets up only that.
40. window/closing/quitting.rs:183-203: under a Wayland desktop `xvfb-run` leaves `WAYLAND_DISPLAY` set, and the test's window opens on the real desktop. Run the tests with `env -u WAYLAND_DISPLAY` wherever the repository runs them (Makefile, ci.yml), and say so where testing is described.
