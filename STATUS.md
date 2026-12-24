WORKING lists done d22354a4
2026-12-24T18:43:56Z

## Open questions
- `crates/quiver-ui/src/tiles/large/large_card.rs`, `DESCRIPTION_LINES`: a description of more than two rows still ends in "…" after the second. It did so before, on purpose, and on every large card. I read "neither is cut" as: neither lies over the other. I would keep the two rows. Keep?

## Report
- J1: was already in 80ff2d46 (0ba53123): `answered` is a function of its own, the closure of `spawn_action` only calls it. Nothing changed.
- J2: `follow_asked.rs` has a test of all four answers. For `backup` nothing had to be added: `checks.rs`, `a_method_without_consent_and_an_older_host_ask_nothing`, runs it with nothing agreed to. With an example in which `backup` asks, that test fails.
- J3: kept as it is. The slowest frame of a flight at 1440, for the letters alone, debug build, cold glyph cache, median of 7 runs per frame, letters G and W, 28 and 55 frames: 0.44 to 0.59 ms at density 1, 0.76 to 1.00 ms at density 2. Single samples went above 2 ms (up to 4.5, once 6.3 in a first frame), as whole frames also did with a warm cache (up to 3). Software rendering, Linux.
- J4: they are on the flying card. The card hands its badge and bar to the flight in every frame, so they are what the card shows by now. On the way out they stay behind with the card, as the name does. The dots of a running badge begin their round anew at the landing.
- J5: `the_last_host_that_was_chosen_wins` counted a request that another thread had not sent yet. The hang under `settings_dialog`: GPUI's test dispatcher sees an empty queue and only then says how to wake it; what another thread queues in between is lost. A worker of the test's runtime that goes to rest now wakes the test itself (`TestWaker`). A third fault turned up: `a_typed_secret_goes_when_the_next_version_says_it_is_none` waited for the new name and not for the new variables.
  - Before: the host test failed in 1 of 200 runs, the dialog's tests hung in 3 of 60, and with only the runtimes ended in 5 of 176.
  - After, at 3fb615b2: 400 of 400 and 400 of 400.
  - Not covered: a wake-up that comes straight from a thread of tokio's blocking pool. No test waits for one.
- For J5 commit 2f89d5cd of claude/atlantis-motion was cherry-picked (2f2e430b). Motion itself is not merged.
- The banner of Home (18:21Z): seen in the app at 1440, then gone. A text in a row was measured at the width of its longest word and kept that width with the height of one row. Looked at with short and long title and description at 800 and 1440: each has its room. claude/atlantis-page has the same mend, so I took its lines (`wrapping_box`) and its test, and page stays the owner.

## Checks on d22354a4
- fmt, clippy with -D warnings, check-layout, check-deps, check-ids: passed
- Tests of the workspace: 2581 passed, 0 failed, 2 ignored
- Type check for x86_64-pc-windows-msvc with stand-ins for the C tools: passed, nothing run
- A separate reader went over the commits up to b9c0cfd9; its points are mended. The commits after that were not read again yet.
- Never seen on macOS, Windows or a real screen.

## Next
Waiting for LEAD.md to name the first part. Nothing is merged yet.
