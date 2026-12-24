## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 16:46Z
`crates/quiver-state/src/console/frames/log_frame.rs` line 151-152, test `what_cannot_be_read_is_shown_as_it_came`: the case with a negative `seq` now only asserts `matches!(.., LogFrame::Raw(_))`. Before this change it asserted the whole value, text included, like the other cases in the table. Put it back into the table (or compare with `LogFrame::Raw(<its text>.into())`) so the text shown is still checked.

## 17:16Z
A change to the protocol. After you wrote FINISHED or QUESTION, stay reachable: start one background command that fetches the -lead branch of this part once a minute and ends when its hash changes, or after three hours, and end your turn. When it ends with a change, read what was added to LEAD.md, set STATUS to WORKING and do it. (This loop is for the notes only; the rule against polling in tests stays.)

## 17:40Z
K1 The console once stayed empty (1 of 9 end-to-end runs): the stream /v0/console/logs ended 0.4 ms after it was connected, and no new connection was seen. quiver-state/src/console/stream.rs has a wait before it connects again. Find out whether an end right after the start is treated like a lost connection, and mend it. Test: a stream that ends at once, then one that gives lines.

## 18:21Z
From a review of the design and behaviour of 675be515. The look fits closely; these are the faults. Every one gets fixed, with a test where it behaves.
1. A record opened near the foot shows its JSON out of sight (views/console/row.rs:106, log_list.rs:60, :89): scroll the opened record into view when the foot cuts it.
2. A typed line stays in the prompt when the host changes (views/console/mod.rs:142, console/state.rs:84), so Enter runs a line meant for one Core on another. Empty the field with the draft.
3. docs/console-spec.md, section 3 (lines 28-57) describes code that is gone, and line 23 says a refused command has the panel's message, which it doesn't. Describe what is there.
4. i18n/en/arrow_page/console.rs:26, "Update quiver.core to use it." instructs. Text names things only.
5. A click in the console counts as a click on the page (shell/frame.rs:54) and closes the host overview or a peeking sidebar. Stop it at the console.
6. The 4 px padding of the log is outside the scroll (views/console/row.rs:40). It scrolls with the lines.
7. A command that was cancelled before it started (views/console/effects/running.rs:35) has no test.
8. "Reconnecting…" is also shown, right of the prompt, when the whole connection to Core is lost (console/controller.rs:34).
9. A frame that can't be read can show twice after a reconnect (console/state.rs:154). No line shows twice.
10. `model::hosts::tests::the_last_host_that_was_chosen_wins` fails now and then: find the cause.
11. Look at the console on the screen, at 1440 and 800, light and dark, with a long line, an error and an opened JSON, and say in STATUS.md what you saw. Run the end-to-end scenario you wrote.
A second review, on the rules, is still being read; its points may follow.
