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
