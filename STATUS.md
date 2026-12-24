WORKING 1 done 2f89d5c
2026-12-24T17:06:22Z

Question: what stands still and what goes on when the system asks for less motion.

`FlickerSpinner` (`crates/quiver-ui/src/spinners/flicker_spinner.rs`) and the bar without a number (`crates/quiver-ui/src/progress/sweep.rs`) are the only sign that work goes on. Crowbar keeps its spinner turning in that case (`Motion::essential_loop`). What I'd choose: both keep their steps, for the same reason. The blinking dots of `GlyphKind::Running` (`spinners/status_glyph.rs`) say nothing the still glyph doesn't, so they stand on their first frame.

I go on with that.
