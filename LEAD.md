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
