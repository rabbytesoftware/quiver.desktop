## 16:27Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 16:37Z
Yes: as you'd choose. The type in quiver-platform, the Linux reading beside the GTK thread in quiver-app/src/services, listed in docs/architecture.md with the others, no new dependency. It also hears of a change while Quiver runs (the setting's notify signal). Since the portal isn't read, the clock's 12 or 24 hours stays as it is.

## 16:46Z
Your question on what stops: as you propose. The spinner and the bar without a number keep going, since they are the only sign that work goes on (Crowbar treats its spinner the same way); the blinking of GlyphKind::Running stands on its first frame. One place says which movements are essential, and docs/architecture.md names them.

## 17:09Z
At fcdde8f5, `crates/quiver-platform/src/macos/` has 16 source files (14 at 42ba5067; `motion_watch.rs` and `observer.rs` are new there). A folder has at most 15. Group files that belong together into a subfolder named after what it provides.

## 17:16Z
A change to the protocol. After you wrote FINISHED or QUESTION, stay reachable: start one background command that fetches the -lead branch of this part once a minute and ends when its hash changes, or after three hours, and end your turn. When it ends with a change, read what was added to LEAD.md, set STATUS to WORKING and do it. (This loop is for the notes only; the rule against polling in tests stays.)

## 17:36Z
Read at e049a189. The behaviour is fine; macOS compiles and its two tests pass on a Mac. These are left:
W1 quiver-core-client/src/self_announce/flow.rs:194 logs `message`, Core's own text; lines 127, 172, 200, 227 and 255 log `err`, which shows it too. quiver_core_client::Error gets the same without_what_core_said that quiver-state's error has (one owner; quiver-state's uses it if it can), and line 194 logs the status.
W2 The same with `err` of a request: quiver-state/src/arrow_details/invoke/checks.rs:79, queries/host.rs:115, persistence/entity_stream.rs:209, listeners/queue_asker.rs:36. Then look once through every log line of the workspace that prints an error of a request.
W3 quiver-app/src/main.rs:25 and 43: run(demo_mode: bool) and services(demo_mode: bool) are flag parameters. main chooses the services and hands the result to run.
W4 quiver-ui/src/surfaces/toast.rs:33: close is an unnamed tuple of three; `Close` names them already.
W5 quiver-app/src/views/settings/parts/appearance.rs:213: debug_bounds(..).is_none() proves nothing: ask the model.
W6 quiver-app/src/services/motion/mod.rs:18: when the watch can't start, the setting that was already read is thrown away, so somebody who asked for less motion gets all of it. Use what was read in that case too.
W7 Closing the last pinned toast with the keyboard leaves nobody with the keyboard: it goes back to where it was.
Then the full checks and FINISHED with the new hash.

## 18:20Z
Two points on 74d35fa6, both rare. Fix each with a test.
1. shell/toast_keyboard.rs:21-24 records what has the keyboard also while a dialog is open. Tab to the X of a pinned toast, click something that opens a dialog, close the dialog, press Enter on the last toast: the keyboard goes to a field that is gone, and the keys are dead. Don't record `came_from` while a modal is open; test it with a dialog in between.
2. quiver-state/transport/ws_manager.rs:163 cuts the query from the path it prints, but `reason` comes from services/core_api/mod.rs:134 with the whole path. Build that message from the path without its query.
Then FINISHED with the new hash.
