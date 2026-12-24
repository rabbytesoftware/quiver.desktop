FINISHED 675be51531728ea8a87b53be80f14cd306cb137e
2026-12-24T17:45:21Z

## K1

An end right after the start is treated like a lost connection. The empty console had another cause, fixed in 2628ae8b: `WsManager::subscribe` started the task that opens the stream before it added the listener. When the task was first it found nobody, dropped the stream it had just connected and ended for good. That fits a stream ending 0.4 ms after it connected with no new one, but I haven't seen the log of that run. The fix is in `quiver-state/src/transport/ws_manager.rs`, so every stream has it. New test: `a_stream_that_ends_at_once_is_followed_by_one_that_gives_lines`. 100 of 100 runs pass with the fix, 9 of 60 hang without it.

## Commits on top of 4ca9d76a

d1092f5e, 0b2cd6f2, 29b4c947, 2537c439, 3436c636, 2628ae8b, c7e872fc, 494eb97c, a96b4390, 9dc64396, 675be515

## Bugs found and fixed

- The race above.
- A command cancelled before the connection was resolved still ran. No test holds this one.
- A source longer than its column made its line three rows high.
- A far turn of the wheel could count as being at the end.
- The time was painted see-through. The prompt was 14 px, 10 px too far right and off the middle of its row.
- A lost stream was kept, and the next one could join it and get no replay.
- Closing the console now gives the keyboard back to what had it.

## Checks on the last commit

- `cargo fmt --all --check`, `cargo xtask check-layout`, `check-deps`, `check-ids`: ok
- `cargo clippy --workspace --all-targets -- -D warnings`: ok
- `cargo test --workspace --no-fail-fast` under xvfb: 2570 passed, 0 failed, 2 ignored

## Not done, not certain

- The end-to-end scenario compiles and `check-ids` accepts it. It has not run: there is no quiver.core here.
- `model::hosts::tests::the_last_host_that_was_chosen_wins` failed once in a whole run and in 1 of 600 runs under load. Its file is the same as on 22f55a91.
- "Reconnecting…" comes a second or more after a loss, because the stream manager tells it only after its own next try. When the whole connection is lost the stream stops and the word isn't shown.
- A frame that can't be read has no number, so it could show twice after a reconnect.
- The banner on Home at 1440 px paints its description over a title of two rows. Not touched.

## Chosen

- A command has `you` as its source; it is no record. As it was on the branch.
- A source that is too long ends in "…".
- Opening a record keeps the place in the log. A Core that restarted starts it again at the newest line.
- Frames of the log are read off the window's thread.
