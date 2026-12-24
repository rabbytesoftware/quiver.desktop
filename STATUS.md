FINISHED 9db790832722da8cf4c84d769fd874875cc151d3
2026-12-24T22:25:57Z

The points of 21:58 are done at this hash, and so is everything before. Two readers who wrote nothing went over the change since 7d3e79a5; what the first one found is mended with tests, the second found no fault.

## Checks of 9db79083

| Command | Result |
| --- | --- |
| `cargo test --workspace --no-fail-fast` under Xvfb with lavapipe | 2732 passed, 0 failed, 1 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | no warning |
| `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, with stand-ins for the C compiler and the archiver, nothing linked | no error |
| `cargo xtask check-deps`, `check-layout`, `check-ids` | ok, ok, ok |
| `cargo fmt --all --check` | nothing to change |

e5ae777f with the same commands: 2598 passed, 0 failed, 2 ignored, nothing found by the others.

Not run: the end-to-end scenarios (they compile), anything on macOS, a real Windows. The build script that puts the manifest into quiver-platform's test program acts only on Windows.

## The last review points

- Toast of a check: "Quiver is up to date" only when both parts were checked in that round; otherwise it names the part, "Quiver Core is up to date". An old failure of the other part no longer keeps it back.
- Leaving Settings: the tests draw the shell, type, and go to another page with `navigate`.
- Changes of the config: one queue for each host, owned by the services. A page opened again gets the config after the changes that still wait. Tested with an answer held back. Each request goes to the connection in place at its turn, and only if that is the host it is meant for.
- `engine.rs`: old comment gone, `Rejection`, `ConfigView` and `PatchResult` have a file each.
- `a_start_after_a_stop_is_not_lost_with_the_start_before_it`: the fault was the test's. A stop with no time to wait can end before the first start has noticed it, and the next start then rightly joins the first. The test now waits for the first start to give up. Alone, 20 to 31 of 1500 runs failed before, 0 of 1500 now.

## The points of 21:58

- 46 (a): with Core away, a yes for a row that isn't shown goes to `starting::start`: a toast, nothing sent, no card left waiting.
- 46 (b): when the row isn't shown and Settings is still there, a failure is a toast and the page stays. The source is a new one, `AskedFrom::Nowhere`, not `Modal(CONSENT_MODAL)`: when the consent dialog is open for another question at that moment, `Modal` counts as shown and opens nothing, so the refusal would be told nowhere. There is a test for that case too.
- 47: `HeardJobs` is with the downloads of the host now (`downloads/heard_jobs.rs`), filled where the queue is stored. `latest_job` asks it, so the page of an arrow, its banner and Settings name the same job, and `newest_job.rs` asks `failed_job` instead of filtering again. It keeps an order for each row, since a switch concerns two. Copies of the downloads share what was heard, so they don't grow with it. This changes `downloads/host_downloads.rs` and `downloads/store.rs`, which were as on claude/atlantis-page until now.

1e0977c4 and the two commits after it hold a line that was changed for a trial and got into the commit by mistake: there a refusal for a row out of sight still opens the arrow's page, and one test never ends. b6626d1f mends it.

## The points of 21:31

- 42: `HeardJobs` (moved by 47) tells the newest job by the order in which the jobs were heard. The time counts only among jobs that are heard at once. A job that is still going on when the newest has left or ended is the newest once it ends, so its failure is told. The mark is gone. The tests of 35 are as they were, with one for a clock that goes back and one for two jobs of a row.
- 43: when a read was asked says nothing of a run any more. A run is over at a click only when the row told of it before (`last_return` of the list).
- 44: the first hearing ends no run without a job. That the store drops the queue of a Core that has none any more is tested already: `a_host_that_became_older_has_no_downloads_and_no_stream` in `listeners/download_stream.rs`.
- 45: an update on its way is kept by host and row, so it is there again after A, B, A, for another host too.

From the first reading, all about an update on its way: a card was matched by its row without its host, so a yes given after the host had changed left the card of the other host waiting; a yes for a row that isn't shown wasn't kept; and an answer that came between the change of the host and Settings following it left the card waiting for good. What that changed for Core being away is put right by 46.

ecd61d25 has one finding of clippy, 7d3e79a5 mends it.

Not of this branch: tests of the arrow page's dialog (`views/arrow_page/settings_dialog`) now and then never end. Here 2 of 25 runs of the tests with "settings" in their name, at e5ae777f 1 of 40. Seen on `the_cross_on_the_art_closes_it`, `an_update_is_started_from_the_version_section` and `what_was_typed_is_still_there_when_the_dialog_opens_again`. Nothing is changed there. Another of those 40 runs at e5ae777f failed; which test it was isn't known.

## The points of 21:01: what proves that a job or a run is an older one

- 35: replaced by 42. An older failed job that is left when the newest leaves the queue ends nothing and is told no more. `failed_job` ordered by the parsed time already (`latest_job` in `host_downloads.rs`); the test has "…00Z" against "…00.5Z". `queue_of` has real times.
- 36: a last run that names another job than the newest heard is over, also once the queue is empty.
- 37: a run is the older one only when the row told of it before the click (by its `execution_id`), else it is shown (43). The flags for it are gone.
- 38: only an answer without a status is dropped when the job is there.
- 39: the card begins anew with another row of the part. What Core answers to an update of the row before, or to a yes to its question, is told like an answer that comes after Settings was closed.
- 40: a read that failed waits for a change of the row, for Core to be back, for a job that fails or for a check.
- 41: the test for 24 asserts that a read was asked; it fails at once without the mend.

From the reading: a yes to the question of a row that isn't shown any more left the card of the other row waiting for good; and after a Core with a queue had been replaced by one without, a failed run was hidden, for it names no job. A run that names no job is now over only when it was known before a newer job was heard (44). That is narrower than the words of 36: a run without a job that is first read after a newer job failed without a run is shown, for nothing can tell.

The sending of an update has a file of its own, `views/settings/core/sending.rs`, for the limit of 500 lines. At be61e0f4 one new test never ends; 0be02c42 mends the test.

Each new test was seen to fail with its fix taken out.

## The points of 20:18: when a reason is known and when it is over

What was read of the row, with the number of the read, is in one place, `RowReads` (`quiver_update/row_reads.rs`); `update_rows` says from it, the queue and the last request what the card shows.

- 24: the row is read each time Core is back. Tested through the app: the detail fails, Core comes back, the other commit is shown.
- 25: that nothing is offered is no evidence any more. A failure is over when the commit changed after the job, or `installed_at` is later than its end. What the commit is compared with is the first one read after the failure was known, since a job carries none.
- 26: an answer to a request or a check goes with a newer job of the row, while the row is updating, and with another version or commit.
- 27 and 28: the last run is closed with the job once Core has taken the update, and a run whose job was closed stays closed after the queue is cleared. Both are kept where the page of the arrow keeps them.
- 29: two known commits decide, also for a tag with a number.
- 30: what a check found goes when the commit changes; what Core offers for the new one takes its place.
- 31: a check that finds nothing reads the row before it answers. If the failure still stands, the row says that and "up to date" isn't shown.
- 32: the answer of an older read is dropped.
- 33: the name is looked up for the one row. That has no test of its own: the result is the same, only the work is less.
- 34: a failed dependency is named without its reason on this branch until `quiver-state/src/listeners/last_returns.rs` comes with the join.

From the two readings:

- An error goes with another version too when the list was emptied or a read failed in between.
- An answer that was lost isn't told once the job of that request is there, also when the job had failed before Quiver first heard of it.
- The last run counts only when it was an update, and is over when the commit changed after it was read. It doesn't come back when the queue is cleared.
- "Up to date" doesn't stand above a refused request or check either.
- A check that found nothing answers with the newest read. An answer from an earlier visit to the same host is dropped.

What can't be told, in two cases:

- A row that was replaced without a job before Quiver first read it after the failure, for example while Quiver was closed. Core stamps `installed_at` only after an install (`drain_stamp.go`), and a job doesn't name its commit, so the old reason is shown until the next update. Mending that needs one of the two in Core.
- An update that is pressed before the queue of the host was ever read, and whose job has failed when the queue comes: that job looks like an old one. If the answer was lost too, the lost answer is told, not the job.

Each new test was seen to fail with its fix taken out, except 33, which has none.

## The points of 19:43, 19:54 and 19:57: why an update of Quiver failed

- 14: Settings tells the reason of the failed job, in Engine and in General, for Quiver Core and Quiver Desktop. The order is answer, newest job of the row, last run.
- 15: what failed before is hidden while an update is asked for, closed once Core has taken it, and back when nothing began. That holds for an older answer too, which the card forgot at the click. Tested through the app: a "no" to the consent, a request that can't be sent, an update that was taken.
- 16: replaced by 25 and 29.
- 17: a check that finds another commit under the same name says that there is a new version, and the toast "up to date" stays away. Once the row has that commit it is current.
- 18: went with 15. Tested with a failed last run that is still there when the next update is taken.
- 19: taken from claude/atlantis-page at 14b0c187, unchanged: `arrow_details/{run_failure.rs, last_line.rs, job_failure/}`, `domain/{runs.rs, download/job.rs}`, `downloads/{host_downloads.rs, store.rs}`, the example of a return with its check, and the lines for `job_id`, the key `DEPENDENCY` and the modules. The row is read anew when a job fails. `listeners/last_returns.rs` hangs on more of that branch and is not taken, so Settings puts the run it read into the same store (`failed_jobs.rs`, `keep_the_run_of_the_job`); after the merge the listener does that for every arrow, and that function can go.
- 20: a failed switch or install says nothing in Settings.
- 21: gone with 25 and 29, there is no order of releases any more.
- 22: in the decision log, with when the last run counts.
- 23: `NewestJob` (`NoneOfTheRow`, `NothingToTell`, `UpdateFailed`), `FailedUpdate`, `Release` and `ReadRow`, a file each.

To 15, the page of an arrow: it doesn't close a failed job early. It does forget an earlier try of its own at the click, so a "no" to the consent loses that reason. The lines belong to claude/atlantis-page: `arrow_details/tries/kept_tries.rs:105` (`begin` calls `close`) and `arrow_details/tries/turn.rs:18` (`shown_on`). Nothing is changed there.

Not run against a Core with the queue; the scenario of the refused checksum in claude/atlantis-e2e is the one to run.

## The points of 18:59, 19:06 and 19:08: where the keyboard goes when its control has gone

- 10 and 12: the row holds the keyboard, always the row itself, and the page only when the row isn't drawn any more. Enter and Space do nothing there, Tab goes on to the first control. A control that is only disabled keeps the keyboard. `HeldPlace` and `focus_next` are gone, and `tab_place.rs` knows nothing of Settings.
- Tested: Enter twice and Space twice on Retry with a newer version known, in Engine and in General, starts no update; the same on a reset in Engine leaves the switch alone (General has no reset); a disabled control beside, still disabled and enabled again. The two tests in the app fail when the next control is given the keyboard as before.
- 11 and 13: while the window is in the background every frame notes what has the keyboard in the place, and the note is kept until the window is active. Tested with one control, with two, with a row, and with the keyboard moving on in the background; the last fails when only the first note is kept.
- All of it is in the decision log.

## The points of 18:50

6. A place that isn't drawn takes nothing; the next wider one does. Tested with a row that isn't built and one that is built and not drawn, in both orders of registration.
7. The blank line in `lib.rs` is gone.
8. Replaced by point 12. If somebody named another place in the meantime, `KeepsPlace` does nothing: tested with a container around the page, the widest case. What a removed host in Remote control does is left to claude/atlantis-motion; until that is merged the page holds the keyboard.
9. The border of a field is measured too. Tested with a click half a pixel inside its edge.

The test of 9 fails with the code taken back.

## The point of 18:47

`NearTheEdge` has a file of its own with its test, `near_the_edge.rs`. The other files changed since e5ae777f were looked through for the same: a stand-in type in the tests of `cut_text.rs` and an alias in those of `quiver_updates.rs` are gone too.

## The points of 18:32 and 18:35

1. `CutText` stands in the gallery, on the page "navigation", with a name that fits and one that is cut. Looked at in the running gallery.
2. A swatch, a `PickerButton` and the knob are pressed with Enter and with Space in tests.
3. A scroll area sets an earlier wish to scroll aside before its content is laid out and gives it back afterwards. Tested with a button and a search above a list, by Tab and by click, and with a page that still brings such a search into view.
4. A disabled button stays in the order of Tab, though Tab doesn't stop there. Tested with "More presets" pressed to the last page and with adding and removing a dot at the limit.
5. What is under the pointer moves only when it is cut. Tested with a field near the edge and one that is cut, by click and by keyboard.

Found with point 4 and mended too: a control that goes away when it is pressed, such as the reset of a setting, lost the place as well. How it is mended now stands under 12 above. Tested in the kit and with a reset in Engine.

With the code of points 3 to 5 taken back, their tests fail.

## The points of 18:18

- Escape in the search of Settings and the text of the PATH line are as they were at e5ae777f.
- `row_menu.rs` checks the separator again: the menu begins with "Install" and a separator, and with "Start" and a separator once it is installed. The scenario itself was not run; the same order was seen in the system's menu of the demo ("Start", separator).

## The local Core

- With quiver.core at ef042e40 and the real app: start, quit, start again at once; quit while Core starts (the app ends in 0.1 s, Core when its data is ready, the next Quiver waits for it); a Core started by hand stays after Quiver ends; `stop` and `start` by hand while Quiver runs, the new Core stays; a successor with our id is stopped. Run again at bc832a67; what came after it touches nothing of the local Core. The folder held by somebody else for 65 s: no failure shown, a new Core started after it. That one was run before the last changes.
- A stop left with a Core that migrates, whose sender has gone, is carried out. Tried in two ways: its databases locked, the request sent and the connection closed at once (it ended with 0 as soon as the locks were gone); its process halted while the request was left, then resumed (it ended with 0).
- A successor is ours only by its id, so silence is no longer enough to ask it to stop.
- An update that ends after Quiver has quit leaves a Core that runs. The next Quiver adopts it and never stops it. The decision log says so.
- A Core that has closed its socket and doesn't end is still killed after a minute, one that says "starting" never.

## The shell

- Seen and mended in the pictures: names in the sidebar cut in two fonts, long names of hosts, the Engine page 8 px too high, a long label under its switch at 800, fields without a line for the keyboard.
- Tab and Shift+Tab reach everything on every page at 800x600. A test for each page walks there and back through the shell, checks that every control it stands on is inside the window, and fails when the page doesn't follow. Only the colours in the theme's field are placed with the pointer; presets and buttons do the same by keyboard.
- The Downloads tab isn't shown for a host whose Core has no route for them.
- A Popover in a dialog: the cause was ours, a late layer was drawn without the ids around it.
- quiver-platform's test program named no version of the common controls. It has a manifest now, made with `embed-resource`, the crate GPUI uses for it: a new build dependency of quiver-platform.

## Chosen here

- A change that Core refuses after its page was left is told in a toast, in Core's words. Before, nobody learned of it.
- The text keys of the console that nobody uses are left to the branch that already removes them.

## To check on a Mac

`quiver-platform/src/macos/alert.rs`: one line, it asks `Question::goes_ahead_on_return` whether the button that goes ahead loses its key.
