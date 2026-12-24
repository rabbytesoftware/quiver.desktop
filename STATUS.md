WORKING joined page 42f9c9ba
2026-12-24T20:21:44Z

## Open questions
None.

## The page, joined
Three merges: d413ce86 (3c6f2e7d), dc64b5d8 (aec00fc5), 42f9c9ba (14b0c187). Only the first had conflicts.
- Full checks on 42f9c9ba: fmt, clippy with -D warnings, check-layout, check-deps, check-ids: passed. Tests of the workspace: 2661 passed, 0 failed, 2 ignored. Type check for x86_64-pc-windows-msvc with stand-ins for the C tools: passed, nothing run.
- Repeated on dc64b5d8: `arrow_page::settings_dialog`, `removal` and `the_last_host_that_was_chosen_wins`, 100 of 100 each.
- Another reader compared d413ce86 with both parents and found no defect.
- Nothing was seen on macOS, Windows or a real screen, only under Xvfb with software rendering.

### J28, on 395df091
- An earlier failure stays while the next try is under way. It goes when Core has taken that try (sent, under way already, or up to date), and when the try fails, whose own reason stands in its place then. A question about consent, a change of host and a try that another click replaced leave it.
- So a request that doesn't reach Core shows that as the reason, as the update of Quiver does on claude/atlantis-shell. The older reason isn't kept beneath it, because an arrow has one line for it.
- A try that is taken leaves a failure that came while it was under way.
- Tests: consent asked and not given, host changed before the request, Core out of reach, try taken, a failure that came meanwhile.
- Full checks: all of the above passed again, 2666 passed, 0 failed, 2 ignored.

### What was decided in the conflicts
- `starts_tests/` was deleted here and changed by the page. The changes are in `invoke/starts/tests/` now:
  - failures.rs: the look at what the settings remember, in `leaving.rs`, `an_arrow_leaves_the_library_of_its_host_only`; and the new test `an_arrow_that_has_left_already_is_no_failure_of_its_removal`, also there
  - hosts.rs: `start_saving(..).save(..)`, in `starts.rs`
  - mod.rs: the same, in `attempt.rs`
  - rig.rs: the same, in `rig.rs`
  - secrets.rs: the same at two places, in `run_values.rs`
  - silent_keychain.rs: the same, in `restart.rs`
- `starting/testing/mod.rs`, `remote/testing.rs`: two owners for waking a test. `TestWaker` stays, counts the rests of the workers as well, and `WorkerRest` is gone. The page's looking again after each rest stays in `wait_for`. Without it 4 tests of the page hung.
- The builders of test apps are async, the page's tests await them.
- `wrapping_box`: the page's.
- `tile_art.rs`: the cards look as here. Whether the picture of a banner is there is the page's question (`banner_photo`, `is_drawn`), and the flying and the large picture ask it too. `tiles/one_name.rs` has both ids of the names on a card.
- `photo.rs`: `only_moved` from here, `is_loaded` from the page. `large_card.rs`: both sides.
- `hero/mod.rs`: its test moved to `hero/tests.rs` and draws a new page for each name and width.
- `follow_asked.rs`: the log leaves out what Core said, as the page has it.
- `downloads/parts/current.rs`: the place of a flight from here, the numbers under the bar from the page.
- `variables/tests.rs`: the page's condition to wait for.
- `decision-log.md`: both sides. The two texts about tests that wait for another thread are one, "One name on a card" says what holds now.

### J27 for the page's tests
All tests that draw ran on dc64b5d8 with a GPUI that notes in which frame a box was drawn last. Not one test reads a box that the last frame didn't draw. Three of the page's asserted across sizes or names in one window, where an earlier frame could have answered: `a_name_of_short_words_stays_on_one_line`, `the_longest_row_of_buttons_stays_beside_the_art_and_on_the_card`, `the_header_goes_on_below_itself_when_the_window_is_narrow`. Each has a new window a round now. Of the lists' tests, `the_words_of_a_large_card_follow_each_other_at_every_size`, `nothing_flies_into_the_page_of_another_arrow`, `a_card_with_a_version_and_one_without_find_each_other` and `add_host_goes_to_the_settings_of_remote_control` were mended too; the second round of the last one had never opened the overview. The test of J27 itself fails when the layer doesn't draw the badge.

### To know
- A failed job shows the reason of its run only with a Core that has `job_id` (cd8b4ce8 of claude/atlantis-downloads), otherwise Core's sentence.
- "Remove from Library" can end Quiver on X11 until the windows are joined: 53d71999 of claude/atlantis-windows, which asks GPUI nothing for an X11 window, isn't here yet. Not tried here.

## The lists
Done at 44a24ca0: all checks passed, 2600 tests, 0 failed, 2 ignored. J1 to J17, J19 to J24, J26 and J27 are done; an earlier version of this file has the details and measurements.
- `the_last_host_that_was_chosen_wins`: the failure I caught (1 of 200 on 80ff2d46) counted the requests before another thread had sent the first one, and 2f89d5cd mends that. J22 is a second weakness, not the reason of that failure. I haven't seen the output of the two failures on claude/atlantis-page, so whether they are the same is not certain.
- J3: slowest frame for the letters by the median 0.4 ms, and 1.0 ms at twice the density; slowest single sample 2.2 and 3.5 ms.
- Not covered: a wake-up that comes straight from a thread of tokio's blocking pool. No test waits for one.

## Next
Waiting for the next part. J18 waits for the windows, J25 for motion. Only 2f89d5cd of motion was cherry-picked (2f2e430b).
