FINISHED 4f331935
2026-12-24T20:34:07Z

# Report

Both pieces are built, on claude/atlantis-sidebar up to 4f331935 (35 commits after e5ae777f).
Points 12 to 29 are closed. The last three touch only tests.

## Since 75f44a7d, points 27 to 29

27. The fault was in the test. It clicked the third time without waiting until the first start had given up. The stop
    before it ends without a pause when its time limit of zero is over at once, and then the first start gets no turn. The
    third click joins it, which is right: `a_run_that_waits_goes_on_after_a_quick_stop_and_the_same_click_again` asks for
    just that. The test now polls the first start itself and asserts that it was replaced, so nothing is waited for.
    The whole binary, 8 at a time: 7 of 200 runs failed before; with one yield before the third click 0 of 200; mended 0
    of 200, and 0 of 200 with 16 at a time. It fails when a start no longer gives up.
28. The question is answered with Go, so a second removal is recorded and its own answer never comes. The late first answer
    is told by the read it asks for, and the second record still stands. It fails when an answer ends every record.
29. `RemovalEnd::of` has a test of its three outcomes, beside the type.

## Since cdade7e0, point 26

- After Core's answer the library is read once more, for an uninstall too. The first read that began after the answer
  ends the record when it ends, well or not. A read that began before doesn't count.
- When that read finds the arrow uninstalling and no frame came since the yes, the row shows it. So no question fits
  between the read and the frame. Once a frame came, the read is no longer trusted: it could be older.
- Two failures are told apart by the whole `last_return`, so also by its `execution_id`. Without one, the read ends it.
- Settings doesn't offer the removal while the record stands, as while an arrow uninstalls: the button is gone, for the
  arrow and in the list of extensions, where an uninstall says "Uninstalling…" as well. Nothing else has such a button.
- Tests: a row that stays listed and a failure like the one before, each with a read that answers; a read that fails; the
  same through the listeners with a list that keeps the row; the buttons. They fail or never end without the change.
- A read that fails marks the library as not read, as every failed read did before. There is now one such read more.
- The test of 25 was unsteady at cdade7e0: its Core had no answer for the removal and could refuse before the assertion.
  It has one now, and passed 40 of 40 runs.

## Since 476339eb, by the points of the notes

23. A removal is under way from the yes until its row uninstalls, is gone, or is at rest with a new uninstall that failed.
    A refusal, a lost connection, a reconnect and another host end it too. `ArrowStore` is the one owner of the record: it
    sees every state of a row, also one that lasts a moment. An arrow without a row ends with Core's answer, as nothing
    else can tell. After Core agreed to a removal from the library, the library is read again, so the row surely goes.
24. Every removal asks that record before it is sent, with or without a question. A second press sends nothing.
25. The test with other capitals now asserts the recorded removal first, and fails at once without the fix.

Tests: Core's answer before the row's state and after it, both in the app and in the store; a refusal that comes late and
doesn't end a newer removal; the lost connection and the other host through the listeners; the second press. The two
orders, the lost connection, the second press and 25 were seen to fail, or never to end, without their fix.

## Since e71cdc1c, by the points of the notes

19. A removal looks its row up with `row_of_card`, in all places, and goes on with the namespace of that row. An arrow
    that never had a row is asked about by its name. One whose row went away while its question waited isn't asked about.
    A refusal opens the page of the row, not the one with the other spelling.
20. In both tests the second question is now handed to `ask_and_remove` directly, as a dropped row does it after its
    detail is read. So it has reached `removal::ask` before anything is asserted, and there is nothing to wait for. The
    way from the drop to that call is covered by the tests that leave rows on the page.
21. Only a row that a drop would move dims. Between two hosts that is none.
22. A waiting question for an arrow that was said yes to is left out. Point 23 replaced how that is kept.

The tests of 19, 21 and 22 fail without their fix, and those of 20 fail without the turn. Point 25 has more on the one with other
capitals.

## Since b86a3ee0, by the points of the notes

12. Answered: a card of an extension isn't dragged into the library, so there is no line to show. No card is picked up
    whose `extends` is known (`quiver-state/src/tile/model/carrying.rs`). A test in the Extensions section holds it.
13. A place is forgotten once its row is listed with its app.
14. An answered read is kept with its host and is gone after a reset, so a read of another host ends no wait.
15. The turn belongs to `removal::ask`. The question is made when its turn comes, and left out when the host changed or
    the arrow can't be removed any more. Tests: one from Settings behind a dropped row, the other way round, and one that
    waited until its arrow was gone. "From Settings" is `remove_from` as Settings calls it, not a click in the dialog.
16. The body is a function of its own.
17. A card of another host than the one shown does nothing.
18. Both have a test. By a card it didn't dim until now: the row and its extensions dim, because the drop moves them.

Each of these tests except 16's, which has none, was seen to fail without its fix.

## Since 1ac0d210: the two missing tests, no other change

- `listeners/tests/library.rs`: a read through the stream is begun before it asks and answered when it is listed, and one
  that failed answers nothing. Both fail without `answer_read` in the stream.
- `views/starting/removing.rs`: an uninstall and a removal forget the place that waits. It fails without that line.

## Since 1245df23, by the points of the notes

3. A carried app dims its unfolded extensions. Seen in a picture, from a demo built only for it.
4. A card of an extension that is listed with its app shows no line and moves nothing. Only the toast comes.
5. A card finds its row in any capitals, also a card without a version, in all three places. `is_same_arrow` alone
   wouldn't do: it compares versions, and most cards have none, so `ArrowStore::row_of_card` tries the bare name too.
6. Rows left on the page are asked about one after the other, whichever kind of question they get.
7. The wheel can't scroll the list during a drag: it is locked, and a test shows it. A list that moves in another way is
   accounted for: the pointer is compared with the places as they were drawn, moved by what was scrolled since, and one
   more frame is asked for. So the line and the drop agree at once.
8. A place that waits is forgotten when the add is refused, when the arrow is asked for or removed again, and when a read
   that began after the add doesn't list it. For that the store counts the reads, and an add asks for one more read.
9. The page ignores a row that was never lifted.
10. The second press of a double click that moves a little names the folder.
11. The nested closures are functions of their own.

Points 4 to 10 have tests. Those of 7 to 10 were seen to fail without their fix. While on point 6 I made and caught a
mistake of my own: a yes after a change of host would have removed the arrow there. It has a test now.

## Since b78f86a3

- The line after an open folder, or an app with its extensions unfolded, stands at its own indent below what it holds.
- The 8 points count from the press. A flick of one single move is a drag, never a click.
- The landing place in the first launch has the look of a nest. A carried folder dims what it holds.
- Another button ends a drag, and its release opens no menu. When that release never comes, its next click works.
- A card that is in the library already moves its row, and the toast stays.
- A row whose repository is written in other capitals is found. The capitals of a version count.
- Of several rows left on the page each is asked about, and the same row once.
- NOTICE.md names the GPL-3.0 with the permission of the copyright holder.

Each has a test, except what is only drawn: the look of the landing place and the dimmed rows were seen in pictures.

## Checks

| Command | Dragging, ebb7b042 | Both, 4f331935 |
| --- | --- | --- |
| `cargo fmt --all --check` | passed | passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed | passed |
| `cargo test --workspace --no-run`, then each of the 21 binaries under its own Xvfb, 4 at a time | 2625 passed, 1 failed, 1 skipped | 2692 passed, 0 failed, 1 skipped, in two steps, see below |
| `cargo test --workspace --doc` | passed | 0 passed, 0 failed, 1 skipped |
| `cargo xtask check-layout`, `check-deps`, `check-ids` | passed | passed |
| `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, stand-in tools | passed, but not a clean run: its checkout changed meanwhile | passed |

The one that failed on ebb7b042 is the keychain test of point 27. The skipped ones were skipped before.

Not run: `cargo test --workspace --no-fail-fast` as one command (the binaries were started side by side instead); the
end-to-end scenarios, whose 24 tests in the count above skip themselves without their box; anything on macOS; the
linking of the Windows build; the whole suite on e5ae777f.

**A test that hung on 4f331935:** `inspect_dialog::tests::the_manifest_is_read_when_it_is_first_looked_at` never ended in
the run of all tests, so the binary of quiver-app was ended after ten minutes. The 20 others passed, with 2199 tests. The
same binary was then run twice more, whole: 493 passed, 0 failed, 1 skipped, both times. By itself the test hung in 1 of
240 runs. Its files are those of e5ae777f, but I didn't measure it there. It looks like the wake-up GPUI's test dispatcher
can lose, which claude/atlantis-join mends for every test of the app, so I left it.

**The unsteady keychain test of the base** is the one of point 27. It failed 4 of 120 runs on e5ae777f, and is mended.

**Another one, in the arrow's Settings:** `settings_dialog::tests::an_extension_not_made_for_the_host_is_installed_anyway`
sometimes never ends: 1 of 400 runs on e5ae777f, 0 of 600 here by itself. In the run of all tests on b86a3ee0 it hung, so
the binary of quiver-app was ended after its ten minutes. The 20 others passed there, with 2184 tests. The same binary was
then run again twice, whole: 479 passed, 0 failed, 1 skipped, both times. I left the test as it is. Its waits have no
time limit, so on a build server it would hold up the whole run.

**Take 4f331935 for dragging too:** the reviews found faults in dragging that were fixed after ebb7b042. Of the last
commits only the newest was checked. Those before it need it: the change of the store and that of the app belong together.

## Dragging

- Rows and folders are reordered with the line above or below a row. After an open folder it stands below its last row.
  The middle of a folder has the tint. A folder lands only among the top rows, and extensions stay with their app.
- What is carried is always a sidebar row, held at (24, 18). A card is added where it is dropped, with the two toasts.
- A row left on the page: one system alert, for the uninstall first. The rule is asked again when the answer comes.
- Escape, another button, a release outside the window, an arrow that vanishes or comes, and another host end or correct the drag.

## First launch

- Shown for a new or empty data folder, and again until it was finished. Whoever used Quiver before doesn't see it.
- The card, its menu, the drop and the four steps on the page lead to Discover with an empty history. The page is drawn
  from what Quiver knows itself, so it asks Core for nothing and stays when Core is lost.
- The sidebar's controls stand still at 38%, its edge too: it could have hidden the place of the library for good.

## Seen in pictures (demo, Xvfb with openbox)

1440 and 800 wide, in light and dark. Looked at closely for dragging: 1440 light and 800 dark. For the first launch: rest,
pointer on the card and dragging over the sidebar in 1440 light and 800 dark; the install and Discover after it in all
four. All as described above. After the last
changes only what they changed was looked at again, in 1440 light and 800 dark.
At 800 the button of a banner is below the fold, on Discover as on this page. The base does that too.

## What I chose

- Over an extension an arrow lands after its app and all its extensions.
- A press that moves less than 8 points is still a click, and the wheel is locked during a drag, both as in Crowbar.
- The list scrolls at its edges only while the pointer is over its width.
- Cards of the downloads page aren't taken by the sidebar: they are moved within their queue.
- The way back on the page of the first launch is named Discover.
- The scenarios' home now says that the first launch was seen, or all of them would begin with it.
- From Crowbar: `quiver-state/src/sidebar/dragging/`, two small files.

## Not done or not certain

- Not tried with a real Core, only with the fake one and the demo.
- Not tried on macOS or Windows. No code behind `cfg(target_os = "macos")` changed, but the drag, the alert and the menu
  of the card need a look on a Mac.
