STOPPED 99f7732e
2026-12-25 03:50 UTC

Stopped as the note of 03:49Z says. Everything is committed and pushed; no run is going.
- Done: the list and all notes up to 03:34Z, except what is named below.
- Half done: nothing.
- Waits for other branches: list entries 7 and 9 to 12, and the name on the first-launch card (about 2 px high) for "lists"; the installing block's width of 180, the banner's gaps and the README's headings for "page"; fields that stick out of Quiver's Settings dialog for "settings".
- Untested: everything on Windows was only type-checked, last at cfcfe2ea; baselines at scale 1.5 and 2; the new ARROW.md with a real Core; the scenarios of the box.

No open questions. The row of tags stays as it is (note of 03:34Z).

## Checks, all on 99f7732e
- `cargo fmt --all --check`: clean. Clippy, workspace, all targets, with the bridge, `-D warnings`: clean.
- `cargo test --workspace --no-fail-fast`: 3358 passed, 0 failed, 48 ignored (the scenarios of the box and one more, which don't run here; `core/bootstrap.rs` with its new name is among them).
- `check-layout`, `check-deps`, `check-ids`: ok.
- The Windows type-check and the two readers were on cfcfe2ea; not repeated for the three commits since.
- Not proven against a real Core: that it reads the new ARROW.md. Its recorded answers show `tags` in the metadata of other arrows.

## Note of 03:31Z, in 99f7732e
- Settings comes with the install, without a number. I read "there" as Quiver's own page, also after the install: it never says a number, every other arrow does (test).
- Runs on: this computer's system is marked, from the app's own `platform_key()`. Seen on Linux.
- Pictures: `after/99f7732e` (b989021a).

## Notes of 03:18Z and 03:26Z, in 6da6abc1 and 963693de
- It was the second case: the app itself had no data. `FirstLaunch::detail()` filled only name, description, state and pictures, and nothing is read from Core during the first launch. ARROW.md is now built into the app and read from there (`first_launch/own_arrow.rs`).
- No way back; the banner is at (338,44), 1002 wide, side card x 1000 w 340 (test). The rest moved up with it.
- Tag "quiver", "About Quiver" with its two paragraphs, Requirements; side card: Version, Maintainers, Requirements, Runs on, Links. "Requirements" is in the side card too, as on every page of an arrow. Inspect is left out: there is nothing of Core to inspect yet.
- Address `...quiver.desktop@latest`; the block reads "2/4 - Verify checksum" with its bar. It is still 224 wide here, 180 comes with "page".
- ARROW.md: as written in the note. A YAML parser compared old and new: apart from name, description, tags and the descriptions of the variables both are equal. The heading "# Quiver" and the line below the picture went, as part of the text.
- The page during the first launch leaves the picture out. After the install the README comes from Core, with the picture.
- The name "Quiver" is in the scenario `core/bootstrap.rs` (needs the box, only type-checked here). The recorded answers of Core in `tests/fixtures/real` still say "Quiver Desktop": they are recordings, so I didn't write into them.
- Pictures: `after/963693de` on the pictures branch (4bb50d86): first-launch-page (also 800 to 1920), -settings, -installing, -done, light and dark.

## For settings
- Settings of Quiver, Variables: the four fields stick out of the dialog on the right by about 170 px (first-launch-settings-light). Probable reason, not tried: the `ScrollArea` beside the navigation (`arrow_page/settings_dialog/mod.rs:310`) is a flex item without `min_w_0` (`quiver-ui/src/surfaces/scrolling/scroll_area.rs:91`), so a long default value makes it wider than its place. That code is the same at 9080eb84; I took no picture of it there. Not changed here.

## Checks before that, all on cfcfe2ea
- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings` with the bridge: clean.
- `cargo test --workspace --no-fail-fast`: 3351 passed, 0 failed, 48 ignored (the scenarios of the box and one more, which don't run here).
- `check-layout`, `check-deps`, `check-ids`: ok.
- Windows: quiver-app's library and quiver-platform with its tests type-check for x86_64-pc-windows-gnu. Nothing was run on Windows.
- A second reader for the rules and a third for the pictures: their findings are mended, or were decided in the list (address on the disconnected page, dot in the rail).

## Entries
| Entry | State | Measured |
|---|---|---|
| 1, 2 | written, not run on Windows | solid when effects are off, high contrast, remote or software adapter; follows the system's events and each activation |
| 3, 4 | 3 goes with 1; 4 looks right on Linux | dark tab `#383e49` on `#151b27` |
| first picture of the window | Windows only, not run | hidden until its first picture; a single empty frame before that is possible. Linux and macOS: not changed, not measured |
| 5 | done | one band, radius 3, still with less motion |
| 6 | done | hero art (779,68) 561x281, facts y 362.5, columns y 425, side card x 1000 w 340; stacks at 800 and 1000 |
| 8 | done | bars x 12, y 142, 20 high, gap 8, 203/135/180/135/162 |
| 7, 9 to 12 | "lists" | |
| 13 | done | art 326x163 at (676,320); the name waits for the line height of "lists", about 2 px high until then |
| 14 | done | ground `#f1e5cf` (hue of the banner, as decided), page `#fdfaf5` |
| 15 | done | first-launch-installing |
| 16 | done | 1 px, dashes 3/3 |
| 17 | done | (124,803) 162x34; a version of 67 letters stays inside from 250 to 640, both sides (test) |
| 18 | done | icon 13, name 37, mark ends 13 from the edge |
| 19 | done | words at x 44; on pages the hint at 90 % |
| 20 | done for `CutText` and `TrackedText` | 54 of 54 lines as in Chrome at scale 1; not proven at 1.5 and 2 |
| 21 | done | 38 high, icon 15, text 35 |
| 22 | done | hosts at y 47 and 115, offline 55 % (hosts-offline) |
| 23 | done | tree-renaming |
| 24, 28, 29, 32 | other sessions | |
| 25, 26 | done | sentence y 248, buttons y 285.6 |
| 27 | done for the sidebar, the rail, the back link, the search field | 100 and 120 ms |
| 30, 31 | done | curve in the code; not seen in still pictures |

## Pictures
- after/cfcfe2ea at ea050fef. The marks of a drag are from the kit's gallery (marks-gallery): a synthetic press starts no drag of the app on this X server, before the changes neither.

## Not certain
- The pointer that leaves the window: tested with GPUI's own event, on Linux only.
