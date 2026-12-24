## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:12Z
At 93f7d8f9 two folders hold more than 15 source files (`cargo xtask check-layout` does not count this, so it stays green):
- `crates/quiver-ui/src/tiles/`: 19 (15 before the flight; new: art_look.rs, drawn_look.rs, drawn_mark.rs, flying_art.rs).
- `crates/quiver-app/src/model/`: 16 (13 before; new: card_flight.rs, opened_card.rs, visit.rs).
Right: at most 15 in each, by grouping into folders named after what they provide (for example the flight's picture and looks under tiles/, the opened card and visit under model/).

## 17:15Z
From the review of 094a1d5c, one thing to mend: crates/quiver-app/src/views/collection/following.rs:38-49, set_followed: three closures inside each other (app.update, spawn_action, page.update), so the body and the guard at 41-43 sit on the third level. Give the answer a function of its own, for example with the WeakEntity of the page, the FollowAsked, the answer, the model and the context; the closure of spawn_action only calls it. Two small ones along the way: follow_asked.rs gets tests of its own beside it, and starts/tests/mod.rs:114 backup() no longer notices when a custom method begins to ask for consent; one test keeps noticing it.
On the flight at 93f7d8f9: tiles/flying_art.rs changes the size of the ghost and of the letters on every frame for art without a banner, which draws large glyphs anew on the window's thread each time. Scale what is drawn once, or let the letters fade instead. And say in STATUS.md what happens with the card's badge and its progress bar during the flight: they must not jump back in at the landing.

## 17:16Z
A change to the protocol. After you wrote FINISHED or QUESTION, stay reachable: start one background command that fetches the -lead branch of this part once a minute and ends when its hash changes, or after three hours, and end your turn. When it ends with a change, read what was added to LEAD.md, set STATUS to WORKING and do it. (This loop is for the notes only; the rule against polling in tests stays.)

## 17:18Z
Your question on flying/drawn_look.rs, towards: no change halfway, that jumps. Measure first: the time one frame takes on the window's thread for the letters and the faint large ones, in a debug build, over a whole flight at 1440, on a cold glyph cache. Under 2 ms for the slowest frame: keep it, with the numbers in STATUS.md. Above it: the sizes go in steps, so that a flight draws a handful of sizes and not one each frame, with the position still moving every frame. This replaces what I wrote at 17:15Z about scaling. The point about set_followed there stays, and so do the two small ones and the question about the badge and the progress bar.
