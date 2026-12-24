## 16:22Z
The committee has read e5ae777f. Do these before section 2, as small commits, with tests; then set STATUS `WORKING review points done <hash>` with the whole suite green: the part is taken over there. Paths are under crates/ or quiver-app/src.
Z1 quiver-ui/src/choices/nav_row.rs:20 NavRow is a new widget with a press, but not in the gallery and without a kit test: add it, test press, Enter and the selected state in quiver-ui.
Z2 quiver-platform/src/windows/task_dialog.rs:45 button_of_return decides that Return never deletes and has no test: move the decision into Question, where it runs and is tested on every system.
Z3 quiver-app/src/views/settings/core/updates.rs:44,124-145 the view decides what each StartAnswer does to UpdateCard: UpdateCard::answered(...) in quiver-state with a table test.
Z4 views/settings/general.rs:104-183 which parts can be checked and which note wins (update note, else "version ahead") belong beside UpdateRows in quiver-state.
Z5 views/sidebar/modes.rs:14 route_of and Mode::path (quiver-state/src/sidebar/nav.rs:21) both say which page a tab is: one stays, the other is derived.
Z6 general.rs: the Desktop part's update and retry are pressed in a test too, not only Core's.
Z7 settings/general.rs:127-131 a check that finds nothing new says "Quiver is up to date" as a toast, and the About rows stay label and value (the design). The line under a row stays only for a version that is available or ahead and for a failure.
Z8 settings/engine/updates.rs:131-136 "Available version" says "Up to date" before any check and after a failed one: "Unknown" until a check succeeded.
Z9 quiver-state/src/remote/add_form.rs:38 set_url keeps the code: host A's pairing code typed, Back, address changed to B, Continue, Add sends A's code to B. A changed address clears the code, in the form and in its field.
Z10 views/settings/typed_fields.rs:84 saves only on Blur or Enter, and listener and field belong to SettingsView: type a port, then leave the page by a key or the bar, and nothing is sent. Changed fields are sent when the view is released or the route leaves Settings; a value that isn't valid is dropped as it is today on Blur.
Z11 views/settings/core/calls.rs:50, quiver-state/src/settings/engine.rs:181: two saves can cross, an older reload arrives last and shows a saved value as unchanged, and the first answer puts a second unanswered field back to its old text. One patch at a time, in order, and only the newest answer is shown.
macOS: cargo check of quiver-app and quiver-platform with tests is fine on a real Mac at e5ae777f.

## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:09Z
When a stage is checked or done, STATUS.md also holds the results of its checks after the blank line: for each command, how many tests passed, failed and were skipped, or its error; and what wasn't run. This goes for the stage you marked as checked already too, with your next push of the status. No need to run anything again for it.

## 17:16Z
A change to the protocol. After you wrote FINISHED or QUESTION, stay reachable: start one background command that fetches the -lead branch of this part once a minute and ends when its hash changes, or after three hours, and end your turn. When it ends with a change, read what was added to LEAD.md, set STATUS to WORKING and do it. (This loop is for the notes only; the rule against polling in tests stays.)

## 17:39Z
Read at a388ca71. Z1 to Z6, Z8, Z9, S1, S2, S4 and S5 are settled. These are left and go before the rest of your section 2; then `review points done <hash>` again, that hash is merged.
Z7 The toast says "Quiver is up to date" when only Core was checked (quiver_updates.rs:38: a remote host, the tab Engine, Desktop busy with its update). It says that only when both parts were checked and are up to date; else it names the part that was: "Quiver Core is up to date".
Z10 The test closes the window (settings/testing.rs:163). It draws the shell, types, goes to another page with app.navigate and expects the patch.
Z11 The queue of changes belongs to CoreSettings, so it ends with the page: a change that is sent on leaving, or waits for a slow Core, crosses the first change of a page opened again, and that page reads the old value meanwhile. One owner for a host's queue that outlives the page; a page opened while a change is unanswered waits for its answer. Test: leave with an answer held back, open again, change something.
Z12 quiver-state/src/settings/engine.rs: the first comment is out of date and goes; Rejection, ConfigView and PatchResult each get a file.
Z13 silent_keychain::a_start_after_a_stop_is_not_lost_with_the_start_before_it fails in about 3 of 100 runs, also at e5ae777f. Find the cause and mend it; no longer wait, no retry.

## 18:18Z
Two things on 1240f3fb go back to how they were, because nobody asked for them: Escape that empties the search of Settings, and the changed text of the PATH line in Engine (the separator and the full stop). The toast for a change that is refused after the page was left stays.
Also: no test walks every page of Settings at 800x600; add it. row_menu.rs should check the menu's separator again. Then FINISHED with the new hash.
Every fault that is found gets fixed, with a test, also a rare one. Nothing goes on a list of things known and left, except what the points here say to leave.

## 18:32Z
The first review of 8674cd2f agrees. Two small points are left.
1. quiver-ui/src/text/cut_text.rs: CutText is a public widget and has no entry in the gallery. Add one, with a name that fits and one that is cut.
2. No test presses the new keyboard stops: a swatch (swatch_page/swatch_row.rs), a PickerButton (controls/picker_button.rs) and the knob (texture_dial/knob_keys.rs:19, Space). Add Enter and Space for each.
A second review is being read; its points may follow. Then FINISHED with the new hash.

## 18:35Z
The second review of 8674cd2f: its earlier points are fixed, three faults came with the fixes. Fix each with a test.
3. A click on the search of the sidebar makes the list below it jump by 100 px or more. fields/search_input.rs:170 with shown_in_focus.rs asks for scrolling, and the tree's `revealing` (quiver-ui/src/style/reveal.rs:30-50) takes it because `is_over` compares only left and right. A scroll area takes only what its own content asked for: set aside any earlier request before the content is laid out. The buttons above the tree have the same fault with the keyboard.
4. style/pressable.rs:52 stops tracking the focus when a button is disabled: Enter on "More presets" up to the last page greys it, and the next Tab starts at the top of the window. The same for "Previous presets" and for adding or removing a dot at its limit (theme_field/color_action.rs:45). The place in the Tab order must not be lost. Test it by pressing a button until it disables.
5. style/reveal.rs:6: a click on a field within 40 px of an edge scrolls the page under the pointer. A field comes into view when the keyboard brought the focus, or when it is really cut.

## 18:47Z
At 7500bab1: crates/quiver-ui/tests/behaviour/fields_in_view.rs now declares two types, `Host` and `NearTheEdge`. A file holds one type, test files too. Give the new one, with its test and helpers, a file of its own named after what it is. Then FINISHED with the new hash.

## 18:50Z
The rules review agrees with 7500bab1. Two small points are left.
6. quiver-ui/src/style/tab_place.rs:19-41, `KeepsPlace`: when the inner place was registered before the outer one and the whole row goes while a control in it has the keyboard, the row that is gone takes the focus, the page does nothing, and Tab starts at the top. A place that is no longer drawn takes nothing. Test the removal of the whole row in both orders of registration.
7. quiver-ui/src/lib.rs:97: a stray blank line splits the `pub use style::...` block.
The design review is still being read; its points may follow. Then FINISHED with the new hash.

## 18:50Z
The design review agrees with 7500bab1 too. Two small points are left.
8. style/tab_place/keeps_place.rs:18: Enter on a setting's reset takes the button away, and the row takes the keyboard but draws no ring. Move the keyboard to the row's own control instead, so that a ring shows. Where a removed Remote row leaves the keyboard is done on claude/atlantis-motion (next row, the one before, or Add): leave that case to it, and make sure that `KeepsPlace` doesn't take the keyboard back from a place that was named.
9. fields/shown_in_focus.rs:17: the measured box leaves out the border of one pixel, so a click exactly on it near an edge still moves the page. Measure with the border.
Both reviews are now in: points 6 to 9 and the split of fields_in_view.rs. Then FINISHED with the new hash.

## 18:51Z
2ff190bf is marked FINISHED, but points 6 to 9 (both 18:50 entries above) are not in it. Set STATUS to WORKING, do them, then FINISHED with the new hash.

## 18:59Z
From a last look at a8e2fcf3; points 6 to 9 are fixed, one fault came with them.
10. quiver-ui/src/style/tab_place.rs:44-61, `take_from`, with views/settings/engine/updates.rs:125-128 and general.rs `part_row`: Enter on Retry takes the button away while the other control of the row is disabled. The row is still drawn but has no stop, so the page takes the keyboard and scrolls to its top; on General the Language select gets it, and the next Enter opens its menu. A row that is still drawn keeps the place: a disabled control of it holds the keyboard, as in point 4, and Tab goes on from there. Test a row whose only control left is disabled.
11. tab_place.rs:18: a control that goes while Quiver's window is in the background loses the place, because GPUI tells no focus-out then. Look for a lost place when the window becomes active again. Test it with a window that isn't active.
Then FINISHED with the new hash.

## 19:06Z
On 5cc80fd6; 10 and 11 are mended.
12. A double Enter on Retry starts an update: a failed check keeps `available`, so when Retry goes, `pass_on` (quiver-ui/src/style/tab_place.rs:110-119) gives the keyboard to Update, and the second Enter presses it. Space does the same. In general, a control that goes never hands the keyboard by itself to one that does something on Enter. What takes it is a disabled control of the same row, or else the row itself, where Enter and Space do nothing and Tab goes on to the row's first control. This holds for a reset too, where a second Enter could turn the switch back, and it replaces what point 8 said on this. Tests: a failed check with a newer version known, Enter twice; a reset, Enter twice; in Engine and in General.
13. tab_place.rs:47-64: two controls that go one after the other while the window is in the background: the second one isn't noticed, and Tab starts at the top. Keep the memory until the window is active again.
Put both in the decision log. Then FINISHED with the new hash.

## 19:08Z
To 12, simpler and stricter: when a control goes, the row itself always holds the keyboard, also when a disabled control is left in it, since that one could become enabled under the person's finger. So `focus_next` in `pass_on` goes, and `HeldPlace` with it if nothing else needs it. A control that is only disabled keeps the keyboard, as now.
claude/atlantis-motion merges your final hash and uses tab_place.rs for the whole app, so keep it free of anything that only Settings knows.

## 19:43Z
On 654ac610, found by an end-to-end scenario against a Core that has the queue of downloads.
14. Settings doesn't say why an update of Core was refused. With a wrong checksum Core lets the job fail before any run, and quiver-state/src/settings/quiver_update knows only `update_error` and `failed_run`, so nothing is shown and Update is simply offered again. The reason of the failed job belongs to `UpdateFacts` too, read from the same place the page of an arrow reads it, with the same words. The order: the answer to the request, then the job of this row, then the last run. It goes when a new update begins, when one succeeds, and with a change of host, and an older failure doesn't come back after a restart of Quiver when the row was updated since. A job that a person cancelled is no failure.
Tests for each of these, and for a job of another arrow. Then FINISHED with the new hash; claude/atlantis-motion merges 654ac610 now and takes this one after it.

## 19:54Z
14 is right at 67915997. One more, found by reading:
15. quiver-app/src/views/settings/core/updates.rs, `send_update`: the older failure is closed before Core has answered. When Core asks for the person's consent and they say no, or the request can't be sent, no update has begun, but the reason is gone from Settings and from the arrow's page. Close it when Core has taken the update; until then it may be hidden while the request is under way, and comes back when nothing begins. Tests: consent refused, a request that can't be sent, an update that was taken. Does the arrow's page do the same with its own Update and Install? If it does, mend it there in the same way, unless claude/atlantis-page owns the lines; then only name them in STATUS.md.
Then FINISHED with the hash.

## 19:57Z
From the review of 67915997; with 15 this is all of it. Paths under crates/.
16. On a rolling tag nothing is said at all, and that is the channel most used here. quiver-state/src/settings/quiver_update/last_job.rs, `failure_at`, with `is_same_release` in mod.rs: for `nightly-latest` the installed version and the job's `target_ref` have the same name, so the failure counts as reached and is dropped, and the last run isn't told either. Two names without a digit (`main`, `stable`) count as the same release too. Whether the row was updated since is decided by time or by commit, the job's `finished_at` against the row's `installed_at`, or the commits when both have one; names decide only for releases with numbers. Test `nightly-latest` against `nightly-latest`, and `main` against `stable`.
17. The same root, older than this change: `available_version` uses `is_same_release`, so a check on `nightly-latest` that finds a newer commit says up to date. Mend it with 16, and look whether the message for "nothing new" follows it.
18. quiver-app/src/views/settings/core/failed_jobs.rs, `forget_failed_job`: `take` turns `NothingToTell` into `Unknown`, so pressing Update can bring an older run's reason back under the new update. Change it only when it is `Failed`, to `NothingToTell`. The test for this needs a failed last run.
19. `LastJob::of` adds the card's last run to a `step_failed` job without knowing that it is the job's. Core sends `job_id` in `last_return` now (cd8b4ce8 of claude/atlantis-downloads); claude/atlantis-page takes the run with it in arrow_details/run_failure.rs, `run_that_broke`. Take those files over from there, unchanged, so that one owner is left after the merge, and read the run anew when the job fails.
20. When the row's newest job is a failed switch or install, Settings shows the last run, which can be an older update's or the switch's own step. Say nothing there then: that failure belongs to the page.
21. `order_of`: `v2.0.1+3` is read as less than `v2.0.0`. What follows a `+` doesn't count in the order.
22. An update that was asked for and made no job leaves the older failure as the newest job, so its reason is back after a restart of Quiver. That stays, since no update happened; the decision log says it that way, and says when the last run counts as the code does after 20.
23. `UpdateCard::newest_job` gives a `LastJob`, and `Unknown` stands for something that is known: names that say what they are.
The scenario of the refused checksum in claude/atlantis-e2e is what found 14; its steps are a good test for the state here. Then FINISHED with the hash.

## 20:04Z
To 19: claude/atlantis-page is at 14b0c187 now, and the files for a job's reason moved a little (arrow_details/run_failure.rs, arrow_details/job_failure/). Take them from there, unchanged.

## 20:18Z
From the review of adedb61f. 15, 16, 18, 20 to 23 hold; what is left is all about when what the card knows was read, and what ends a reason. Before you mend them one by one, look whether one place can hold it: what was read of the row with the number of the read, and one function that says from that, the queue and the last request what the card shows. Paths under crates/.
24. quiver-state/src/settings/quiver_update/update_card.rs `show` with quiver-app/src/views/settings/core/updates.rs `read_detail`: a detail that couldn't be read is never read again. `last_run_for` is set before the answer, and a rolling tag has the same state and version before and after an update, so after Core's restart the old commit stays and a build that is installed is offered again. A failed read isn't remembered, and it is read again when the connection is back. Test: a detail that fails, then Core back.
25. failed_update.rs `is_over`, `!row.is_behind`: Core also has nothing left to offer when the update can't be done, because the release has no manifest or was withdrawn; the job is failed, `available` is empty, and the reason is never shown. That nothing is offered means "updated since" only when the installed commit changed after the job, or `installed_at` is later than its end. Test: a failed job, `available: null`, the same commit.
26. update_card.rs `update_error`, `check_error`, and mod.rs `problem`: an earlier refusal or check error stays, with its Retry, under a later update that worked or failed from somewhere else, and hides that job's reason. Both go when a newer job of the row appears, when the row is updating, or when its version or commit changes.
27. (18) With no job of the row and a failed last run, that run's reason shows under the new update between `Sent` and the first word of the queue. It goes once the request was taken.
28. A failure the person closed comes back when finished jobs are cleared from the queue, told from the last run. Closed stays closed for that run.
29. release.rs `is_same_as`: when both commits are known they decide, for a tag with a number too, since a tag can be moved. The same in `is_over`: a target without a commit is reached only by 25's evidence.
30. `card.available` stays after an update that worked, so a rolling tag shows "Ahead" until the next check when the job installed a newer build than the check had found. It goes with the change of the commit.
31. After a check that finds nothing the row is read again, so that "up to date" never stands above an old failure.
32. `read_detail`: two reads can answer out of order, and the older one puts the old state back. Only the answer of the newest read counts.
33. failed_jobs.rs `read_job_of` clones the whole list of arrows for each part at each message of the downloads. It looks up the one row.
34. STATUS.md says that a failed dependency is named without its reason on this branch until quiver-state/src/listeners/last_returns.rs comes with the join.
Each with a test that fails without it. Then FINISHED with the hash.

## 21:01Z
From the review of 726f6419: 24 to 34 do what was asked, and these rare ones are left. Paths under crates/quiver-state/src/settings/quiver_update/ unless they say more.
35. update_card.rs, `hear`: when the newest job of the row leaves the queue, the older one that surfaces counts as newer, clears a refusal that stands and drops the answer on its way. A job is newer only when its parsed `queued_at` is above the highest one heard so far, and that mark never goes down, also when the queue empties. `failed_job` orders by the same parsed time, not by text ("…00Z" against "…00.5Z"). Give the app tests' `queue_of` real times. Test: jobs 1 and 2 heard, an error set, then only job 1.
36. row_reads.rs, `expect_the_run_of`: a newer job never ends an older run, so after "clear finished" the reason of an older run comes back when the newer job, started elsewhere, failed before it made a run. A last run that isn't the newer job's is over.
37. update_card.rs, `answered`, with `was_unread_at_click` and `end_run`: on a Core without a queue, a failure that comes before the first read of the row is marked as over and never shown. End it only when the run began before the click; when nothing can tell, show it.
38. `answered`: `has_job_since_click => None` drops every error. Only an answer that was lost, without a status, is dropped; a refusal with its reason stays.
39. `show` knows its reads by state and version without the namespace: when another row of the part is shown, the card begins anew.
40. A read that always fails is asked again at every change of the list, with a line in the log each time. It is asked again when Core is back and when the row itself changes, not for others.
41. The test for 24 (quiver-app/src/views/settings/core/failed_jobs.rs, `a_row_that_could_not_be_read_is_read_once_core_is_back`) hangs without its mend. Assert that a read was asked before waiting for its answer (`begin` before, `is_newest` after).
What a row that was replaced by hand needs comes from Core: an adoption that records another version stamps `installed_at`, which you compare already.
Then the full checks and FINISHED with the hash.

## 21:31Z
0be02c42 is agreed and goes to the joining. Four rare ones came out of its last reading; mend them on top, in small commits. Paths under crates/quiver-state/src/settings/quiver_update/.
42. update_card.rs, `hear` and `is_an_older_one`: the mark trusts Core's clock. When that is set back while Settings is open, or a later-queued job leaves before an earlier one fails, a failed update shows nothing. Do without the clock: a job is newer when its id wasn't heard before. At the first hearing all are heard at once, and only there the parsed time says which is the newest. The mark goes then, if nothing else needs it. The tests of 35 stay true as they are, one is added with a clock that goes back, one with two jobs of a row.
43. row_reads/click.rs, `is_after`: a read that was asked before the click can be answered after the new update has failed already, on a Core without a queue, and that run is then marked as over. Such a read tells nothing about age: show it.
44. row_reads.rs, `end_runs_but_that_of` at the first hearing: `read_parts` asks for the row before `read_jobs` hears the queue, so the order says nothing. A queue kept from a Core that has none any more must not count at all: say in a test that the store drops it, or mend that.
45. update_card.rs, `show`: a fresh card forgets that an update was sent, so A, B, A while the answer is on its way offers Update a second time. What is on its way is kept by row.
Then the full checks and FINISHED with the hash.

## 21:58Z
42 to 45 are right. What 45 changed for a row that isn't shown is not, and 39 brought the same with Core there:
46. A yes for a row that isn't shown any more, refused or with Core away, throws the person from Settings onto the arrow's page: `hand_over`, `send_update`, `tell`, `starting::finish`, `show_failure`, and `asked_from.rs` opens the page. (a) In `hand_over`'s `on_yes`, when the row isn't shown and Core is away: `starting::start(&app, allowed, cx)`, which says so in a toast and sends nothing, and no card is left waiting. (b) In `tell`, when the row isn't shown and Settings is still there: a source that opens no page (`AskedFrom::Modal(CONSENT_MODAL)` is closed by then), so that a failure is a toast. Tests on a page of Settings for both: the page stays, and there is a toast.
47. One owner for which job of a row is the newest: `heard_jobs.rs` goes by hearing, `host_downloads.rs` `latest_job`, which the arrow's page asks, by `queued_at`, so after a clock set back the two name different jobs; and `newest_job.rs` `of` repeats the filter of `failed_job`. The order of hearing belongs to the downloads of the host, and both ask there. docs/decision-log.md:777 is true again then.
Then the full checks and FINISHED with the hash.

## 22:14Z
48. When is an update there (crates/quiver-state/src/settings/quiver_update/release.rs, `is_same_as`)? Core's rule holds (versioning/internal/drift/drift.go: the same only when name and commit are the same). Two releases made from one commit are two releases, and today Settings says "Up to date" while Core offers the second. So: two numbers that differ are two releases, whatever the commits say; with the same number, or where one has none (a rolling tag), the commits decide if both are known; without them the number. Test each: two numbers on one commit, one number on two commits, a rolling tag on the installed commit and on a newer one, and a missing commit.
49. Settings > Engine at a width of 1200: the description of PATH runs under the "Set up PATH" button. The words break before the button, as in the other rows; look whether any other row with a button does the same, and test it by the bounds of both.
50. `settings_dialog::tests::every_section_is_reached_with_the_keyboard` stood still once in five runs of the workspace with every thread idle; the end-to-end session's guess is `turn_to` (settings_dialog/testing.rs:22), which waits for `usage` without an end. Find what it can miss, and if the app can miss it too, mend the app.
46 to 50 in one hash, then the full checks and FINISHED.
