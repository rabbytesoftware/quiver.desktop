WORKING lists done 0d8f4c0d
2026-12-24T19:27:29Z

## Open questions
None.

## Checks on 0d8f4c0d
- fmt, clippy with -D warnings, check-layout, check-deps, check-ids: passed
- Tests of the workspace: 2600 passed, 0 failed, 2 ignored
- Type check for x86_64-pc-windows-msvc with stand-ins for the C tools: passed, nothing run
- Repeated: `arrow_page::settings_dialog` 300 of 300, `the_last_host_that_was_chosen_wins` 300 of 300, all tests of the app 10 of 10
- Nothing was seen on macOS, Windows or a real screen, only under Xvfb with software rendering.

## New since 58b1376e, not yet reviewed
- J26: the arrow of a place is compared without capitals, the exact name as written. Tested with a card in other capitals.
- A fault of 58b1376e itself: its full run had 1 test failing (`the_words_of_a_large_card_follow_each_other_at_every_size`). When two cards of one arrow stand on a page, the badge of the one that is passed over was laid out by the flight's layer and painted by the card, which GPUI answers with a panic in a debug build. The layer does both now (`flight_layer.rs`). Tested with two cards of a running arrow.

## J17 and J22
- `the_last_host_that_was_chosen_wins` is not the lost wake-up. The failure I caught (1 of 200 on 80ff2d46) counted the requests before another thread had sent the first one: (0, 1) and not (1, 1). 2f89d5cd mends that; claude/atlantis-page doesn't have it, which would explain its two failures. I haven't seen their output, so that is not certain.
- J22 is a second weakness, not the reason of the failure I saw: the assertions could run before the older answer. The test now waits for it.
- `until`, `model/hosts.rs` and `arrow_asked.rs` had the lost wake-up too. `demo_services` teaches every test app now (J8, J21), so building one is async. Parts still to be joined that build one need `.await`, and the compiler says where.

## The other points
- J1 was already in 80ff2d46. J2: the four answers to a follow are tested; `checks.rs`, `a_method_without_consent_and_an_older_host_ask_nothing`, fails when `backup` begins to ask.
- J3, J6, with the new curve and the letter W: slowest frame for the letters, median of 7 runs, 0.4 ms, and 1.0 ms at twice the density; slowest single sample 2.2 and 3.5 ms. Kept as it is. By the median it is under 2 ms, single samples are not.
- J4: badge and progress bar fly with the picture, as the card shows them by now. The dots of a running badge begin anew at the landing.
- J7: none at all flies to a list that still loads, nor once it is there. Tested for Home, Library, Popular and Search.
- J9 to J16, J19, J20, J21, J23, J24: done, with tests where it behaves. J19 was right here already; its test came over.
- 18:21Z, the banner of Home: mended with the lines of claude/atlantis-page (`wrapping_box`), page stays the owner.
- 19:05Z: `tiles/` has 14 files, what the pictures share is in `tiles/art/`.
- Not covered: a wake-up that comes straight from a thread of tokio's blocking pool. No test waits for one.

## Next
Waiting for the first part. J18 waits for page and windows, J25 for motion. Nothing is merged; only 2f89d5cd of motion was cherry-picked (2f2e430b).
