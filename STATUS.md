FINISHED 86d32c5d24e594ec421c17ab0700208dfd1367b1
2026-12-24T19:05:07Z

# Report

The 25 points and the note of 18:54Z are done, except 5, which is no fault. This replaces the report on 675be515.

## The points

1. An opened record scrolls into view when the foot or the head cuts it. One taller than the log is shown from its first line.
2. The prompt is emptied when the host changes.
3. Section 3 of `docs/console-spec.md` is written anew from the code, and so is the part on a core without a console.
4. The text is "This daemon has no console." One key instead of two.
5. **I could not reproduce it.** The panel has `occlude()`, and GPUI's hit test stops there, so `page_touched` never hears a press in the console. The layout is as it was. Two tests hold it, for the peeking sidebar and for the hosts.
6. The 4 px scroll with the first and the last line.
7. `tests/cancelling.rs`, with a real socket. It fails in 39 of 40 runs on the old code, so it is not certain to catch it.
8. "Reconnecting…" stands there as soon as a core that was there is lost, and not for a host that was never reached.
9. `raw_lines.rs` remembers unreadable frames since the cursor and leaves them out of a replay.
10. The cause was in the app: each switch ran in a task of its own, so an older choice could be asked last and win. Hosts are now asked in the order they were chosen. 2000 of 2000 runs under load pass.
11. Seen at 1440 and 800, light and dark, before the merge: columns line up, long lines wrap in the message column, the error, its opened JSON and a command without a core read well. At 800 the opened JSON is taller than the log and has to be scrolled.
12. One lock for channels and listeners. Callbacks are dropped after it is free. A late frame of an old channel never reaches a new one.
13. A channel is made with its first listener, so there is none without.
14. A failed read of the versions or the commands is logged, told once and tried again after 1 s doubling to 30 s.
15. The gallery has a page "console". I have not looked at it on the screen.
16. The two tests wait for the stream to be dropped. One advances tokio's paused clock.
17. The console opens its log itself and alone opens it again. `AppServices.ws` had no other reader and is gone.
18. Versions and commands are read again when the core comes back, when it says it started again and when the console opens.
19. A recalled command that was changed is a draft.
20. Output without a line break is cut after 1 MiB. A line with `\r` shows its last state.
21. The held replay has at most 5000 frames.
22. `run_exec` checks the line. One that is too long is told and not sent.
23. Checked arithmetic. What overflows is shown as written.
24. Whole values are compared.
25. Written on `scenarios/core/console.rs`. **The tip of claude/atlantis-e2e, 3d13306f, does not compile:** `support/daemon.rs`, `support/wire.rs` and `x11_lookup.rs` are missing there. I merged 38702c96 instead, so its commits are on this branch too.

## The scenario

30 of 30 runs pass against a real quiver.core (078d82b), without the box and its stand-in for GitHub. Before, 1 in 5 failed with three at once: `enter_text` clicks a prompt that already has the keyboard, the click can land while the text is typed, and the bridge's Enter then puts a line break inside the word. The console's scenario types without the click. `enter_text` itself still has this.

## Checks on the last commit

- `cargo fmt --all --check`, `cargo xtask check-layout`, `check-deps`, `check-ids`: ok
- `cargo clippy --workspace --all-targets -- -D warnings`: ok
- `cargo test --workspace --no-fail-fast` under xvfb: 2616 passed, 0 failed, 1 ignored

## Not certain, not done

- The last commit, 86d32c5d, was read by nobody but me.
- After a restart of the core, unreadable lines of the old process stay in the log. The spec says its lines go.
- With no console on the core, the note about a refused command isn't seen, because the log isn't drawn.
- Nothing was tried on macOS or Windows. The test of point 7 is for unix only.
