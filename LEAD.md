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

## 18:21Z
More points on 74d35fa6, from the second review. Every fault gets fixed; test what behaves.
3. quiver-state/src/core_api/mod.rs:62-66 says "quiver.core answered N" for any status that isn't zero. The app's own transport makes a 502 when the connection fails and a 504 on a timeout (quiver-app/src/services/core_api/mod.rs:98-103), so a Core that can't be reached is logged as one that answered, and the cause is lost. For `is_proxy_failure()` keep the transport's own text; check first that nothing needs the status.
4. To point 2 about the query: cut it at services/core_api/mod.rs:91 too.
5. views/settings/parts/appearance.rs:213: no test says any more that the theme editor is hidden in Auto. Keep the assertion on the model and add one that fails when the editor is drawn.
6. quiver-core-client/src/self_announce/flow.rs:196 and :258: arguments of a macro at column 0. Bind `let reason = …` as the other lines do.
7. quiver-ui/src/surfaces/toast.rs:60: close_through does nothing, without a sign, when it is called before on_close. Hand the focus handle to on_close.
8. The cause of a decode failure is dropped whole in listeners/followed_downloads.rs:25, listeners/runtime_stream.rs:17, remote/pairing.rs:78 and self_announce/api.rs:82. Keep serde's `classify()`, line and column, which hold no values.

## 18:26Z
At b4ebad00, `crates/quiver-app/tests/core_api.rs:66` still has a trailing comment in `an_unreachable_daemon_is_a_proxy_marked_502_so_reads_retry_and_writes_do_not`, a function this push changed. A changed function carries no comments: remove it.

## 18:33Z
Two points on d838a212; the other six are fixed.
9. quiver_core_client::malformed says "line 0, column 0" for an error of serde_json::from_value, which has no position: listeners/followed_downloads.rs:22 and :28, listeners/runtime_stream.rs:17, self_announce/api.rs:81. Leave the position out when `line()` is 0, test it with a from_value case, and word docs/architecture.md to match.
10. services/core_api/mod.rs:108 takes `proxy_error` from a header of an answer that came over the wire, so a server that answers 502 with that header gets its body logged as the transport's own words. An answer from the wire is never one of the transport's; the real failures are built by proxy_failure. Check first that no test or developer fault needs the header.
Another review of d838a212 is being read; its points may follow. Then FINISHED with the new hash.

## 18:33Z
The second review of d838a212 agrees. Two rare things it saw, to fix with 9 and 10:
11. shell/mod.rs, follow_toast counts any modal in the stack, drawn or not. SettingsDialog and InspectDialog give an unopened Dialog while their data isn't there, and the page is usable meanwhile: closing the toast by its X then doesn't give the keyboard back. Ask whether a modal is drawn.
12. After the Sheet of the search inspector closes, the keyboard stays on something that is gone, so keys are dead until a click or Tab. Give it back to where it was when the sheet opened. Check the dialogs for the same, and test one of each.

## 18:44Z
The design review agrees with 8627d5b5. One small fault is left, please mend it with a test.
13. quiver-ui/src/surfaces/modals/borrowed_keyboard.rs, `give_back`: when confirming takes away the button that opened the dialog (Remove host in the removed row, Uninstall), the keyboard goes to something that is gone: no ring, Enter does nothing, and Tab starts again at the top of the window. Whoever takes the opener away says where the keyboard goes instead: the next row, or the one before when it was the last, or the Add button when none is left; for an uninstalled app what now stands in the place of its button. Cover every dialog and sheet whose opener can go.
A rules review is still being read; its points may follow. Then FINISHED with the new hash.

## 18:45Z
From the rules review of 8627d5b5; points 9 and 10 are fixed and no fault was found in the behaviour.
14. borrowed_keyboard.rs:32-34 leaves the keyboard alone when it was moved elsewhere, as docs/architecture.md promises, but no test holds it. Add the case to tests/behaviour/borrowed_keyboard.rs: another field gets the keyboard in the same update that closes the dialog, and keeps it.
15. borrowed_keyboard.rs:20: `is_at(place)` sets a place but reads like a question. Name it for what it does.
Both reviews are now in: points 13 to 15. Then FINISHED with the new hash.

## 19:00Z
At cb4e350a, `crates/quiver-ui/tests/behaviour/borrowed_keyboard.rs` holds two types, `Page` and `Rows`. One type a file, named after it, test files too: give each its own file in a module of that test.

## 19:06Z
On 282957e6, from one review; the other is still being read.
16. One Enter closes a dialog and then presses the button behind it. GPUI clicks when the key is released, on whatever has the keyboard then; a field acts when the key goes down. So Enter in the field of Rename saves, closes, gives the keyboard back to the row's button, and the release opens its menu again. Adding a host does the same when the host answers quickly. A click by keyboard counts only when the key went down on the same control: quiver-ui/src/style/pressable.rs, and tree_row.rs and small_button.rs, which have clicks of their own. Test it with the press and the release as separate events; `simulate_keystrokes` sends no release.
17. This replaces a part of 13: when the opener is gone, the keyboard is never handed to a control that does something on Enter (Stop where Start was, Install after an uninstall, Retry of the next host). Its place holds the keyboard, Enter and Space do nothing there, and Tab goes on to the next control, Shift+Tab to the one before. When nothing is left in that view, or the view is gone, the page holds it and Tab starts at its first control. claude/atlantis-shell follows the same rule in Settings (quiver-ui/src/style/tab_place.rs); the two become one when they are joined, so keep yours small.
18. pressable.rs: a control that is disabled counts as gone, because `!self.enabled` returns before `control_drawn`. It keeps its place, and the keyboard.
19. drawn_controls.rs, `frame_drawn`: the following never ends, so a list that is refreshed or a folder that is closed much later still moves the keyboard. It ends when the opener has been drawn again and the job or question behind the dialog is over, and at the latest when the person uses the mouse or a key.
20. The question of the system isn't a dialog of the kit: after a row of the sidebar is removed through it, the keyboard stays on the row that is gone. The same rule holds there.

## 19:07Z
To 17 to 19, a way that needs less: when a control goes, move nothing. The keyboard stays on the handle that is gone, so Enter and Space do nothing. The neighbours are looked up only when the person presses Tab or Shift+Tab (`FocusNext` and its counterpart in menu/mod.rs, `step_inside` in modals/tab_keys.rs). Then nothing has to be followed, and 19 falls away. It holds also for a control that goes without any dialog. Take this way unless something speaks against it; then say what.
What stays as it is: when a dialog, a sheet or a pinned toast closes and the control the person came from is still there, the keyboard goes back to it. A new step of a dialog gives it to its first field, and an empty field sends nothing on Enter.
21. drawn_controls.rs, `frame_drawn`: a frame in which nothing can be pressed isn't noticed, so an old place stays. It falls away with the above, or else mend it.
Change the tests that expect the jump (keyboard_place.rs:57, Remote, the arrow page) and docs/architecture.md.

## 19:08Z
This replaces 17, 18, 19, 21 and the way described with 21. The second review has compared your quiver-ui/src/keyboard with quiver-ui/src/style/tab_place.rs of claude/atlantis-shell: both mend the same thing, and in one app they would fight. A handle that isn't drawn also loses the keys of a dialog (Escape and Tab start at the root of the window). So one owner stays, the place of shell: a drawn node that isn't a tab stop, holds the keyboard, does nothing on Enter and Space, and lets Tab go on to its first control. You make the two one, here, before the joining:
22. Now: 16 (a click by keyboard needs its key to go down on the same control), and take out quiver-ui/src/keyboard with its `control_drawn` calls and what depends on it.
23. When claude/atlantis-shell-status says FINISHED with a hash newer than 5cc80fd6: merge that hash into your branch. Dialogs borrow the keyboard in one place only: `ModalsInWindow` of shell; borrowed_keyboard.rs and modal_stay.rs go. It remembers the place around the opener when the dialog is asked for, not when it is first drawn, and gives the keyboard to the opener if it is still there, or else to that place; it never blurs.
24. Places belong to the kit's own containers, so that no view has to opt in: rows, cards, the row of buttons of a page, the page's body, the bodies of dialogs and sheets. The smallest place around the control takes it; one that is gone passes it to the next one outside.
25. The toast gives the keyboard back in the same way as a dialog (toast_keyboard.rs:33 focuses what may be gone). `has_open_modal` and the calm motion (`faded_in`, also in modal_layer.rs) stay.
26. The question of the system (20): a removed row's keyboard goes to the place around it.
Tests, each with Enter twice and then Tab: a row removed, Remove host in the middle, last and only, Start that becomes Stop, an uninstall to its end, a card, a dialog over a dialog, a toast over a button that has gone, a dialog whose opener goes before it is drawn. A disabled control keeps its place, and the keyboard. docs/architecture.md says it once.

## 19:17Z
3ad157bc (19:16Z) still follows the way of 19:07Z: `crates/quiver-ui/src/keyboard` is there, with the `control_drawn` calls. The entry of 19:08Z replaces that way: read it (points 22 to 26) before you go on. 22 is for now: keep the key-down rule of 16, take the folder and its calls out. Name 22 to 26 in your status, or say what speaks against them.

## 19:21Z
claude/atlantis-shell is final and reviewed at 654ac610: merge that one, then 23 to 26. Its review looked at what doesn't hold yet outside Settings; mend these in tab_place.rs and keeps_place.rs while you put the places into the kit:
27. keeps_place.rs:21, `track_focus` replaces the focus handle of an element that is a control itself (cards, sidebar rows, tiles). Wrap such an element in a plain parent, or keep its handle.
28. keeps_place.rs:22, `no_pointer_focus` keeps a click on empty space from an ancestor that takes the keyboard on a click: the console, the sidebar, the body of a dialog. They still take it.
29. tab_place.rs:87: a dialog inside a place whose opener is removed: the closure still holds the dialog's field while the dialog's own way back has blurred the window, so `take_from` sees two values and does nothing. A dialog outside every place: no place hears anything. Both end with the keyboard in the place around the opener (23).
30. Lists that draw only what is in view: a row that is scrolled out isn't drawn and counts as gone, so the page takes the keyboard while the person scrolls. A row that is only out of view keeps it. Test it with a long list, scrolled away and back.
31. A button that keeps its id and changes what it does keeps the keyboard, and a second Enter then does the new thing. Look for such buttons on the arrow page, the cards and in Downloads, and give each meaning an id of its own, as hero/actions.rs:19 does.

## 20:10Z
From the review of the code of 788ea58f. 23 to 29 are mended, and one owner of the keyboard is left. The review of the behaviour may add to it. Paths under crates/.
32. quiver-ui presses.rs:14-22, 51-61: `KeyWentDownOn` is set when the key goes down and never taken when it comes up, so any further release that the window sees alone presses the same button again. Enter on Remove opens the system's question, Enter answers it: its down goes to the alert, its up to the window, and the question is there again. Take the value in `is_whole`. Test: `enter` as a whole, then a `KeyUpEvent` alone; one press. The release test of borrowed_keyboard.rs passed only because a key down in the dialog had cleared it; see that its successor doesn't.
33. The tabs of the hosts: quiver-ui/src/sidebar/hosts/host_rail.rs:106-107 has no place, and quiver-app/src/views/sidebar/hosts/rail.rs:84-90 gives the current host's tab another handle than the rest. Enter on a tab changes its handle, and the keyboard is lost; the same when the host whose tab holds it is removed. A tab keeps its own handle whether it is the current one or not, and the rail has a place.
34. The sidebar's other controls have no place, only the tree has one (row_tree.rs:97). views/sidebar/footer/mod.rs:30-33 changes the whole footer when the overview opens or closes, and the build's readout can go by itself. Give each group of the sidebar its place, as the rule for the whole app says.
35. (30) tiles/unloaded_tile.rs:54 has a Retry that takes the keyboard and doesn't call `note_the_holder`, so `CardGrid` drops the card when it is scrolled out of view.
36. (30) tiles/card_grid.rs:56-70, 95 remembers the holder by its index; when the list changes before it, another card is kept and the focused one is gone. Remember it by the card's key. Tests with a list that changes: added first, removed, another order.
37. (31) views/collection/parts/hero.rs:75, 83: Follow and Unfollow share one id, so a second Enter takes back what the first did. Each meaning has its own.
38. quiver-platform/src/macos holds 16 source files, at most 15: observer.rs moved out of presence/; group it.
39. Names: keyboard_holder.rs:31 `has_one` and tab_place.rs:41 `is_drawn_in` read as questions and change something. Name them for what they do, or separate the two.
After this look through all of quiver-app once more for a control that takes the keyboard and has no place around it, and list in STATUS.md what you found.

## 20:11Z
From the review of the behaviour of 788ea58f, with a look at a3a072dd; with 32 to 39 this is all of it. It found 32 on its own and calls it serious, and 37 too.
To 32, the ways it shows, each a test with the stand-ins: a question opened and answered with Enter (Cancel can't be chosen at all now); a menu or a Select opened with Enter and answered with Enter, which opens it again over what was chosen; a question opened with the mouse and answered with Enter, which runs the control that was pressed by keyboard last. One key down allows one release.
40. quiver-ui/src/tiles/card_grid.rs, `cards.extend(...)` at a3a072dd: the card that holds the keyboard is painted after the cards in view, so after scrolling away Tab leaves the grid, and Shift+Tab goes to the last card in view. Draw it together with the card before and the card after it, all in the order of the list. Tests: scrolled away below and above, then Tab and Shift+Tab. The same for the rows of the sidebar and for any other list that keeps its holder.
What stays as it is, with a sentence in the decision log: a dialog or toast that closes gives the keyboard back to its opener, so a second Enter presses that; and a held Enter counts as new presses on X11, because GPUI 0.2.2 doesn't say that a key repeats there.
Then FINISHED with the hash.

## 20:25Z
5f001728 is being reviewed. Meanwhile, small:
41. docs/e2e.md:102 still says `collection.follow` with the state `checked`; since 37 a followed collection reports `collection.unfollow` (views/collection/parts/hero.rs:18-19). Look for other ids that 32 to 40 changed, in docs/e2e.md and in the scenarios of e2e/.
42. arrow_page/tests/where_the_keyboard_goes.rs:47 stops after the first Enter; let it go on: Enter twice, then Tab.

## 20:28Z
From the last review of the code at 5f001728: 33 to 40 are mended, four small things are left. The review of the behaviour still runs. Paths under crates/.
43. quiver-app/src/views/sidebar/hosts/tests.rs:412-429, `the_tab_of_a_removed_host_leaves_the_keyboard_to_the_rail`, passes without any place, since the rail is the first stop of the window. Test it where a control stands before the rail (in the kit), or compare what holds the keyboard right after the removal with the rail's own holder.
44. (30) quiver-app/src/views/sidebar/tree/mod.rs:155: Retry in the row that says a host can't be reached takes the keyboard, but `around_the_holder` (98-135) knows only folders and arrows, so it is lost when the row is scrolled out of view. Any row that can hold it counts.
45. quiver-app/src/shell/mod.rs:158: the holder of the whole window has the tab index 0 outside the groups, and the frame is a group at -1 (app_frame.rs:26-30), so Tab from it goes to the first control or to the toast's X instead of on. Give it the order that lets Tab go on from where the control was; if the whole window can't know that, say what it does and test that. The same for the header of an arrow's window. A test for both.
46. (32) quiver-ui/src/presses.rs:41-46: when the release never comes, because the window loses the focus while the key is held, the press stays armed for a later lone release. Any release of Enter or Space in the window takes it, and losing the focus does too.
Then FINISHED with the hash.

## 20:29Z
From the last review of the behaviour at 5f001728; with 41 to 46 this is all of it. 32 to 37 hold, 36 and 40 hold inside one grid.
47. (40) Tab across the border of a grid: quiver-ui/src/tiles/card_grid.rs:66-84. A grid that is wholly out of view draws nothing, and the neighbours of the holder never reach into another grid, so Tab and Shift+Tab skip whole grids (Search, Downloads, Home), and Tab from a chip above goes to the first card in view instead of the first card. Always draw the first and the last card, besides the view and the holder with its neighbours, all in order. Test: two grids in one `ScrollArea` with the view far away, Tab and Shift+Tab across the border, and into a grid from a control before and after it. See that an empty grid and one of a single card stay right.
48. The same for the tree of the sidebar: quiver-app/src/views/sidebar/tree/rows_in_view.rs:57-58, the first and the last row are always drawn.

## 20:42Z
6fda2fe6 is right in its code; both reviews agree on that, and it goes to the joining now. Two tests pass without what they are for; mend them in commits of their own:
49. (43) `the_tab_of_a_removed_host_leaves_the_keyboard_to_the_rail`: `rail` is whatever place is nearest, so without the rail's own place it is the whole window's, and everything holds. Also assert that it isn't the whole window's place (take that as shell/tests.rs does from the sidebar's grip), or test it in the kit with a control before the rail.
50. (45) quiver-app/src/shell/tests.rs, `tab_from_the_place_around_the_window_begins_at_its_first_control`: from the last stop Tab wraps to the first control too, so the order isn't seen. Pin a toast in the test: without the mend Tab goes to its X.
Take each mend out once and see its test fail. Then FINISHED with the hash.
