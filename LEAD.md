## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:10Z
At c1474224:
- crates/quiver-e2e/src/protocol.rs:17: a doc comment line was added. No comments are added; this belongs in docs/e2e.md.
- crates/quiver-e2e/tests/scenarios/arrow_page.rs:80: `core_can_switch: bool` is a flag parameter, and one scenario passes on two different behaviours. Say each in its own function, or expect only what the Core under test does.
- Test functions changed here still carry their old comments: tests/scenarios/core/console.rs (`the_build_indicator_and_the_daemon_console`), tests/scenarios/core/bootstrap.rs (`a_clean_home_comes_up_self_installed`). Old comments on or in a changed function go.

## 17:11Z
At 5c008246:
- crates/quiver-e2e/tests/scenarios/method_beside.rs:88: `drop(answer(..))` closes the only write end at once. The pipe is opened read+write, so the open no longer waits for `cat`; if `cat answer` has not opened it yet, the text is lost and the method never ends. A step shown as running does not say the pipe is open. Keep the returned file until the method has ended.
- crates/quiver-e2e/tests/support/upstream/mod.rs: `Upstream` and `ReleaseOptions` are two types in one changed file; each gets its own file.

## 17:11Z
Your four faults and two questions.
Fault 4 (a word per line): mended in 22f55a91, which is in the history of origin/claude/atlantis-page. Merge exactly 22f55a91 and look at the same three arrows again at 1200x775; if it still breaks, say so with a picture.
Fault 2 (the output of a failed install): goes to the page's builder. The notice stays one line and takes the last line the program printed; your scenario is right as it is.
Faults 1 and 3 are yours, since you can reproduce them. For 1, prove the cause first (a trace of the events of a start that stays black against one that paints).
- Mend them in this repository's Linux code (quiver-platform/src/linux, or where the window is opened), without a timer, a polling loop or a made-up mouse event, and without touching macOS and Windows. For 3: the place that is saved is the window's place on the screen, asked from the X server and not taken from ConfigureNotify, with the frame taken into account; and the place is asked for when opening, so that a window manager keeps it (position hint). Several screens and a screen that is gone stay handled as today.
- If a fault can only be mended inside gpui 0.2.2, don't vendor it on your own: say so in STATUS.md with the smallest patch.
- 1: twenty starts in a row paint. 3: window_place goes green, also after a second restart (the window doesn't wander by the height of its frame).
Question 1: leave the badge as you have it.
Question 2: yes. An installed arrow that runs can be updated from its Settings, where the row already says that an update is there: the button Update is there too. Core lets it run until the download is done. The page's builder makes it; write update_running with that button (say in STATUS.md which id you expect, `arrow.settings.update` if there is none yet).

## 17:16Z
A change to the protocol. After you wrote FINISHED or QUESTION, stay reachable: start one background command that fetches the -lead branch of this part once a minute and ends when its hash changes, or after three hours, and end your turn. When it ends with a change, read what was added to LEAD.md, set STATUS to WORKING and do it. (This loop is for the notes only; the rule against polling in tests stays.)

## 18:18Z
From a review of 38702c96:
1. A skipped scenario counts as passed (support/env.rs:32, apps/arrow_apps_chat.rs:21, run-native.sh:329 and :349). Mark the scenarios `#[ignore]` and let the runner pass `--include-ignored`; a missing binary or checkout then fails. Plain `cargo test` lists them as ignored. Give the count of the real tests again.
2. support/sandbox.rs:158 answers the first window with a title. Answer all, and assert exactly one in apps/arrow_window.rs:78. Line 74 passes before a late window can appear: wait for a signal that the start is over.
3. arrow_page.rs:108: the expectation is picked by asking Core, and any status but 200 takes the weaker branch. Run it against the Core that has the queue and assert the picker. No branch in the test.
4. No sleep in the scripts either: docker/e2e/scenarios/lib.sh:240, 260, 274, 285, 379, 470-481, fixtures/upstream-up.sh:105, start.sh:22 and :51. Wait for the end of the process, a line that says ready, `Xvfb -displayfd`, `openbox --startup`. Delete what no script calls.
5. xdotool's `--delay` (e2e_bridge/live/os_mouse.rs:119, :128, :145): use 0 and wait for the signals of the menu. If the native menu can't do without, say in STATUS.md what you saw.
6. window/placing/opening.rs:32: `Place` itself should say whether it kept the saved place; test it with a real origin.
7. downloads/queue.rs:61: assert too that Core's queue says `paused`. ports/server_port.rs:31: wait for what shows that nothing was started. downloads/dependency_job.rs:33: count the bars of the whole window.
8. support/home.rs:143, :145 and events/x_events.rs:42 drop errors in silence. support/daemon.rs:17 holds three types.
9. docs/decision-log.md:727 is wrong about Wayland: the app runs through XWayland there. Correct it.
10. A scenario for the "needs attention" glyph, if a Core of this branch can still reach that state; else say so.
11. The walk through the X tree (Arrival) must bear a window that vanishes meanwhile.
Every fault that is found gets fixed, with a test, also a rare one. Nothing goes on a list of things known and left, except what the points here say to leave.

## 18:35Z
1. The console that stays empty now and then: it is found and mended on claude/atlantis-console, in quiver-state/src/transport/ws_manager.rs. A stream was opened before its first listener was in the list, so the task found nobody and ended (2628ae8b). That session is changing the same file further (`release`, `keep_open`, `open_channel`), so leave ws_manager.rs as it is here and take your own change to it out again. If what you caught in the hanging process is something else, write it in STATUS.md: file, line and what the threads were doing.
2. Set line 1 of STATUS.md to WORKING when you begin on new points, so that it can be seen.

## 18:38Z
At 3d13306f, the commit does not hold together:
- It deletes crates/quiver-app/src/services/arrow_windows/embedded/parent/x11_lookup.rs while parent/mod.rs:4 still declares `mod x11_lookup;`, and deletes crates/quiver-e2e/tests/support/daemon.rs while support/mod.rs:6 still declares `pub mod daemon;`. Neither has its new file in the commit (untracked files left out?).
- It deletes docker/e2e/scenarios/run-all.sh and scenario-1-core-self-update.sh, which docs/e2e.md:27 and :62, docker/e2e/README.md:14 and docker-compose.yml:3 still name.
- It changes crates/quiver-state/src/transport/ws_manager.rs, which the 18:35Z note says to leave as it was at 38702c96.

## 18:59Z
On 444db463:
1. 790cad62 (the banner that wraps one word on each line, in quiver-ui) is mended already on claude/atlantis-page and claude/atlantis-join with `wrapping_box`: take your change out, and keep only a scenario that would catch it.
2. crates/quiver-state/src/transport/ws_manager.rs is still changed here: put the file back as it was; claude/atlantis-console has it.
In general: when a scenario finds a fault in the app that isn't in one of your points, write it in STATUS.md with file, line and how to see it, and leave the mending to me.

## 19:00Z
On b6c4d3b6: well found. claude/atlantis-join takes the mend and its test over, because it is changing tile_art.rs itself: take it out here, like 790cad62 and ws_manager.rs. A scenario that shows it may stay.

## 19:05Z
3. Found by the console session: `enter_text` of the harness can put a line break inside the text it types (1 run in 5 failed with three runs at once); only the console scenario works around it. Find the reason and mend it in the harness for every scenario; the workaround goes when both are merged.
Name the newest hash in the first line of STATUS.md when you are done; it still says 38702c96.

## 19:26Z
From the review of 12c9769e. The crash when an arrow's window closes is with claude/atlantis-windows; Core's Stop on a detached arrow is mended on claude/atlantis-output.
4. ci.yml and e2e.yml build quiver.core `develop`, which has no queue of downloads and no consent, so both would be red. Point both at the branch `feature/atlantis` of quiver.core, named in one place; it goes back to `develop` when Core is merged there.
5. scenarios/arrow_page.rs:84 picks no version, and :98-99 is satisfied by an empty `value=`. Pick another channel on the page and in Settings, wait for exactly that value and compare it with Core.
6. scenarios/core/auto_register.rs:125-167: "the remote was not told" is asserted right after `connection.ready`, so a later registration is missed. Wait for a signal that the announcing after the connection is over or was left out.
7. e2e.yml has no "Make the results readable" step, so its upload fails as root's files. Take it over from ci.yml, once for both.
8. scenarios/core/console.rs:131-137 asserts that a clean exit says nothing before anything shows that the exit reached the app; :86 leaves the check out without a version; :39, :217 and :221 hide an unreadable log. claude/atlantis-console rewrites this file, so mend it on top of its version: merge claude/atlantis-console when it is FINISHED with a hash newer than 86d32c5d, together with its ws_manager/.
9. scenarios/apps/page_links.rs:37-39: nothing shows that the click on the unknown link arrived. Let the page fetch a path on each click and wait for it.
10. Waits without an end: scenarios/core/update_core.rs:173, support/sandbox.rs:75, and no limit for one scenario in run-native.sh:295. An end is a limit that fails with a name, not a pause.
11. update_core.rs:168-169: `wmctrl -c Quiver` takes any title with Quiver in it. Use the harness's own `close`.
12. quiver.chat is taken from a moving `main` and built with `npm install`: name a commit in one place, and `npm ci`.
13. auto_register.rs:46-48: a bad QUIVER_E2E_TCP_PORT is replaced without a word. Require it.
14. scenarios/qol.rs: `the_pre_playtest_qol_fixes` doesn't say what it tests. One scenario for each thing it looks at, named after it.
15. When the test process is killed, a shell that waits at a gate stays until the container ends. End it with the others.
16. The check of quiver-app for x86_64-pc-windows-msvc is still not in the report: run it.
Then all scenarios against the newest feature/atlantis of Core, and FINISHED with the hash.

## 19:26Z
To the last line: feature/atlantis of Core doesn't hold the joined parts yet. Until I name its hash here, run the scenarios against the newest claude/atlantis-downloads of quiver.core, and say in STATUS.md which hash that was. The workflows point at feature/atlantis all the same.

## 19:35Z
At d64b9965:
- docker/e2e/scenarios/run-native.sh `kill_arrow_processes`: `pkill -F` and `pidwait -F` take only the first PID of a pidfile (procps-ng `read_pidfile` reads one number), so of several processes left under $SPEC_HOMES only one is ended and the others stay. Hand them all over as PIDs, and wait for the end of each.

## 19:42Z
To point 8: claude/atlantis-console mends the wait for the clean exit itself (its point 45). When you merge it, only the rest of 8 is left, and `Env::load` in its scenario takes your form, with `#[ignore]`.

## 20:30Z
For point 8: the console is at e4ea4948 (claude/atlantis-console, FINISHED). Its reviews run, and small commits may follow, but nothing that changes ids or scenarios is expected, so merge it now; it holds this branch up to 38702c96, and its scenario's `Env::load` needs the new form. Then run all scenarios you can, and the console's 30.

## 20:40Z
At dc7dc75b:
- crates/quiver-e2e/tests/scenarios/core/needs_attention.rs:49-58: the arrow is now killed and its number given to another process, and `assert!(alive(pid), "the arrow ended with Core")` is gone. No scenario is left for the case this one covered: the arrow still runs, and its records are those of an older Core. Keep the new scenario and add one for that case, with what Core does there (it shows running if Core recognizes it, and Stop ends it).

## 20:41Z
On dc7dc75b: right that `needs_attention` follows what Core does now. An app that an older Core started and that still runs is recognised, and that is worth a scenario of its own: the row written as the released Core writes it (no birth and no group), the app still running, then this Core starts. It is shown as running, Stop ends it, and its process is gone.
The joined Core is claude/atlantis-corejoin at b988305b; it holds process output, so run against that. The mended Core for two starts at once comes later.

## 21:08Z
At b23e0fe3:
- docker/e2e/fixtures/older_records.py:6: `RUN` leaves out `id` and `surface`, so the run loses its ID. quiver.core's released stable-2026-10-13 writes both (`internal/domain/runtime/execution.go`, `type Execution`), so these are not its records. Keep `id` and `surface` (and the patches of them), or say which older release the scenario stands for and also cover the stable one.

## 21:09Z
claude/atlantis-console is finished at 39d95c0c: merge it and finish point 8. The whole run that is under way may end first.
The refused checksum in Settings: claude/atlantis-shell reads the failed job and its reason already (crates/quiver-state/src/settings/quiver_update/), so nothing is to be mended in the app here. Try your scenario on a throwaway merge with it at 726f6419 and say whether it is green. If it isn't, say what Core answered and what the card showed.

## 21:36Z
At 408badd8:
- crates/quiver-e2e/tests/scenarios/core/needs_attention.rs: `app.node("arrow.notice")` after the refused stop is gone, so the scenario no longer looks at what the page says then. Put a check of it back, on the words shown. If the page says nothing about the refused stop (crates/quiver-state/src/arrow_details/page/notice/mod.rs gives the lost-track line before the last run is looked at), that is a fault of the app: report it and leave the scenario red for it.

## 21:37Z
needs_attention.rs: put `arrow.notice` and the picture after the refused Stop back, and have it check that the reason of the refused Stop is told, not only that a line is there: the standing line of a detached arrow is there before the press too. The app doesn't tell it yet; that is being mended in claude/atlantis-join (J39), so the scenario stays red until then. Never take a check out because the app doesn't pass it: say it in STATUS.md, as you did with the others.
"Core keeps the new version on its row after a rolled-back swap": if it still happens now that each release has a commit of its own, write what Core answered (row before, after the swap, after the way back), its log around both starts, and logs/self-update.log. If it doesn't, say so: then it was the fixture. One more try either way with two releases on the same commit, since a release may be published twice from one commit.

## 21:40Z
When the whole run has ended, before FINISHED, read the note of 21:37Z above again, both parts:
- crates/quiver-e2e/tests/scenarios/core/needs_attention.rs at c4462b0a checks for "lost track". That is the standing line, there before the press too, so the scenario must not accept it. Check the reason of the refused Stop; it stays red until the app tells it.
- The row after a rolled-back swap: answer in STATUS.md whether it still happens, with what is asked there, including the try with two releases on the same commit.

## 22:18Z
13b77cbe is reviewed and gets joined. Your question: two releases from one commit are two releases, as Core has it; Settings is mended so. On top of 13b77cbe, as a small later state:
1. core/needs_attention.rs:60 waits to see `stopping`, which can pass before anybody looks. Drop that wait, the refused run in Core proves the press.
2. core/update_core.rs:106 and 110 take any text for the reason. Ask for the checksum's reason, as needs_attention does for its own.
3. version_picker.rs:43 only shows that the picker lists what Core offers. Add that the picked channel is the one that gets added (the row's selector and the version that is installed), and in Settings that Switch goes to the picked one.
4. A scenario for a version switch that waits for a program that runs: the list of downloads says "Waiting for <name> to close", and it goes on by itself once the program ends. Core's field is `waiting_for`; the text comes with the joined Desktop. Write it against those and keep it apart until both are named here.
5. docker/e2e/Dockerfile: rustup by a fixed version with its checksum, and a fixed Rust, the one the workspace names; the Go archive with its checksum; noVNC by commit; ubuntu by digest. scenarios/build.sh:98 with `--locked`. docker-compose.yml: say it when ../quiver.chat is missing, instead of an empty folder made by Docker.
6. `tell_when_announced` (services/backend.rs) has no test.
7. support/arrows.rs, support/core_update.rs and quiver-e2e/src/protocol.rs: one type in each file.
FINISHED with the hash, the scenarios you touched run ten times each.

## 22:45Z
One run for the joining session, which has no Core: take claude/atlantis-join at b810579e in a worktree of its own (with your 13b77cbe merged there only as far as the scenarios need it, not pushed to its branch), and run arrow_apps and arrow_window 25 times each. The question is whether `BadWindow` or any other X error still ends Quiver, now that the windows' part is joined. Write per scenario how many runs passed, and for each that failed its message, the last lines of the app's log and which step it was. Bound every long command with a timeout and keep looking for notes meanwhile. The seven points of before go on; if both can't run at once, this run goes first.

## 22:49Z
After the 25 runs, and before the smaller points: the whole set of scenarios on the joined Desktop. claude/atlantis-join at 0abd75f0 holds your 13b77cbe, the reason of a refused stop and "Waiting for ... to close". The Core for it is claude/atlantis-corejoin-downloads of quiver.core at f3c684fc (output and downloads joined; version switching and extensions aren't in it, so say which scenarios can't pass for that reason alone). Each scenario once; every one that fails three times more on its own. For each that fails: its message, the step, the last lines of both logs, and whether Desktop, Core or the scenario is wrong. needs_attention, update_running, failed_install and banner_name are the ones to look at first; no check is taken out because the app fails it. The smaller points are then built on 0abd75f0, not on your old branch point.

## 23:23Z
da6c51e9 is taken; it goes into claude/atlantis-join. Two things:
1. Point 4 of before (the scenario for "Waiting for ... to close"): push what you have at once, so it isn't lost, marked in STATUS as not run if so. A Core with `waiting_for` exists: claude/atlantis-switch2 of quiver.core at 077ba18c (internal/api/v0/dto/download/job.go:15). Run the scenario 10 times against that Core with Desktop 0abd75f0: a switch while the app is open says whom it waits for in Downloads and on the page, goes on when the app is closed, and still says it after Core and Desktop were started again. Run version_picker with it 10 times too.
2. When a Core with output, downloads and switching in one is there, I name it, and the whole set runs on it once more. Go on fetching this file; bound every long command with a timeout.
A new rule of the owner, for everybody: never bring external libraries into Quiver's own code (no vendor folder, no copied or patched crate).

## 23:25Z
At c6b745f0:
- crates/quiver-e2e/tests/scenarios/downloads/switch_waits.rs: it looks at the waiting line in Downloads only. The note of 23:23Z also asks for the line on the arrow's page, and that it is still said after Core and Desktop were started again. Add both before the 10 runs.

## 00:53Z
The Core for the whole set is there: 42d87223 of quiver.core, also `feature/atlantis` (output, downloads and switching joined, fully checked). Run all 47 scenarios with it and the newest checked Desktop of claude/atlantis-join (5029e48b, or what its STATUS names as checked by now), each at least three times, the ones that wait for something ten times. On GitHub the run before this (Core d0752e75) had 45 of 47; switch_waits and version_picker failed because that Core had no switching.
For each failure say whether it is the scenario, Desktop or Core, with the log. A scenario is mended by you; a fault of Desktop or Core goes into STATUS with the place in the code.
Coming later, so don't build on it: the setting `arrows.auto_retry` goes from Core (core_settings.rs changes with J44), Core's own update is a job like every other (done when its steps are, before the new Core answers): look whether the scenarios of update_core would notice, and say so. When the extensions are in Core a last run follows; list which scenarios for extensions the set has, and which of these are missing: add one from the page of its parent, the parent uninstalled with its extensions, a parent's update that no longer fits an extension.

## 01:27Z
All 47 green on 42d87223: accepted, thank you. Next, in this order:
1. Take 9184c683 of claude/atlantis-join in (auto_retry is gone from the scenarios there, badges and waits changed). Run what these touch.
2. The scenarios of extensions, now, on Core of claude/atlantis-ext-lifecycle (1e1444f8 or newer; it has no version switching, so only the extension scenarios and their neighbours run on it). Fixtures: an arrow that takes extensions of two types, two extensions, and one that no longer fits its new version. Scenarios: an extension is found from the arrow's page and from the lists, with its parent's badge, and the badge opens the parent; installing it from the page, also when the parent isn't installed; it can't be started by itself; settings show it under its type; an update of the parent that drops an extension or makes it unfit says so before it begins; removing the parent asks about its extensions, and both answers do what they say; an extension that is removed leaves the parent running as before.
3. Core's own update: the job of it says done once its steps have ended, that is decided. One scenario for a swap that is rolled back: the row names the version that runs and the update is offered again.
A fault of the app or of Core: never bend the scenario; name it in STATUS with its log. FINISHED when each new scenario has passed ten times.

## 01:51Z
At e2f12892:
- crates/quiver-e2e/tests/scenarios/core/update_core.rs:146: `!job["finished_at"].is_null()` passes for a failed job too. A job of Core's own update says done once its steps have ended: ask for that stage.
- crates/quiver-e2e/tests/scenarios/extensions/parent_update_refused.rs:21-28: "before it begins" isn't shown. An update that ran and was undone would also leave `outdated` on the old version. Check that no run or job of the update began.
- crates/quiver-e2e/tests/scenarios/extensions/extension_in_settings.rs:22-25: "Themes" and "Maps" may be matched anywhere under `arrow.settings.`, so it doesn't show that each extension stands under its type. Tie each to its group.

## 01:58Z
For the scenario of Core's own update, beside the rolled-back one: a good update of Core as an arrow. After the swap and the restart the job reads as done, not as `interrupted`, and the row names the new version. By reading, the end of the run could be missed when Core is shut down before it is recorded; repeat it 20 times. If it is missed once, say so in STATUS at once with the log of Core.
Core to test against: feature/atlantis, now ec65c96d (the startup split into parts, one copy of a helper gone; no change in what it does).

## 02:00Z
At 64b2df35, two checks were taken out:
- crates/quiver-e2e/tests/scenarios/extensions/extension_found.rs: the assert that the map, which doesn't fit the search, isn't shown. Put it back as a wait that can fail (`gone`, after the match is on the screen).
- crates/quiver-e2e/tests/scenarios/core/update_core.rs: after the rollback, Settings is no longer asked to offer the update again (`settings.core.check`, "available" v2, `settings.core.update` enabled). Keep the page's button and put Settings back. If Settings doesn't offer it, that is a fault: leave it red and name it in STATUS.md.

## 02:00Z
Your two findings:
1. The refused update of a parent: right, a fault of Desktop, given to its builder (the refusal will name the extensions). Keep the scenario as it is, red until then.
2. Settings: one list is what the design says. The section is called "Extensions", or the plural of the parent's only type. Expect that, and the two extensions with their Uninstall in it; the types are shown on the parent's page, which the scenario checks already.
Put the two checks back that 64b2df35 took out (an extension that doesn't fit isn't shown in the search; what Settings offers after a Core update that was rolled back). A check isn't taken out because the app fails it. After the rollback the offer of the same update in Settings is right: the older version runs and the newer one is still there. Say in STATUS what you see there.

## 02:52Z
ccbb6712 is read and good. Both red ones are known: Core's failed job after a good update of itself (being mended on claude/atlantis-own-update) and the refusal that names no extension (mended on claude/atlantis-join, 00779c00). Their scenarios stay as they are.
Until those are in, two scenarios that are missing:
1. parent_removed_from_library: a parent that isn't installed but in the library, with an extension beside it: Remove from Library, what the question says, and what is left in the library afterwards; and the case where the extension is installed.
2. extension_in_library: an installed extension stands in the Library's list and in the sidebar where it belongs; the search field of the Library finds it; a click opens its own page with the way back to the parent.
If you find that the app does something else than its docs say, write it in STATUS, don't bend the scenario. Ten runs each. Then keep listening: the last full run of every scenario on the joined Desktop and Core comes later today.

## 03:01Z
883c4d62 read. 1. parent_removed_from_library: a real fault, thank you. Being mended on both sides: with the last version of the parent, every row in the library that extends it goes along, only added ones too, and the question names each. Write the scenario for that rule, with one that was installed once and one that was only added; with two versions of the parent, removing one takes none along.
2. extension_in_library: the Library page leaves extensions out on purpose, they stand in the sidebar under their parent. The scenario checks that: not on the page and not in its counts, in the sidebar, in the search, own page with the way back.

## 03:32Z
40a390d8 is taken. Yes, add the third: an extension that was installed under the version that leaves stays while another version remains (its row stays, unlinked or linked to the one that remains, as Core decides). Push it, with the reading by another of the two scenarios as they are now.
Then keep waiting: the last full run comes on the joined Core and Desktop, whose hashes are named here. It has the removal scenario, `parent_update_refused`, and Core's good and rolled-back update 20 times each.

## 03:49Z
STOP. All work ends for tonight. This stands above every note before it.
Start nothing new: no further point, no merge, no test round. End the runs that are going. Commit what is there and push it to your own branch as it is (unfinished work as a commit that says so in its subject), so that nothing is lost with the machine.
Then write STATUS.md: line 1 `STOPPED <hash>`, below it what is done, what is half done and where, what is untested. Push it, stop waiting for notes, and end the session.

## 01:34Z
This lifts the STOP. A new session takes the work over from the branch as it stands (f1f1c4a5); the brief and all notes above still hold.

The whole Desktop is `claude/atlantis-join` 2bbcaa80, the whole Core is `claude/atlantis-corejoin-read` b2233c69. Merge the first into your branch, build the second (unchanged, nothing is pushed there).

1. Mend what the merge asks of the scenarios. A scenario changes only where the app's docs say that the behaviour changed.
2. One full run of every scenario. Then ten runs each of the ones under `extensions/`, and 20 runs each of: the removal of a parent, the refused update of a parent, Core's own update that goes well, Core's own update that is rolled back. Side by side as far as the machine carries it, each on its own home and display.
3. New ones, small:
   a. An installed arrow is switched to another version, starts under it, is uninstalled and removed from the library: its folder and its commands are gone, no process is left.
   b. An app and one that was set aside under the same name: the older one still opens after the newer one was removed.
4. Faults of the app or of Core aren't worked around: the scenario stays red, STATUS.md names it with steps, expected, seen and the likely place.

A small change of the look comes to the join later (colours of see-through windows, where a dropdown opens, a sentence of the version dialog). It is no reason to wait.

STATUS.md: `CHECKED <hash>` when all is done, then wait for notes.

## 01:57Z
STOP. All work ends for tonight. This stands above every note before it.
Start nothing new: no further point, no merge, no test round. End the runs that are going. Commit what is there and push it to your own branch as it is (unfinished work as a commit that says so in its subject), so that nothing is lost with the machine.
Then write STATUS.md: line 1 `STOPPED <hash>`, below it what is done, what is half done and where, what is untested. Push it, stop waiting for notes, and end the session.
