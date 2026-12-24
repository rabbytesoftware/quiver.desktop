WORKING lists' last points, checks running
2026-12-24T18:24:41Z

## Open questions
None.

## Report so far (no full check has finished yet; the newest commits are not yet built)
- J1: already in 80ff2d46 (0ba53123).
- J2: follow_asked.rs has tests. A test already notices when `backup` asks for consent: `checks.rs`, `a_method_without_consent_and_an_older_host_ask_nothing`. Shown by changing the example, then taken back.
- J3: kept. Slowest frame for the letters at 1440, debug build, cold glyph cache, median of 7 runs: 0.44 to 0.59 ms at density 1, 0.76 to 1.00 ms at density 2. Single samples went above 2 ms, as they did with a warm cache.
- J4: badge and progress bar are on the flying card, live.
- J5: `the_last_host_that_was_chosen_wins` 600 of 600. The hang is a wake-up GPUI's test dispatcher can lose; 8 of 236 runs hung before, 0 of 500 after. One of those 500 failed for another reason (a test waited for the wrong thing), mended, not yet repeated.
- 2f89d5cd of claude/atlantis-motion was cherry-picked for J5; motion itself is not merged.
