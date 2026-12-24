## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 16:51Z
Your question on left_on_page.rs:30: no menu, always one alert of the system. A drop is easily made by accident, so both removals are asked, the uninstall too, also for an arrow without installed extensions.
- The alert asks for the uninstall when the rule allows it, and for the removal from the library otherwise. When both are allowed, after an uninstall that failed, it asks for the uninstall; the other stays where it is offered today.
- Never two alerts for one drop: with installed extensions it is the question that exists already, which names them.
- Cancel puts the row back and changes nothing. If the arrow's state changes while the alert is open, the answer goes by the rule as it is then; when that removal isn't allowed any more, nothing happens.
- The uninstall from the arrow's own Settings stays as it is: is_needed doesn't change for the other places.
- drop_on_page_menu and what only it used go away, with their tests. The words come from the ones that exist for these two removals, no new explaining text.
Then finish the suite and say `dragging done <hash>`.

## 17:09Z
When a stage is checked or done, STATUS.md also holds the results of its checks after the blank line: for each command, how many tests passed, failed and were skipped, or its error; and what wasn't run. This goes for the stage you marked as checked already too, with your next push of the status. No need to run anything again for it.

## 17:10Z
`crates/quiver-app/src/views/sidebar/parts/drag/dropping.rs`, `follow_new_rows` (about line 168, at 943d231f): a change of host ends a drag only when the carried thing is a row of the sidebar that the new host's list doesn't hold. A row whose arrow is in both hosts' lists (Quiver and Quiver Core are on every host) stays carried, and so does a card from the page: nothing lands and no mark shows, but the drag goes on until the button is let go.
Right: a change of the shown host ends every drag, whatever is carried. The test `the_drag_ends_when_another_host_is_shown` only covers a host without the row; cover a host that holds it too, and a card.

## 17:16Z
A change to the protocol. After you wrote FINISHED or QUESTION, stay reachable: start one background command that fetches the -lead branch of this part once a minute and ends when its hash changes, or after three hours, and end your turn. When it ends with a change, read what was added to LEAD.md, set STATUS to WORKING and do it. (This loop is for the notes only; the rule against polling in tests stays.)

## 17:36Z
The 17:10Z note is wrong, nothing to change for it: `show_host` in `crates/quiver-app/src/views/sidebar/hosts/crossing.rs` calls `stop_drag` on every change of the shown host, so a card and a row on both hosts end their drag too.

## 18:18Z
From a review of b78f86a3 against the design:
1. The drop line: "after an open folder" and "after its last child" draw the same indented line (sidebar/list/marking.rs:12-18, :89-92; parts/drag/rows.rs:73). After the folder belongs at the folder's own indent, below its contents. The same for an app whose extensions are unfolded.
2. The 8 points are measured from the first move event, not from the press (drag/rows.rs:96, aiming.rs:14, held.rs:23). Measure from the mouse-down. A quick flick must never count as a click that opens the page or toggles the folder. Test both.
3. first_launch/parts/library_slot.rs:39: while a card is over the sidebar, the slot has the look of `RowLook::Nesting`.
4. A dragged folder dims its contents too, not only its header.
5. The hosts button is drawn during the first launch at 38% like the other controls, not left out.
6. A right click during a drag ends it: GPUI ends its own on any button, drag/ending.rs:29 only on the left.
7. A card that is already in the library, dropped elsewhere in the list, moves the row to where it was dropped, and the toast stays.
8. Check `is_overtaken_since` (views/starting/removing.rs:53): a row whose namespace is written with other capitals must still be found. Test it.
9. NOTICE.md for dragging/{edge_scroll,travel}.rs: both files are used here under this repository's licence, GPL-3.0, with permission of their copyright holder. Say that instead of AGPL.
Every fault that is found gets fixed, with a test, also a rare one. Nothing goes on a list of things known and left, except what the points here say to leave.

## 18:28Z
`crates/quiver-app/src/views/sidebar/parts/drag/ending.rs`, `listen_for_another_button` (c87829a3): `ended_with` is cleared only by the release of that button. When that release never arrives (let go outside the window, which your decision log says isn't told on every system), it stays set, and the release of the next ordinary click of that button is swallowed: outside macOS the menu opens on release, so the next right click opens none.
Right: a new press of that button (with no drag under way) clears `ended_with`. Test: end a drag with the right button, send no release, then right click a folder row and see its menu.

## 18:35Z
On 1245df23:
1. The hosts button in the first launch: leave it as you have it, drawn only while Remote control is on.
2. silent_keychain.rs:448 is mended on another branch; leave it.
3. A carried app dims its unfolded extensions too, like a folder its contents.
A review of 1245df23 is being read meanwhile; its points may follow. Then FINISHED with the new hash.

## 18:39Z
From the design review of 1245df23; its earlier points are fixed. Fix each, with a test.
4. views/sidebar/parts/drag/dropping.rs:129-131: a card of an extension that is already in the library calls `put_down` for any row `row_named` finds. The tree then gets a top-level node for the extension and it is drawn twice, with one element id, and saved so. Move only a row that is listed alone (`is_listed_alone`); for an extension show only the toast, and no landing line while its card is carried.
5. dropping.rs:50, :129 and :178 still use the case-sensitive `row_named`, though docs/decision-log.md:739 says a row is known when its repository is written in other capitals. The card is then added again, says "Added", and is never placed where it was dropped. Use `is_same_arrow` in all three.
6. "Each row is asked about" can lose a question: for an app with extensions the question is Quiver's own dialog under one id (views/removal/mod.rs:60), and a second one replaces the first, which is then never answered (model/modals.rs:19-20). On Windows and Linux two system alerts would show at once. Ask one after the other: the next question comes when the one before is answered. Test it with two apps that have extensions, and with one of each kind.
A rules review is still being read; its points may follow. Then FINISHED with the new hash.

## 18:40Z
From the rules review of 1245df23. Fix each, with a test where it behaves. Paths under crates/quiver-app/src/ unless they start with quiver-.
7. views/sidebar/parts/drag/aiming.rs:89-106, `aim`: with a row or card held still and the list scrolled by wheel or trackpad, the mark is made from the row places of the frame before the scroll and no further frame is asked for. The line stays on the old row while the drop reads the new places, so it lands elsewhere. Ask for one more frame when the scroll offset differs from the one the places were drawn at. Test it with a wheel event.
8. dropping.rs:147, :174-192: a place that waits for its arrow never expires. When the add failed, or the arrow was removed before it was listed, a later Get of the same arrow jumps to the old place. Drop the entry when its add can no longer arrive: on a refusal, a removal, or a newer add of the same arrow.
9. views/carried_arrow/left_on_page.rs:25: a press at the edge of a row that moved less than 8 points onto the page still asks to remove the app. The page ignores a row that was never lifted.
10. dropping.rs:66-68: the second press of a double click on a folder that moves 2 to 8 points toggles it and shows no name field. It must rename, like a still double click.
11. Depth: views/starting/adding.rs:25-28 (closure, closure, `if`) and quiver-ui/src/fields/search_input.rs:207-216 are three levels; dropping.rs:174-181 and quiver-state/src/store/arrows.rs:45-49 nest a third closure. Move the inner part into named functions.
Both reviews are now in: points 3 to 11. Then FINISHED with the new hash.

## 18:50Z
At 1ac0d210, two parts of point 8 behave but no test would fail without them:
- `crates/quiver-state/src/listeners/catalog_stream.rs:40-100`: `begin_read` and `answer_read` are only called by hand in the tests of `awaited_landings.rs`. Without `answer_read` in the stream a waiting place never expires and every test still passes. Test that a read of the library through the stream answers the read it began.
- `crates/quiver-app/src/views/starting/removing.rs:89`: nothing tests that a removal forgets the waiting place.

## 19:14Z
From one review of b86a3ee0; 3 to 11 are mended, the rules review is still being read.
12. views/sidebar/parts/drag/dropping.rs:41-52, `as_listed`: a card of an extension that isn't in the library yet, whose app is installed, shows a drop line that is then ignored: the row appears under its app, or in the app's closed fold. `stays_with_its_app` is set only when the card has a row already. No line for a card that will be listed with its app; the drop adds it, with the toast. Test it from the Extensions section of an app's page.
13. quiver-state/src/library/placement/awaited_landings.rs:47-60, `still_waits`: such an entry waits for the whole session, because the row is listed with its app and the tree holds only rows that are listed alone (library/merging.rs:37-45). If the extension is listed alone later, it jumps to the old place. Forget the entry once its row is listed with its app, with a test.
14. store/arrows_state.rs:39-43: the counters of the reads are shared by all hosts and survive a reset. After host A, B and A again within one read, `land` can run before A's list is read, finds no row and drops the place, so the arrow goes to the end. A read counts only for the host it was asked of. With a test.

## 19:16Z
The rules review of b86a3ee0 is read; with 12 to 14 this is all of it. It found 13 and 14 too.
To 14: `reset` can set `read_answered` to 0 and keep `reads_begun`, so that only a read answered since the last entry counts. To 13: end the wait when the row is found and isn't listed alone.
15. views/carried_arrow/left_on_page.rs: the turn of a removal question belongs to `LeftOnPage` alone, but `views/removal::ask` is reached from starting/removing.rs too (Settings, the list of extensions, the menus), with the same modal. A queued question then takes the place of an open one, with its button in the same spot, so a click meant for one arrow removes the other. The turn belongs to `removal::ask`, for everyone who asks. Test it with one from Settings and one that was dropped.
16. left_on_page.rs, `removal.map(|removal| ask_and_remove(..))` is a third closure inside two. Give the body a function of its own.
17. views/sidebar/parts/drag/dropping.rs, `add_card`: a card of another host than the one shown is looked up in the shown host's rows, and the toast says it is there already. When the hosts differ the drop does nothing, as before. With a test.
18. 3 has no test: a carried app, by its row and by a card, dims its unfolded extensions.
Then FINISHED with the new hash.

## 19:36Z
To the question at e71cdc1c: leave it as it is. The card of an extension isn't dragged into the library, so there is no line to show; the test that proves it stays. With that 12 is closed. Write FINISHED with the hash.

## 19:39Z
From both reviews of e71cdc1c; 13 to 18 are mended. Paths under crates/.
19. quiver-app/src/views/starting/removing.rs:66 (`Removal::asking`) looks the row up with `row_in_any_case`, and without a row nothing happens at all: no question, no removal, no message. A page opened from a card spelled `GitHub.com/Acme/X` keeps that spelling without a version, so its "Remove from library" and its uninstall do nothing for the row `github.com/acme/x@stable`. Look it up with `row_of_card`, at :218 too, and pass the row's namespace to `go`. When there is truly no row, the question is asked with what the page knows, as it was before the check. Tests: a bare name in other capitals, and an arrow without a row.
20. quiver-app/src/views/sidebar/parts/drag/tests/cards.rs:436-438 and :259-261: "no dialog yet" can be true only because the answer hasn't arrived, so both tests pass without the turn. Wait for a signal that the second question reached `removal::ask`, then assert that it isn't shown.
21. quiver-app/src/views/sidebar/parts/drag.rs:65-73 (`is_lifted`): when the shown host changes while a card is held, a row of the other host dims, though the drop does nothing. Compare the card's host with the shown one.
22. quiver-app/src/views/removal/mod.rs:73-74: the turn is free as soon as the yes is sent, and nothing says yet that the removal is under way, so a waiting question for the same arrow is asked again. `can_still_go` has to know the removals that were said yes to and have no answer from Core yet.
Then FINISHED with the hash.

## 19:48Z
19 to 22 are right at 476339eb. The two small things you left open are to be mended as well:
23. A removal is under way until its row says so: from the yes until the row uninstalls, is gone or is at rest again after a failure; a refusal by Core ends it at once. Then no question can come between Core's answer and the row's new state. A lost connection or a change of host ends it too, so that nothing stays blocked.
24. `remove_from`: a removal that needs no question looks at the same record, so a second press sends nothing.
Each with a test on signals, one of them for an answer that arrives before the row's state and one for the other order. One owner for the record. Then FINISHED with the hash.

## 19:49Z
The review of 476339eb agrees with everything. One small thing to go with 23 and 24:
25. `a_bare_name_in_other_capitals_removes_its_row` hangs instead of failing when the fix is lost. Assert that the removal is recorded for the row right after it is sent, before `core.wait_call`, in the form the record has after 23.

## 20:01Z
23 to 25 are right at cdade7e0. One gap is left in 23, in two forms, and either makes every later press on Remove do nothing until the connection changes:
26. quiver-state/src/store/removal_under_way.rs:61-63: a removal from the library that Core accepts while the row stays listed (the read after it fails, or Core keeps the row) never ends. :45-52: a failed uninstall whose `last_return` equals the one before, with `Uninstalling` never seen, never ends either. The record needs an end that always comes: after Core's answer the row is read once, and when that read ends, well or not, the record ends unless the row says that it uninstalls now. What the frames say before that may still end it earlier. `job_id` or `execution_id` tell one failure from the next where Core sends them. Tests for both forms, and for a read that fails.
A press that is left out because a removal is under way is seen by nobody, so make sure that the button shows it as well: it is disabled or busy for as long as the record stands, in the way it already is while an arrow uninstalls.
Then FINISHED with the hash.

## 20:15Z
26 is good at 75f44a7d; a last short review of it runs.
27. `silent_keychain::a_start_after_a_stop_...` fails now and then, on the base too. Find the reason: name what the test doesn't wait for, or the fault in the code if it is one, and mend it there. No wait on time, no retry, no longer limit. Show it with 200 runs side by side with the rest of its binary. `settings_dialog::...an_extension_not_made_for_the_host_is_installed_anyway` is mended on claude/atlantis-join; leave that one.
Then FINISHED with the hash.

## 20:18Z
The last review of 75f44a7d agrees. Two small things in tests, next to 27, in crates/quiver-app/src/views/starting:
28. removing/tests.rs, the end of `a_row_at_rest_again_is_asked_about_before_core_has_answered` (283-294): the last assertion can't fail, because the record ended before `released.notify_one()`, and `answered.recv()` is met by any notify of the app. Answer the open question with Go so that a second record exists, let the first answer go, and assert that the second record still stands.
29. removal_end.rs:15 with removing.rs:200: no test reaches `RemovalEnd::Dropped`. A test of `RemovalEnd::of` for its three outcomes, beside the file.
Then FINISHED with the hash.
