WORKING dragging, the whole suite runs
2026-12-24T16:50:04Z

Open question, dragging is built so that either answer is a small change:

`crates/quiver-app/src/views/carried_arrow/left_on_page.rs:30`. A row left on the page opens the system's menu with the
arrow's name and what `drop_on_page_menu` returns, and the pick goes through `starting::remove_from`. So "Remove from
Library" is then asked in the system's alert. "Uninstall…" of an arrow without installed extensions isn't asked again,
because `RemovalQuestion::is_needed` says so for every uninstall today (Settings of the arrow does the same).
The other way: no menu, and always one alert. I chose the menu because the rule can allow two removals at once, after an
uninstall that failed, and an alert has one yes. With an alert only, I'd ask for the uninstall in that case.
Is the menu right, and should an uninstall from it be asked in the alert too?
