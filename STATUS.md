STOPPED b10c000e
2026-12-26 01:59Z

No open questions.

## STOPPED at b10c000e (LEAD.md, 01:57Z)

The last hash with a full round is **2bbcaa80**. b10c000e isn't checked.

**Done and pushed**
- look-page b4857d32 joined in c1f81e5c. No conflict, and the tree is the same as the branch's.
- A test of the glass over the sidebar, b10c000e: `quiver-app/src/shell/on_glass_tests`. The search field, the mode bar, a row under the pointer, and a host's tab, selected and under the pointer, have the colour for the glass that the window's look gives them, with the sidebar docked and hidden. It asks each control's own element for its background, no new layer.

**Half done**
- The proof that this test fails when each line it guards is put back as it was at 2bbcaa80: begun, stopped before it gave a result. The lines: the wash in `search_input.rs`, the bar's in `mode_bar.rs`, `hover_wash` in `row_look.rs`, both in `host_tab.rs`, and `put_on_glass` in `window_look.rs`.
- The full round on b10c000e: stopped at its beginning.

**What was run on b10c000e or just before it**
- The new test alone: passed. fmt and check-layout: ok. clippy of quiver-ui without its tests: no warnings.
- Not run: the tests of the workspace, clippy of the rest, check-deps, check-ids, deny, audit, machete, Windows, macOS, the E2E box.

**Left out**
- The test that nothing is painted below the page can't be asked in the app without a new layer: GPUI's test window throws the picture away and its scene is private. `page_cut` has its test in quiver-ui; that the frame hands the cut to the paint, and leaves the page's own ground out, no test holds.
- The back button of the hosts' rail isn't in the new test, because it lies inside the rail's element, which can't be looked into.

**Untested as before**: the four mends of 00:04Z on a real Windows, a real Mac and in the E2E box. See below.

No program started here runs any more, the watch on LEAD.md neither.

## CHECKED 2bbcaa80: look-page c810727a, cleanup 4b7c4c04 and the four failures of the pull request

**Checks**
- Tests of the workspace: 3437 passed, 0 failed, 48 ignored. fmt, check-layout, check-deps, check-ids, machete, clippy of the workspace and of quiver-app with e2e-bridge: green. Rust 1.101.0.
- Each crate alone, without its tests and their features, clippy: green for Linux; quiver-app and quiver-platform for Windows too.
- Windows: clippy of quiver-app with e2e-bridge and of quiver-platform, and the type check of the workspace, tests included, with stand-ins for the C and resource compilers; nothing linked or run. macOS: clippy of quiver-platform only.
- cargo deny and audit ran on 5ad8586f. Cargo.lock, deny.toml and the manifests haven't changed since.
- **Not run: the E2E box**, which needs the source of Core.

**The merges**
- look-page 6898786a, 392e4d48 and c810727a: no conflict. Every changed line is in the result as it was in the branch.
- cleanup 4b7c4c04 (519fb80a): eight conflicts. The files keep the cleanup's shape, the join's content went into them. Types, functions, constants and tests of both sides were counted against the merge: nothing is lost or doubled. Tests that are gone went with their code in the cleanup, or look-page replaced them itself.
- Two things the cleanup took away are back, because the join uses them: `Route::screen`, and `Store::revision` outside of tests. The second one (65441f96) broke every build without tests, and no check of the workspace sees that, because the tests' features are on there. The hashes from 519fb80a to 14ea3586 don't build as a release.
- `is_held` stays away: the join had removed it with J68.
- check-layout named other places than the note: the first lines of the two `lib.rs`, `quiver-app/src/shell` with 16 files (the toast has a folder now), and two types in `quiver-ui/tests/behaviour/tiles/one_name.rs`.

**The four failures**
1. Windows, the handle of a window: `Win32Windows` is installed at the start of the app, as `ScreenSpaces` is, and only then is the system asked. A test has none, and its window opens. Everything that used `win32_window` goes through it: the first picture, Alt+Space, the task dialogs. Two other places ask a window for its handle directly, `embedded/parent/mod.rs` and `native_menu/anchor.rs`; the tests put something else in the place of both. **Type-checked only.**
2. CRLF: `.gitattributes` keeps text at LF, one licence file was turned to LF with it. Quiver's own ARROW.md is read with LF whatever the checkout has. The reader of lines and the blocks of a README coped already. A test with CRLF for each of the three runs on every system.
3. macOS, `sidebar.toggle`: the test wants 78 there and 8 elsewhere. **Seen on Linux only.**
4. E2E: `App::scroll_to` turns the wheel one notch at a time and waits until the element is painted elsewhere. The three scenarios use it; no other one reaches the shelves of Discover. Tried here on the running app with its demo library, down and up again; **the three scenarios themselves haven't run.** It reaches only what is painted already: the first and last card of a shelf always are.

A separate reader went over the merges and commits up to dc6f5777 and found no fault. It didn't see the missing `Store::revision`, which came up later, nor the two last merges of look-page, which had no conflict.

## STOPPED at 02e130c1 (LEAD.md, 23:21Z)

- **Done, pushed and checked**: look-lists 87abd8c1, look-settings 8c637cb0, J66 to J70 with Linux, and the three small points of 23:13Z. The full round on 02e130c1 is green; its numbers are below.
- **Half done**: nothing. There is no work that isn't in a commit.
- **Not begun**: the merge of look-page (seen at 1c3d6edb, which has 4036b3e2 in it, not named yet) and of cleanup (seen at 4b7c4c04).
- **Untested**: the E2E box, the page's dialogs in a real WebView2, all of this on a real Mac.
- For whoever goes on: two worktrees must not share one target folder. Cargo takes the build of the one for the other and tests the wrong tree.
- Every program started here has ended, the watch on LEAD.md too.

## CHECKED 02e130c1: the three small points of 23:13Z

- Tests of the workspace: 3428 passed, 0 failed, 48 ignored. fmt, check-layout, check-deps, check-ids, clippy with and without the bridge, machete: green. Windows (stand-ins, nothing linked) and macOS (quiver-platform): clippy without a warning.
- cargo deny and audit were green on 4036b3e2; Cargo.lock, deny.toml and the manifests haven't changed since.
- Not run: the E2E box, as before.
- The way back to a version that was switched has the arrow's name and icon: it goes by `identity_of`, as the page and the sidebar do. With a test.
- `DialogTurns`: `hear_a_question` and `take` change, `may_ask` answers. `DialogPace` is split in the same way. The behaviour is the same and its tests keep their values.
- `quiver-ui/src/pictures`: decode, drawing and embedded, which turn the bytes of a file into a picture, are in `decoding/`. 14 files are left beside it.
- Next: look-page and cleanup, when LEAD.md names their hashes. a28acdc4 isn't merged.

## CHECKED 4036b3e2: look-lists, look-settings, J66 to J70

- fmt, check-layout, check-deps, check-ids: ok. clippy of the workspace and of quiver-app with e2e-bridge: no warnings. Rust 1.101.0.
- Tests of the workspace: 3427 passed, 0 failed, 48 ignored.
- Windows: clippy of quiver-app with e2e-bridge and of quiver-platform, tests included, with stand-ins for the C and resource compilers; nothing linked. macOS: clippy of quiver-platform.
- cargo deny, audit and machete end without an error; no exception was added.
- **Not run: the E2E box.** It builds Core from the source of quiver.core, which isn't here. So the box has seen neither J69 on Linux nor `core/bootstrap.rs`.
- **Not tried on a real system**: the page's dialogs in a real WebView2, anything of this on macOS.

**The merges**
- look-lists 87abd8c1 (b7288e18): no conflict.
- look-settings 8c637cb0 (cd07a014): caption.rs keeps the captions of both sides. scroll_thumb.rs goes by `PointerGlide`, which already forgets a pointer that left the window, as look-settings wants. decision-log.md has both.
- Two tests of these branches have new expected values. A queue that was heard is known (`is_known`, look-lists). The Inspect of an arrow with a long address measures three lines; that test fails on 8c637cb0 alone too, whose last commit made the version's name longer.

**The points**
- J66: a test presses "Try again" on an arrow's page, the library and Discover; each connects to the host again.
- J67: the mark in the sidebar goes by the page's own function (`identity_of`). Folder and place were right already. One test holds the three and the open console, which belongs to the host and not to an arrow. Seen beside it and left: the way back to a page of the old version shows the last part of its address instead of the arrow's name (`grid_page/back_link.rs`).
- J68: only a row of the library puts an arrow under "In your library".
- J69, Windows: alert and confirm are task dialogs. A task dialog has no field, so prompt is a dialog of the system from a template. The name is in the title bar. Built for windows-gnu and looked at under Wine: texts wrap, what is typed comes back.
- J69, Linux: a GTK dialog, shown by the code of Quiver's own alerts. Tests with a real WebKitGTK page: alert, confirm, prompt, ten alerts in a row (three are shown), a page whose window goes.
- J69, both: `beforeunload` is accepted at once, as on macOS. What the three share is in `quiver-platform/src/page_dialogs`; on macOS only the imports and that one type changed.
- J70: the reason takes two rows on the arrow's page, the room of the description, and is whole in its tooltip. The card in Downloads had both already; a test holds it.
- A separate reader went over these commits and the settled conflicts. Mended: the build on macOS, a long word cut off in the Windows prompt, positions without names, a failure that wasn't logged. Left: `DialogTurns::take` changes and answers at once, like `DialogPace::allows` before it.

**Next**: look-page, then cleanup, when LEAD.md names their last hashes. Seen so far: a28acdc4 and 4b7c4c04.

## STOPPED at f34af5ba

**Done, committed and pushed**
- J52 to J62, with a full round on 4b361fbf.
- look-shell 99f7732e joined in 368ba157, with a full round but `cargo deny` and `cargo audit`.
- J63 and J64 in f34af5ba: 3385 passed, 0 failed, 48 ignored; fmt, clippy, layout, deps, ids and Windows with stand-ins green. Not run on it: deny, audit, machete, clippy with e2e-bridge on Linux, macOS quiver-platform.

**Half done**: nothing. There is no work that isn't in a commit.

**Not begun**
- J66, except that "Try again" on the disconnected page already goes the way of the sidebar's Retry (`AppModel::retry_host`), from the one place of J64. No test presses it.
- J67, J68, J69, J70.
- The merges of look-lists effbe1f2, look-page d4654144 and look-settings, and the full round after them.

**Untested**
- The E2E box, with `core/bootstrap.rs` and the new ARROW.md, and an old self-installed Core beside a newer bundled one (J52). It needs the source of Core.
- On real Windows: Alt+Space (J55), J63, J64 and what look-shell brought for Windows. On real macOS: everything since the join began.
- No separate reader has seen J52 to J64 and the merge of look-shell but the lead, who read up to f35a93f7.

## look-shell 99f7732e joined (368ba157), J63 and J64 (f34af5ba)

- Merge: two conflicts, both in import lines (`quiver-app/src/app.rs`, `tooltip_popup.rs`); both sides stay, and the edge of the tooltip is the look's. Read against both parents.
- Decided in the merge: `quiver-app/src/window` had 17 files, so Alt+Space and the handle of a window went into `window/window_menu/`. `first_picture.rs` had its own way to that handle and now uses the same one.
- 368ba157: 3383 passed, 0 failed, 48 ignored; fmt, clippy with and without the bridge, layout, deps, ids, machete, Windows with stand-ins, macOS quiver-platform: green.
- J63 (6e868e89): a press ends the tooltip of an element, by either button of the pointer or by Enter and Space, and the pointer has to leave the element before one begins again. That covers "Hide sidebar", More and the menus of rows, which are the system's. The info panel is our own: its button has none while the panel is open. Tests for each way to press and for an open panel.
- J64 (f34af5ba): `AppModel::is_core_missing_on_the_page` decides: `Disconnected`, and any page but Settings and the first launch. The shell draws the disconnected page in the place of the page, which stays alive and keeps its scroll position. Its "Try again" connects again; before, it only read the page again, which couldn't work without Core. The way back is on it where the page has one. The sidebar has the notice and no rows, and the library on the disk isn't touched.
- Went with J64, because nothing can show it any more: the arrow page's own notice that Core is away.
- Not kept over a break: the scroll position of the sidebar's list. Dialogs that were open stay open.
- f34af5ba: 3385 passed, 0 failed, 48 ignored; fmt, clippy, layout, deps, ids and Windows green; the new tests of the shell 100 of 100.
- Not run here: `core/bootstrap.rs` with the new ARROW.md, because the E2E box needs the source of Core. It has to run where Core is.

## CHECKED 4b361fbf (J52 to J62)

- fmt, check-layout, check-deps, check-ids: ok. clippy of the workspace and of quiver-app with e2e-bridge: no warnings.
- Tests of the workspace: 3328 passed, 0 failed, 48 ignored.
- Windows: the workspace with its tests type-checked, and clippy of quiver-app with e2e-bridge, both without an error, with stand-ins for the C and resource compilers. cargo-xwin isn't here, so the real SDK wasn't used and nothing was linked. macOS: clippy of quiver-platform only.
- cargo deny, audit and machete end without an error. deny says nothing about gif, zune-jpeg or zune-core, whose second versions came with resvg's raster-images: `deny.toml` allows several versions of a crate. No exception was added.
- **Not run: the E2E box.** It builds Core from the source of quiver.core, which this session has no access to. It has to run where Core is, best with an old self-installed Core beside a newer bundled one (J52).
- Not tried on a real system: Alt+Space (J55) on Windows.
- J61 (72948253): a row Quiver recorded follows the build, one of the person stays, a switched one counts as the person's. A test for each. The decision log says it that way.
- J62 (72948253): a list that is `null` has its test.
- J56's test for the pointer that leaves was wrong in f35a93f7 and is mended in 4b361fbf. Each half of the mend has a test that fails without it.
- Loops with GPUI's gap held open 5 ms, on 9184c683: settings, remote, sidebar and starting 100 of 100 each.
- J63 and J64 wait for the four look branches.

## J52 to J60 (f35a93f7)

- J52: when no Core answers, both programs are asked with `--version`, at most five seconds each, and are ended after that. The self-installed one runs when both builds are known and its own is the same or higher, else the bundled one; one alone runs unasked. The log names the one taken, where it lies, and both builds. Tests: ten shapes of the line, six pairs of builds, a program that never ends.
- J53: the folder is looked into before the lock is put into it, in `instance::claim`, and the answer goes to the start with the claim. A test starts twice in a new folder in the real order.
- J54: a row of Quiver's own repository is kept whatever its selector, and none is added beside it. Of two rows the one the person added wins; only rows that Quiver recorded as its own are removed. A list that can't be read adds nothing, a list that is `null` is an empty library. The price: a kept `@nightly-rolling` isn't moved to `@stable` by a release, the person switches it.
- J55: Windows makes the menu from a character message that GPUI never lets come. `observe_keystrokes` hears Alt+Space in every window of Quiver and posts the `WM_SYSCOMMAND` the system would. Type-checked only. While a web page has the keyboard, the page gets the key, not Quiver.
- J56: after a press on the button a small move of the pointer asked for the tooltip again; it came half a second later, over the place where the button had been, and nothing drew the window again when the pointer left. Now a tooltip is drawn only while its element is under the pointer and nothing lies over it, and leaving it draws the window again. It holds for every tooltip. Tests: element moved, covered, gone, pointer left.
- J57: `raster-images` of resvg, which brings gif 0.13.3, zune-jpeg 0.4.21 and zune-core 0.4.12 into Cargo.lock. Read from the data in the SVG only, up to 16 million pixels; a file on the disk or another SVG inside is not read. All four formats stay.
- J58: `format_date_here` in quiver-state/src/i18n/format.rs is the one place for a day by the local clock, for Downloads and for an arrow's Settings.
- J59: back, forward, Settings and the console do nothing while a dialog is open, by each of their six keys. Tab stayed inside already. Kept, because they act on the window with the dialog in it: closing the window, quitting, and the macOS menu's minimise and hide.
- J60: `removal_question` reads the rows with `extensions_of`, as the sidebar does. The last version of an app names all its extensions; when another version stays, only an installed one of the removed version is named. Uninstall is as it was.

## J51, the problems of a refusal (00779c00)

- `detail.problems` is read as `{rule, method?, step?, text?}`. Each of the twelve rules has its words in `i18n/en/arrow_page/misfits.rs`, with the method and the text behind it: "Couldn't install Plain Theme: E2E Parent doesn't accept it: it has ports, a step isn't allowed (install: Copy it)". `step` isn't said, the text names the step. A rule this Quiver doesn't know is left out; when none is left, Core's sentence stays. Tests with that shape, one for each rule.
- The tests of quiver-state and its clippy are green. The full checks come with the next points, J52 to J59, which begin now.

## J51, a refusal that an extension stands behind (f2ccd201; its full checks are running)

- An arrow whose update or switch would strand extensions: "Couldn't update E2E Parent: Plain Theme would no longer fit", with the names of the library, in the short line of the banner too. A name the library hasn't is the last part of the address.
- An arrow that is itself the extension (install, update, start, its own method): "Couldn't start Plain Theme: E2E Parent doesn't accept it: themes: no folder". The parent is the recorded one, or the one it extends when it isn't installed. The words after the colon are `detail.problems`.
- Which of the two it is, is told by the arrow: one that has a parent is the extension, any other names its extensions. Core's sentence stays when the detail has nothing to name: no namespaces for a parent, no problems for an extension.
- One place reads the detail, `quiver-state/src/arrow_details/not_accepted`, with a table of nine cases. The banner, the row in Settings, a job that fails with that code on the page and in Downloads take their words from it. A test for each but the row in Settings, which uses the same function as the page. When a failure is told by a toast, because its row isn't shown, it says only "Couldn't update ..." as before.
- The shape of `detail.problems` stands nowhere in this repository. See the question.

J50 with its mended test, 9080eb84: full checks green, 3303 passed, 0 failed, 48 ignored. The test writes only to windows of its own; the properties of the root window are the same before and after the tests of quiver-platform. d2f60803 shouldn't be taken.

## J50, the first window on a real screen (d2f60803; its full checks are running)

- A window is fitted and centred in the work area of its screen less the frame the system draws, never smaller than its least size; on a smaller screen its foot hangs out and its title bar doesn't. For the screen of your report (1280 x 800, taskbar 48): 1200 x 713 of content, with the frame exactly from 0 to 752.
- A saved place: a top above the work area comes down to it, a window that had to be made smaller moves inside, one with less than a quarter in the work area is centred. Otherwise it stays where it was, also partly beside the screen.
- The decision is in quiver-platform/src/placement (`Screen::room`, `Place::of`) with tables of screen, work area, frame and wanted size: 7 first starts, 5 returns, the 9 older cases. Each system's calls are in one file, `windows/space.rs`, `macos/space.rs`, `linux/space.rs`, behind `placement::space_of`.
- Windows: work area of the monitor, frame from `AdjustWindowRectExForDpi`. GPUI puts half of the frame on each side of the bounds, and the edges follow that. Linux: `_NET_WORKAREA` of the shown desktop; the frame is not known before the window is there, so the widest one of the open windows stands for it, none when there is none. Then the foot can lie under a panel by the height of the title bar, and the window manager places the title bar itself. macOS: the visible frame; the title bars lie in the content.
- Tried on Linux in the running app: openbox, screen 1280 x 800, 48 px kept at the foot. The window ends at 752 and its title bar starts at 0. Windows and macOS are type-checked only; on Windows CI a test asks a real monitor.
- Changed: cargo features of `windows` and `objc2-app-kit`/`objc2-foundation` in quiver-platform. No new crate.

The repeats on 9184c683: no test reads a place that was drawn only in an earlier frame. With the gap of gpui's test executor held open for 5 ms: Settings 100 of 100, remote 100 of 100; sidebar and starting are running.

## 7143718d is checked

- Full checks with Rust 1.101.0: fmt, check-layout, check-deps, check-ids, clippy over all targets, clippy with `e2e-bridge` here and for Windows, the Windows type check: green. Tests: 3298 passed, 0 failed, 48 ignored. The test of what the bridge refuses runs only with `e2e-bridge`: passed.
- `make gate` stays as it is.

## J49, the bridge on Windows (7143718d; its full checks are running)

- `os_mouse.rs`, all of it xdotool, is compiled on Linux only, and `main_window` with it, as its only caller is there. Elsewhere `no_os_mouse.rs` stands in its place and refuses at once: `no click at 12, 7 of "Quiver": the bridge has the mouse and the keys of the system on Linux only`. Before, such a call waited five seconds and then said that xdotool is required. No allow.
- docs/e2e.md says it call by call. Work on Windows: ping, tree, find, the waits, state, logs, resize, typing without an id, keys but Return, and a screenshot, which is the whole primary screen. Refused: click, double click, right click, hover, scroll, typing with an id, `ui.key enter`, `os.key`. The same holds on macOS.
- ci.yml: the Windows job checks quiver-app with `e2e-bridge`, all targets, warnings as errors. My own checks have clippy with `e2e-bridge` for x86_64-pc-windows-msvc from now on: green.
- `make gate` is unchanged. It leaves out the other systems on purpose (the head of xtask/src/gate.rs), and on a Mac or Linux the Windows check needs stand-ins for the C compiler, which the repository doesn't have. If it should be there too, say so.
- Only type-checked here; no Windows machine has run it.

## 22e94491 is checked

- Full checks with Rust 1.101.0: fmt, check-layout, check-deps, check-ids, clippy over all targets, clippy with `e2e-bridge` and the Windows type check green; 3298 tests passed, 0 failed, 48 ignored. No dependency changed since 9184c683, where `cargo deny check` and `cargo audit` passed.
- Take this one and not 0fe6048c: there views/downloads/tests.rs had 507 lines and check-layout failed. The tests of the jobs that wait for an app are in tests/waiting_jobs.rs now.

## 9184c683 is checked, 0fe6048c adds a test

- Full checks of 9184c683 with Rust 1.101.0: fmt, check-layout, check-deps, check-ids, clippy over all targets, clippy with `e2e-bridge` and the Windows type check green; 3297 tests passed, 0 failed, 48 ignored; `cargo deny check` ok; `cargo audit` passes with 27 allowed warnings.
- 0fe6048c: `a_wait_under_a_queued_card_keeps_its_end_for_an_app_with_a_long_name` in views/downloads/tests.rs draws Downloads at 1200 and 800 and looks for the cut sentence with " to close" in the text that is painted under the card, as wide as the card and at most two lines high. With `.caption_keeping_end(self.kept_end)` taken out it fails ("1200: the end is lost"). For it the caption's text has a debug selector, which only test builds have. The tests of Downloads are green; the full checks of 0fe6048c are running.
- Also running on 9184c683: the search for places read from an earlier frame, and the tests of Settings, remote, sidebar and starting with the gap in gpui's test executor held open for 5 ms (a copy of gpui outside the tree).

## 082185ea is ready, 9184c683 on top of it is being checked

- Full checks of 082185ea with Rust 1.101.0: fmt, check-layout, check-deps, check-ids, clippy over all targets, clippy with `e2e-bridge` and the Windows type check green; 3295 tests passed, 0 failed, 48 ignored; `cargo deny check` ok; `cargo audit` passes with 27 allowed warnings, as many as before; `cargo machete` ok. The scenarios weren't run, there is no Core here.
- 9184c683, the sentence under a queued card: when it is longer than its two lines, the name is cut and " to close" stays, "Waiting for A Very Long Name Of An Arrow That Goes On... to close". The test measures the very text that is painted: it isn't cut in two lines, it ends with " to close", and three letters more don't fit. Looked at a picture of Downloads at 800 with such a name.
- Redirects: an answer 301, 302, 307 or 308 to a change that isn't sent on is a failure with its status line. Tested in crates/quiver-app/tests/core_api.rs, `a_change_that_is_sent_elsewhere_and_not_repeated_there_is_a_failure` (POST and PATCH through the whole transport against a server that moves them; nothing arrives at the other place). `parse_patch_response` in quiver-state/src/settings/engine.rs says the same for Settings, tested beside it. The transport stays as it is.
- So far clippy and the tests of quiver-ui and quiver-app are green on 9184c683.

## J46, J47, J48 and the review (082185ea; its full checks are running)

- J46 (7e867bda): the two rows for `arrows.auto_retry` and their four texts are gone. Nothing in the tree names the setting any more.
- J47 (0c68d842): at 1200 and at 800 the test measures the sentence with the short name on its own and compares it with what stands on the arrow's page, so it is painted whole, " to close" with it.
- J47, the other sentences of that place, seen in a picture of the page at 1200:
  - In the block: "Waiting", "Downloading", "Paused", "Installing", "Updating", "Switching" and the verbs of a run (starting, stopping, uninstalling). None has a name in it, all fit. The second line has a percentage, a size or the title of a step; the title comes from Core, is cut after about 24 letters and is whole in the tooltip.
  - A job waits for its turn with the word "Waiting" and its size. The only reason with a name is the app that has to close.
  - A job that failed or was stopped says so in the line above the buttons, not in the block: "Couldn't update: The checksum of terraria-se...". The start of it has no name and fits. The reason is a sentence of Core's, so at 1200 a long one is cut at the end, and the whole line with the arrow's name is in the tooltip.
- J48 (082185ea): on a card such a job says "Waiting". A badge begins after the icon at the earliest, 6 px beside it, whatever its words are. In the queue of Downloads the whole sentence stands under the card, on up to two lines, and in the bar of the current job as before. Test: 15 cards, one for each state and each kind of job, a method that runs, and a count; each badge is beside the icon at 190 px, the narrowest a card gets, and whole at 202 px, its width in a window of 800. In GPUI's tests each letter is 0.6 em wide, wider than Inter, and there "Needs attention" is 5 px too wide at 190; in the app it is 123 px wide and has 132. Looked at pictures: the library at 1200 and 800, Downloads at 1200.
- The separate review read the merges and own commits since the arrow's page. Right and mended: the arrow's page and Settings named the app a job waits for only by the exact spelling of its row, the cards by the row that is shown; now by the same rule (2dac7b86). The leftovers of `auto_retry` are J46. Its count of 16 files in `quiver-state/src/downloads` has page_tests.rs in it; without tests it is 15. It found nothing lost in the conflicts; it did not compare the bodies of the tests in the large merges. Its first finding is the open question.
- Settings', remote's, sidebar's and starting's tests on 5029e48b: 100 of 100 runs each.

## The points after the join (2bdf0156; its full checks are running)

- libc (eb77a513): the vendor folder and the patch are gone, xattr 0.2.3 comes from crates.io, libc is held at `=0.2.189`, the newest that still has `ENOATTR` (0.2.190 is the first without). No crate in Cargo.lock asks for a newer one, so no other version moved. `cargo deny check` ok, `cargo machete` ok, `cargo audit` passes with 27 allowed warnings, as many as before, none for libc or xattr. Nothing else named the folder.
- J45 (b8bad400): the workspace says `GPL-3.0-only`, quiver-theme and quiver-ui `GPL-3.0-only AND MPL-2.0`; deny.toml allowed both already and needs no change. The README names the two folders and their license. Looked for more of the port outside them: the pictures of the textures are only in `gradient/texture/images`, and no test, example or other file of the two commits that brought the port in lies elsewhere without being Quiver's own. `CubicBezier::ZEN` in quiver-ui/src/motion is four numbers of a curve, not a ported file. I can't compare with the source itself from here.
- `quiver-state/src/downloads` has 15 source files again: `heard_jobs.rs` is `heard_jobs/mod.rs` (b374decd). No other folder has more than 15.
- J44 (434f13ae): the demo data, the developer page's tests, the walk with Tab and dto/config.rs don't name `arrows.auto_retry` any more. The scenario core_settings.rs changes `search.per_provider_limit` and the switch "Register arrows" (`manifold.fletcher.enabled`), and scrolls to the number, so that its row is in the window with the rows of an older Core above it too. The scenario was compiled, not run: there is no Core here.
- A Core that can't switch (f276268b): the button went already, the sentence didn't say why ("Couldn't switch Game: 404 page not found"). Now: "Couldn't switch Game: Quiver Core on this host is too old". `Host::ask` answers `Error::OldCore` for every route the host doesn't know, so pause, resume and the like say it too. Test through the dialog of Settings: the sentence, and that the choice of a version is gone.
- J43 (2bdf0156): the block of a wait takes the room up to the next button, at most what its sentence needs. When the name can't fit, the name is cut and " to close" stays: "Waiting for A Very Long Name ... to close". The same rule holds in the bar of Downloads and in the badges of the cards, which have too little room for most names. Tests on the bounds at 1200 and 800, in the kit, on the page and in Downloads. Looked at pictures of the app at 1200 and 800: the arrow's page with a short and a long name, Downloads, the library.
- The other sentences of that block, at 1200 and 800 (its width is the same at both): the stages and verbs fit. The title of a step comes from Core and is cut after about 24 letters, its whole text is in the tooltip. The name of an arrow's own method is cut from about 18 letters. A failure isn't said in the block but in the line above it, and no wait for the network is said there. Left as they are: a block that grew with each step would jump.
- Seen beside it and left: the long badge of a wait lies over the arrow's icon on its card.

## Settings 4a5ba4cf (fa2df0f5) and end-to-end ec5c99fc (5029e48b)

Checked together on 5029e48b with Rust 1.101.0: fmt, check-layout, check-deps, check-ids, clippy over all targets, clippy with `e2e-bridge`, the type check for x86_64-pc-windows-msvc: all green. Tests: 3289 passed, 0 failed, 48 ignored. Tests with "settings" in their name: 100 of 100 runs, four processes at a time; remote, sidebar and starting are running.

Decided in the conflicts and with them:
- `downloads/host_downloads.rs` and `store.rs`: the hearing of jobs is Settings', `waiting_for` and the page's texts stay.
- `heard_jobs.rs` keeps the jobs of the queue and the newest one of each row; it forgets nothing while the queue is empty. Tests for both.
- The decision log says where `is_same_as` differs from Core for two releases of one commit, and why. The sentence about repeating a run that stands still is replaced by what `TestWaker` does; every waiting test goes through it.
- Nothing of the trial line of 1e0977c4 is in the joined tree.

Next: the answer 404 to a switch, J43, J44, the 16th file in `quiver-state/src/downloads`, the vendor folder. libc 0.2.189 still has `ENOATTR` as well (0.2.190 is the first without), so the hold is on 0.2.189; no crate in Cargo.lock asks for a newer one.

## J39, J40, the end-to-end scenarios (13b77cbe), Rust 1.101.0 and the two of Windows

The state for CI is d8d87164. Full checks there with Rust 1.101.0: fmt, check-layout, check-deps, check-ids, clippy over the workspace, clippy with the e2e bridge and the Windows type check green; 3267 tests passed, 0 failed, 47 ignored (the scenarios are ignored outside the box). Before this Rust 1.97.0 was in use here.
- Lint: the error of a channel that doesn't open is boxed (`core_events.rs`). 1.101.0 names nothing else.
- Windows, the closed port: a time that is over before the request was on a connection is `Error::Connect`, for `request` and `request_stream` alike, from one place (`failure_before_an_answer`). The body of the request marks when hyper writes it to a connection. The test uses a listener that never accepts: over https the handshake never ends, so there is no connection, and over http there is one. Not kept: a POST that Core's own server answers with 307 or 308 and that has a body is no longer sent on, because reqwest can't copy such a body. No test and no route of Core uses that; say so if it should stay.
- Windows, the half: `rgb.rs` rounds up what is within 1e-9 of a half. The two cases stay, and one is really below the half.
- Xvfb starts anew when its last client leaves and refuses a connection made just then. quiver-platform's tests failed in 76 of 300 runs for that, and in none of 300 with `-noreset`. ci.yml and CONTRIBUTING have the flag.
- J39: a stop that failed goes before the standing line of a lost process and gives way to it when it is closed; without a failed step it gives no reason. Tests in `page/tests/lost_process.rs`, for a row that is running too.
- J40: `waiting_for`, one key of text (`downloads.waitingFor`) for the Downloads page, the arrow's page, its card, and an extension in Settings. The row in the sidebar has no words about a job, and an arrow's own window shows the state of the arrow and not its job, so nothing changed there. A long badge is cut at the edge of its card. Bounds are tested on the page and in Downloads. J43 changes the block of the page.
- End-to-end 13b77cbe, merge 01334556: windows' way of finding a window on X11 stays. `parent/arrival.rs`, `process_windows.rs`, `Error::ProcessWindows` and their entry in the decision log are gone.

## The windows of arrows (198a9091, 3c25c252, 400fcb7c), with J18, J41 and J42

Merges 982714ae, 9511aedf and 452f245e. The checked state is b810579e, which holds them and J18, J41, J42. Full checks there: fmt, check-layout, check-deps, check-ids, clippy and the Windows type check green; 3291 tests passed, 0 failed, 1 ignored. Clippy with the e2e bridge: green on cdb72b88.
- Repeated: the whole app 6 of 6, `remov` 100 of 100, `hosting` 100 of 100, `gtk_alert` 200 of 200 with an X server for each process. With four processes on one X server `an_alert_takes_the_focus_only_when_its_own_window_has_it` failed 4 of 100: it asks that server for the focus, and the four took it from each other.
- Not run: the scenarios with a real Core, so also not arrow_window and arrow_apps with their repeats. See the first open question. Whether `BadWindow` still ends Quiver is therefore not seen here.

Decided in the conflicts:
- J18: the windows' way is the one owner. `OpenAlerts` keeps one alert for each window. `ask_first` gives an `OpenQuestion`; withdrawing it ends the alert of its window, on macOS, on Linux, and now on Windows too, where `QuestionEnd` presses Cancel in the task dialog (type-checked only, never run). An answer that comes after that neither goes ahead nor ends the next alert of the window (tested).
- J18: Settings withdraws what it asked however it closes. The dialog is kept when it is closed by hand, and its question outlived it before (`settings_closed_by_hand_take_their_question_along`; fails without the change).
- "One question in all of Quiver" is "one alert in each window" now. Questions about removals still wait for their turn.
- `X11Windows::remember` runs in the closure that builds the window, before `Standing` reads the place. `parent/arrival.rs` and `x11_lookup.rs` are gone.
- Toasts: the windows' time of a toast, with the sidebar's and the page's kinds.
- An arrow's window that goes tells the end-to-end harness (`state_changed`) and leaves its pump to the windows' own way.
- J41: `PointerWatch` says whether the pointer is in the window. Quiver installs it on Windows; a test installs its own on every system (`a_peeking_sidebar_stays_while_the_pointer_is_seen_in_the_window_and_goes_with_it`). Without one the shell relies on the event of leaving, so the four tests don't depend on gpui's test window any more. That they pass on Windows is for CI to say.
- J42: `--no-fail-fast` in both.

## Settings, the newer commits (0be02c42)

Merge b4a4ddc8 (parents b1204202 and 0be02c42). Full checks on b4a4ddc8: fmt, check-layout, check-deps, check-ids, clippy and the Windows type check green; 3178 tests passed, 0 failed, 1 ignored. Settings' tests 20 of 20.
- `keep_the_run_of_the_job` is gone. The listener of last returns puts the run of a failed job, and of each dependency that failed, where Settings reads it. Two tests in `views/settings/core/failed_jobs.rs` run with the real listeners: `a_job_that_fails_at_a_step_reads_its_run_and_takes_it_along` and `a_dependency_that_failed_is_told_with_the_reason_its_own_run_gives`.
- `run_failure.rs` and `notice/of_job.rs` stay as the page has them; only the look for the newest failed job is public now.
- The tests that Settings moved to `sending.rs` and `failed_jobs.rs` are there once.

## The console (39d95c0c)

Merge 85dcf7fe (parents 51fe9357 and 39d95c0c), then b1204202, which mends the id in `arrow_window.rs`. On 85dcf7fe: fmt, check-layout, check-deps, clippy and the Windows type check green, all 3133 tests passed; check-ids named `sidebar.tab.home`, mended in b1204202 where check-ids passes. The step of the doc tests broke because I changed the tree during it, so the whole run that counts is the one on b4a4ddc8, which holds this merge.
- Repeated: the whole app 6 of 6, `console` 60 of 60, `another_host` 300 of 300.
- The scan for tests that pass on an old frame, on b4a4ddc8: 1037 tests that draw, and none of the console's reads an old frame. It names one, `a_dependency_keeps_its_settings_when_the_library_is_read_without_it`, which opens three windows one after the other, and the scan counts their frames together, as with the one named for motion.
- The keyboard: the console remembers where it came from with `CameFrom`, and gives it back to what is left, so a control that went meanwhile hands over to its place. Its own way is gone. A line is pressed with the pointer only, so `presses.rs` has nothing to do there.
- The texts of the console are its own way, unchanged. `unicode-segmentation` is a dependency of quiver-state only.
- Of the two tests about one name on a card `one_name.rs` stays.
- A fault that only came with the merge: an app whose Remote control is off goes back to its own host. Two tests of the console changed the host with it off and failed in up to half of their runs. They have it on now, as a person would.
- `demo_services` takes the builder of a runtime, for the console's tests that need one worker.
- A stream that can't be opened is logged without what Core said and without its query.

## Motion (6fda2fe6 and 89513f4e)

Merges 1bafa048 and 51fe9357. Full checks on 51fe9357: fmt, check-layout, check-deps, check-ids, clippy and the Windows type check green; 2993 tests passed, 0 failed, 1 ignored. The app's tests in full six times more: 620 passed each time; `gtk_motion` failed in those six runs only because that loop had no display (it passes in the full checks, which have one). The scan for tests that pass on an old frame: none. It named one, `a_reset_pressed_twice_leaves_the_switch_beside_it_alone`; its ring is drawn in the last frame of its own window, the scan had counted a frame of the window before it.

Decided in the conflicts:
- J25: a flight asks for less motion through its `Moment`. Nothing takes off, and nothing flies on, with less motion.
- A picture out of view starts no flight; standing in for one was already refused.
- The keyboard's place has one owner, `style/tab_place.rs`; the sidebar's and the page's own mends are gone, their tests stay. The buttons of the banner in Downloads carry the id of their job, so the keyboard on Cancel isn't on the Cancel of the next job (test). The page's main button, the job's buttons, the rows of extensions and Follow have ids that say what they do. The dialog that asks before a removal is a new view for each question.
- `presses.rs` holds for every control; the sidebar's own release of a key is gone.
- `CutShort` and `truncate()` are `CutText` in the page, the lists and the sidebar. `wrapping_box` and `run_failure.rs` are the page's.
- The runtime of the app's tests stays the one that wakes its test; motion's tests await it.
- Both sides had made `TryFailure::kind`; the page's words and one test stay.
- 21:15Z: the drawn test of a lit tab in the sidebar is back (`the_tab_of_the_page_is_drawn_lit_in_the_sidebar`, with the console merge).
- Not in it yet: `keep_the_run_of_the_job` comes with the newer Settings.


## The sidebar, joined
07d419bc (parents 395df091 and 75f44a7d), 7f4b5b1d with what that merge needed, bf19e57d (parents 7f4b5b1d and 4f331935), and 1b02fa34, which changes one test.
- Full checks on bf19e57d: fmt, clippy with -D warnings, check-layout, check-deps, check-ids: passed. Tests of the workspace: 2816 passed, 0 failed, 2 ignored. Type check for x86_64-pc-windows-msvc with stand-ins for the C tools: passed, nothing run.
- The scan for tests that pass on an old frame, on 1b02fa34: every test that draws ran, 817 passed, and none reads a box that the last frame didn't draw. By reading, one could have been met by an earlier frame: the light of a tab in `sidebar/modes.rs`. It now sees a tab light up (1b02fa34).
- `the_manifest_is_read_when_it_is_first_looked_at`: 2400 of 2400, eight at a time, no hang. So it is what a lost wake-up would do, which each test app here is woken from; I didn't see it hang on the other branch.
- Repeated: `sidebar::parts::drag` 100 of 100, all with `remov` in their name 100 of 100, `arrow_page::settings_dialog` 60 of 60, the whole app 6 of 6.
- A run on 7f4b5b1d hung in `each_row_left_on_the_page_is_asked_about_once`. That was my change and no flake: a row without a state offers no removal since then, and the test's rows had none. They have one now.
- Nothing was seen on macOS, Windows or a real screen, only under Xvfb with software rendering.

### What was decided in the conflicts
- Removals: `starting/removing.rs` and `removals_under_way.rs` are the sidebar's. The two buttons in Settings of an arrow and a row dropped on the page are the only ways to a removal, and all three go through that record. A failure is told by `show_failure` alone.
- The question about a removal is one thing now. It waits for its turn as the sidebar has it, and goes away with its arrow as the page has it, also for a row that was dropped (`removal/withdrawing.rs`). Settings withdraws all that it asked, also one that still waits. Tested: a withdrawn question is left out, and the one after it comes when the one before goes away.
- `RemovalEnd` of the sidebar and `TryEnd` of J28 said the same, so `TryEnd` stays.
- `store/arrows_state.rs`: both sides. A fault that only came with the merge: here a row can wait for its state and says "absent" until then. The sidebar took that as uninstalled. Such a row ends no uninstall now, doesn't take its question away, and offers no removal. Each is tested.
- `listeners/`: both sides. The two reads don't chase each other, by reading the code: a `removed` frame shows the rows it has and reads no library, only a removal that Core accepted asks for the library, once, and only while the row hasn't told of it. Neither what the end of that read does nor the look whether the arrow has left asks for the library again. No test counts it.
- `views/remote/actions.rs`: the only change here was the `.await` of its two tests. What they test is in `model/host_changes.rs` (`a_host_that_cannot_be_removed_is_told`) and `views/remote/tests.rs` (`a_press_goes_to_a_host`), which await now.
- `views/settings`: the sidebar's, `parts/` is gone. Its tests await.
- `app_model.rs`, `history.rs`: both. `open_card` keeps to the first launch as `navigate` does. The card of the first launch opens its page without a flight, as the sidebar has it.
- `progress_block.rs`: one line in the middle as here, cut with the sidebar's `cut_short`.
- `macos/alert.rs`: the sheet that can be ended from here, `Question` from its new place. The task dialog of Quiver on Windows can't be ended from outside, so there a withdrawn question stays and its answer does nothing, as before. J18 changes that.
- `open_card` keeps to the first launch: tested by a card that is in view and doesn't fly. The test fails without the guard.
- The tests of 4f331935 are in `invoke/starts/tests/run_values.rs` and `tries/try_end.rs` here.
- `decision-log.md`, `e2e.md`: both sides.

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
The merge of motion has begun. J18 waits for the windows, J25 comes with motion. Only 2f89d5cd of motion was cherry-picked (2f2e430b).
