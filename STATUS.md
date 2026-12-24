WORKING point 38
2026-12-24T19:38:12Z

# Open question

`crates/quiver-ui/src/console/console_panel.rs:69` and `views/console/row.rs`: since the space around the log scrolls with it, a warning or an error at the very top of the log shows small square tips outside the panel's rounded corners. GPUI clips only to straight rectangles. The spaces I see: leave it; keep the top 4 px outside the scroll again, which hides most of it; or paint the wash of a line by hand, cut to the corner. I'd leave it, because the tips are a few pixels and are gone as soon as the log is scrolled by a line.

# Where it stands

Points 1 to 37 are done at aa5fa9d5. fmt, clippy, check-layout, check-deps and check-ids are ok, 2627 tests pass, and the console's scenario passes 30 of 30 runs against a real quiver.core (078d82b).
