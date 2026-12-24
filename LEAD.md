## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 16:46Z
`crates/quiver-state/src/console/frames/log_frame.rs` line 151-152, test `what_cannot_be_read_is_shown_as_it_came`: the case with a negative `seq` now only asserts `matches!(.., LogFrame::Raw(_))`. Before this change it asserted the whole value, text included, like the other cases in the table. Put it back into the table (or compare with `LogFrame::Raw(<its text>.into())`) so the text shown is still checked.

## 17:16Z
A change to the protocol. After you wrote FINISHED or QUESTION, stay reachable: start one background command that fetches the -lead branch of this part once a minute and ends when its hash changes, or after three hours, and end your turn. When it ends with a change, read what was added to LEAD.md, set STATUS to WORKING and do it. (This loop is for the notes only; the rule against polling in tests stays.)

## 17:40Z
K1 The console once stayed empty (1 of 9 end-to-end runs): the stream /v0/console/logs ended 0.4 ms after it was connected, and no new connection was seen. quiver-state/src/console/stream.rs has a wait before it connects again. Find out whether an end right after the start is treated like a lost connection, and mend it. Test: a stream that ends at once, then one that gives lines.
