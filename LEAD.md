## 16:19Z
Two more points, seen in pictures of 42ba5067 (an arrow's Settings, Variables, 1440 and 800 wide, light and dark):
P12 The number field (MAX_PLAYERS, right-aligned) shows ":0" instead of "20": the first digit is cut on the left though the field has room. Find the cause in the kit's text field (its width, its own scroll offset or the clip around the text) and mend it there, for every right-aligned field, also while typing and with the caret at either end. A test with the bounds of the drawn text.
P13 The line "Used from the next start" stands closer to the first row than the rows stand to each other: the first row keeps the ordinary distance.
Both belong in the pictures you look at in the end.

## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:09Z
When a stage is checked or done, STATUS.md also holds the results of its checks after the blank line: for each command, how many tests passed, failed and were skipped, or its error; and what wasn't run. This goes for the stage you marked as checked already too, with your next push of the status. No need to run anything again for it.

## 17:11Z
Two more points, found by the end-to-end tests:
P14 A failed run says only "run: process exited with non-zero code: 7", which helps nobody. Core sends the last lines the program printed on the failed step (`output`, read into StepProgress.output and used nowhere). quiver-state/src/arrow_details/run_failure.rs: the reason is the last line of `output` that isn't empty, without control and colour codes, and the step's `error` when there is none. The notice stays one line and is cut short as today. The Downloads page gives the same reason for the same failure, from the same function. Tests: output with colours, only empty lines, no output, a carriage return that rewrites its line.
P15 An installed arrow that runs and has an update offers no Update anywhere (settings_dialog/update_status.rs: can_update is true only when the main button is Update). The button Update in the arrow's Settings is there whenever an update is there and Core would accept it now: also while the arrow runs. Not while a job of this arrow waits or runs, and not while a method runs. The banner stays as it is: Stop is its one main button. The decision belongs in quiver-state, with a table test of every state. Say in STATUS.md which id the button reports, the end-to-end tests ask for it.

## 17:39Z
Q5 A name on a banner still breaks one word per line at 22f55a91 ("E2E Needs Tool", "E2E Broken": the arrow's own page, window 1200x775). Likely, not proven: quiver-ui/src/tiles/large/large_card.rs, title(): a child with min_w_0 and without flex_1; text/wrapped_text.rs, offered(), answers MinContent with the longest word. A name breaks only when the line is full, at every width; test it in the banner's own layout, with those two names, at 800, 1200 and 1440.

## 18:23Z
Both questions on 9281bf75 are answered, and three points stay. Every fault gets fixed, with a test.
1. settings_section.rs:64: yes, an arrow that was installed as a dependency shows the section Version when it has an update.
2. notice/of_job.rs:28: yes, when there is a reason of the program itself, leave Core's sentence out, so the reason fits at 800.
3. The test of the settings dialog that hangs now and then (2 of 150 runs, also on ae922335; seen once: a_draft_stays_behind_when_another_version_is_shown): find the cause. If the app can hang the same way, it is the app that gets mended.
4. The notice on the page takes one line, not two rows, at 800 and 1440.
5. A failed job whose arrow has no row in the library shows the program's own reason on Downloads too, when Core gave one.
A review of 9281bf75 is being read meanwhile; its points may follow.

## 18:26Z
The first review of 9281bf75 agrees and found two rare faults. Fix both with a test.
6. settings_dialog/mod.rs:155, follow_the_arrow: when the arrow is removed elsewhere, Settings closes but the question about removing it (the app's dialog and the system's alert) stays open, and a yes then fails without a word. Close the question with Settings.
7. quiver-state/listeners/last_returns.rs:77 marks a namespace as asked also when the read failed, so the reason is missing until the connection is made anew. Mark it only when it was read, and try again with the next change of jobs or rows.

## 18:26Z
The second review of 9281bf75. Every one gets fixed, with a test.
8. First: the page stays on an arrow that left the library. Starts::leave (arrow_details/invoke/starts.rs:167) sends the DELETE and invalidates nothing, `on_removed` (listeners/catalog_stream.rs) only tells the keeper, and the reader reads again only for another host, identity or epoch. So after Remove from Library the page offers Remove again, and with Settings open a Save after the removal writes values nothing prunes. Invalidate the detail on `removed` and after a `leave` that succeeded. Drive the test by the frame of the stream, not by hand; an_arrow_that_vanished_… misses this because it invalidates by hand.
9. What a program printed reaches the log: reason_of (run_failure.rs) gives its last line, a Restart whose stop fails puts it in Error::NotStopped, and show_failure (views/starting/answers.rs) logs the whole failure. A script may print a secret. Log the arrow and the kind of failure, never the text, here and wherever else the reason of a run is logged.
10. To point 7: Downloads has to show the reason then too.
11. store/arrows_state.rs, add_last_return fills only an empty one: after a reconnect an older run's line is given as the reason of a job that failed meanwhile. The reason must belong to that job's run.
12. downloads/host_downloads.rs, was_the_last_to_run compares times as text. Core drops trailing zeros and writes an offset: parse both first.
13. variables/saving.rs:65 takes the `writing` lock on the window's thread, and that lock is held while the file is written. The window's thread never waits for a file.

## 18:49Z
`crates/quiver-platform/src/settings.rs:36-37`: the doc comment on `SettingsStore::open` is still there although 471d75ad changed that function (it now sets `writing`). The comment should go; if the reason it gives is still needed, it belongs in `docs/decision-log.md`.

## 18:59Z
On 73618b74; two reviews of it are being read now, their points may follow.
14. tiles/large/banner_notice.rs: with a long name the reason is cut. Leave out the name, which the page shows anyway, and keep the verb: "Couldn't install: <reason>". The whole line stays in the tooltip.
Point 6 (a question that outlives Settings) is finished when claude/atlantis-windows is merged, which gives a question an end; the hanging tests in others' files are mended on claude/atlantis-join. Leave both.

## 19:04Z
From one review of 73618b74; 8 to 13 are fixed. The other review is still being read.
15. views/arrow_page/settings_dialog/mod.rs:163 closes Settings only when the arrow has no detail, but Core answers 200 for an arrow that isn't in the library (`detail.go`, `preview`: state `absent`, `user_installed` false). So after a removal elsewhere Settings and its question stay open, and a Save then writes values for an arrow that is gone. Close Settings, withdraw the question and refuse the Save when the arrow's row leaves the library; an arrow that stays as a dependency keeps its row and its Settings. leaving_tests.rs:63 passes only because it answers 404: let it answer what Core answers, and keep a test for the 404.
16. A question of Remove or Uninstall asked from the page or a menu also stays when the arrow leaves elsewhere. End it in the same way.
17. 4310b045 left lines that still print an error of an answer as it is: views/menus/arrow_asked.rs:114, views/search/reading.rs:93, views/sidebar/search/mod.rs:174, reading/slow_parts.rs:18, invoke/checks.rs:79, listeners/followed_downloads.rs:25. claude/atlantis-motion (282957e6) already has `Error::without_what_core_said` in the client: use the same name and way here, so that one is left after the joining.
18. A read of the reason that always fails is tried again on every change of any row. Try again only when this job or this arrow's own row changes.

## 19:04Z
The second review of 73618b74 is read; this is all of it. It found 15 too, and adds:
19. To 15: a yes to a question that is still open for an arrow that has left says "it is installed or being installed" (quiver-state/src/arrow_details/invoke/leaving.rs:34-37, `StillInstalled`), which is false. An arrow that is no longer in the library is no failure of the removal: end quietly.
20. To 15: `render` in settings_dialog/mod.rs returns a `Dialog` that was never opened when no section is left, while the modal still counts as open. That state may not exist: without a section Settings closes.
21. quiver-state/src/listeners/last_returns.rs, `follow()`: loop, for, if is a third level that isn't a guard. Give the `for` a method of its own.
Then FINISHED with the new hash.

## 19:21Z
From one review of 3e382953, which agrees with 14 to 21; the other is still being read. Three rare faults are left around 15 and 16:
22. quiver-state/src/arrow_details/reading/identity.rs:48, `is_out_of_the_library` counts only `Ready`. After a failed read the status stays `Error` while the rows are kept and `removed` still takes rows away, so a removal elsewhere isn't noticed and a Save is accepted. Every status but `Loading` counts as known.
23. views/starting/removing.rs, `withdraw_when_it_leaves` gives up for good when the library hasn't been read yet, so a question asked that early stays. Keep watching, remember that the arrow was there once it shows up, and end the question when it goes. `VariablesSection` has the same gap: `was_in_library` is set only when the shown arrow or its saved values change, not when the rows do (variables/mod.rs, `read_again`). One owner for this memory, for all three.
24. A dependency that was installed in this session has a row only from a live frame. Any later read of the library asks for `user_installed=true`, and `apply_seed` takes the row away, so Settings closes, typed values go and its question ends, though it is still installed. It hasn't left while its detail says that it is installed. Test it with a reconnect.

## 19:21Z
The second review of 3e382953 agrees too, found 22 as well, and adds one; this is all.
25. quiver-state/src/listeners/last_returns.rs:36-50: a read of the reason that failed because Core was away for a moment isn't tried again after the connection is back when the job and the row come back unchanged, so the program's own reason stays missing. Forget the failed ones on a reconnect. With a test.
Then FINISHED with the new hash.

## 19:35Z
26. The owner said yes to one addition in Core: `last_return` carries `job_id` when its run belongs to a job (left out otherwise). It comes on claude/atlantis-downloads of quiver.core. Read it, and take a program's own reason for a failed job only from the run with that job's id, also when Quiver was opened after the failure or another run ended since; if the id is another one or missing, show Core's sentence, as for a job without a reason. The read that is kept under the job's id stays as it is otherwise. Tests: the same id, another id, no id.

## 19:36Z
On 0fde7a41: `crates/quiver-app/src/views/arrow_page/settings_dialog/variables/saving.rs:79` puts the error of reading the arrow (`starts.has_left`) into `SavedChanges::refused`, which keeps `why.to_string()`, and `saving.rs:39` logs that reason as it is. So a line of the log again repeats what Core said, against point 17. The dialog may show it; the log should get `without_what_core_said()` or no reason from Core.

## 19:44Z
3c6f2e7d is right, thank you; it is being joined now. Three of the things you left open are to be mended as well, on top of it:
27. After a reset, a failed read and then live frames, a removal isn't noticed until the library is read once. The first read that works, or the first frame that names the arrow, makes its row known; from then on its going counts.
28. A row that comes from a frame without a state shows as not installed, and Settings closes when a read drops the row just then. "Not told yet" is not "absent": it neither closes Settings nor offers an install until a state is there.
29. A failed switch to another version should say its own reason too. Look at claude/atlantis-switch of quiver.core, a9381073 or newer: which row carries the run after a failed switch, and with `job_id` since cd8b4ce8. Take the run with the job's id from the row that has it, the one that is left or the one that is entered. If Core doesn't tell enough for that, write in STATUS.md exactly what is missing, and leave it there.
Each with a test, then FINISHED with the new hash.

## 19:56Z
aec00fc5 is right and is being joined. What 29 needs from Core is asked for there: such a job ends with the code `dependency_failed` and the dependency in `detail.namespaces`, as docs/spec/http-api.md of quiver.core promises.
30. Nothing in quiver-state reads that code, so a person sees "a dependency could not be installed" and not which one. Where the reason of a failed job is made, for the page, the downloads and Settings alike: with `dependency_failed` the text names the dependency, by its name as the library shows it, else by its namespace, and when that arrow's row still has the run with this job's id, its reason stands there as well. Without a name in the answer Core's sentence stays. Tests: with the row, without it, more than one name, no detail.
Then FINISHED with the hash.
