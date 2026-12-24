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
