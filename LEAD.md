## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:12Z
At 93f7d8f9 two folders hold more than 15 source files (`cargo xtask check-layout` does not count this, so it stays green):
- `crates/quiver-ui/src/tiles/`: 19 (15 before the flight; new: art_look.rs, drawn_look.rs, drawn_mark.rs, flying_art.rs).
- `crates/quiver-app/src/model/`: 16 (13 before; new: card_flight.rs, opened_card.rs, visit.rs).
Right: at most 15 in each, by grouping into folders named after what they provide (for example the flight's picture and looks under tiles/, the opened card and visit under model/).
