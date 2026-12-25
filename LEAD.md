## 02:18Z
This is the list. Order: entries 1 to 4 first (edges, shadows, line height of the root, ligatures), then 5 and 6 with every shared control; push then and write `controls <hash>` into STATUS, the other three sessions take it in. Then the rest.
- Entry 1: gpui 0.2.2 draws a shadow without blur only in its Metal shader; checked in its source. The line has to look the same on all three systems.
- Entry 3: the root's line height is yours. After it every place that was tuned against 1.618 is measured again, in your area by you; name the others in STATUS under "for <area>".
- Entry 5 is yours alone (another list has it too).
- Entry 6: the glide for hover and press is made by the session "shell" in quiver-ui/src/motion; its STATUS (claude/atlantis-look-shell-status) will say `shared <hash>`: merge that hash and use the glide in all controls: buttons, icon buttons, word buttons, chips, segments, tabs, filter rows, settings rows, switches. The press shrinks plate and content together or not at all.
- Entry 9 is done by "shell" in fields/search_input.rs; leave that file.
- Also yours: tabs with a line of 18.2 everywhere (36.2 high on an arrow's page); `quiver-ui/src/buttons/word_button.rs:17` 16.8 instead of 16; `quiver-app/src/views/caption.rs:6` 13 instead of 14; `quiver-ui/src/text/ruled_label.rs:29` 12 instead of 10.
- Entry 11: those rows stay. Entry 18: "Extensions" stays, everywhere.
- A number that contradicts what you measure or another number here: say so in STATUS with both, and take the one that makes the picture right.

The hairline around dialogs, popovers, tooltips, toasts and cards is not drawn on Windows and Linux, so surfaces have no edge.
Every soft shadow is twice as wide as designed: a dark cloud stands around dialogs instead of a shadow below them.
Text without its own line height is 1.618 high instead of 1.4: tabs, list rows, remote rows and toasts come out at the wrong height.
Titles in the display font keep the joined "tt", so "Settings" is wider than designed and reads as another typeface.
Rows drift: the left column of Settings is up to 9 px too low, names in dialog headers 6 to 7 px too high. Motion is linear or missing where the design is curved, and present where the design has none.

Paths are below `crates/`. Coordinates are relative to the window. `fg` is the token `foreground`. "Measured" means compared in pictures of both (Windows 1280x800, Linux 1384x844). "From code" means no picture of the app exists for it: the remote page and its dialogs, the console, an arrow's own window, toasts, tooltips and the manual theme editor.

## Shared causes

1. [big] Edges of dialogs, popovers, tooltips, toasts, cards, selected sidebar rows and pills, on Windows and Linux: the design: a 1 px line outside the box in `line` (light oklch(0.2 c h / 0.14), dark oklch(0.95 0.01 h / 0.14)), 0.5 px for pills and raised rows, at every width. The app: draws the line as a shadow with blur 0 and spread 1, `quiver-ui/src/style/elevation.rs:17`. The HLSL and WGSL shadow shaders of gpui 0.2.2 have no case for blur 0 and give alpha 0; only the Metal one has it. Measured: no line around the arrow's Settings dialog. Change: draw the line as a border quad lying 1 px (or 0.5 px) outside the box, radius + 1, taking no room in the layout. No outline through `BoxShadow`.

2. [big] Shadows of the same surfaces, the console, switch and slider knobs: the design (CSS): dialog `0 24 70 -20 / 0.45`, popover and tooltip `0 18 50 -12 / 0.6`, toast `0 10 30 / 0.333`, console `0 -18 40 -22 / 0.467`, knob `0 1 3 / 0.3`, all black. The app: passes the same numbers, `quiver-ui/src/style/elevation.rs:3`, but gpui takes `blur_radius` as the sigma of the blur, and in CSS sigma is half the blur. Measured: dark on all four sides of the dialog. Change: halve the blur once, inside `shadow()`: 70 becomes 35, 50 becomes 25, 3 becomes 1.5. Offsets, spreads and opacities stay.

3. [big] Text height everywhere a view sets no line height: the design: 1.4 for body text (13 px gives 18.2). The app: the root sets size and family only, `quiver-app/src/shell/mod.rs:206`, so gpui's 1.618 applies (13 px gives 21). Results: Inspect row titles 22.7 instead of 19.6, the row with a line 60 instead of 57 apart; tab text 21 instead of 18.2; remote rows about 62 instead of 58; toast about 40 instead of 37.5; notes in the remote dialog 19.4 instead of 16.8 (all three computed from the code). Change: line height 1.4 (relative) at the root of the main window and of an arrow's own window. Then check that dialogs, popovers and tooltips inherit it, and look again at every place that was tuned against 1.618.

4. [big] Display-font text with tracking (page title, dialog names, section headings with "tt", "ff", "fi"): the design: letters stand apart, because a browser drops ligatures when letter spacing is not 0. "Settings" 44/600, spacing -1.76: ink x 339 to 500. The app: keeps the ligature, ink x 339 to 506, "tt" 35 px wide instead of 30, `quiver-ui/src/text/shaped_text.rs:17`. Change: when tracking is not 0, shape with the font features `liga` 0 and `clig` 0, for measuring and for painting.

5. [big] How dialogs open and close: the design: an arrow's Settings and Inspect appear and go at once, backdrop included. Other dialogs fade in 0.2 s cubic-bezier(.4,0,.2,1). The app: every dialog fades 200 ms linear, `quiver-ui/src/surfaces/modals/modal_layer.rs:18`, and the popup fades a second time inside the fading layer, `quiver-ui/src/surfaces/modals/dialog.rs:149`, so its opacity is the square and it lags behind the backdrop. Change: opacity only on the layer, the curve above, and no fade at all for the two large dialogs.

6. [big] Hover and press of all controls: the design: button background 0.12 s and `scale(.97)` of the whole button in 0.1 s; icon buttons, chips and segments background 0.12 s; switch track 0.2 s. The app: hover changes at once; the press shrinks only the plate behind the label, which stays the same size, `quiver-ui/src/buttons/plate.rs:7,30`; the track changes colour at once while its knob glides, `quiver-ui/src/choices/switch.rs:75`. Change: blend the background over 0.12 s, the track over 0.2 s, and shrink label and icon together with the plate. If gpui can't scale text, leave the plate still as well rather than shrink it alone.

## Settings page

7. [big] Left column, all widths above the 600 px content rule: the design: rows 30 high, no gap: General y 170, Appearance 200, Remote control 230, ENGINE 282, Engine 308, DEVELOPER 360, Developer 386. The app: gap 2 between all children, `quiver-app/src/views/settings/navigation/mod.rs:16,91`; measured General +2, Remote control +4, Engine +7, Developer +9. Change: gap 0 in the column; keep 2 for the strip shown at 600 px of content or less, which matches.

8. [small] Rows that can be reset (Lowest port and others): the design: label line 18, description line 17.4, 2 between, row 52. The app: a 20 px slot for the reset button makes the label line 20, `quiver-app/src/views/settings/rows/setting_row.rs:24,79`; measured label 2 px higher and description 1 px lower than designed. Change: the reset button takes no part in the height of the line.

9. [small] Search field of Settings: the design: text starts 2 px after the gap (x 370 at the least), placeholder at opacity 0.9. The app: 2 px further left, `quiver-ui/src/fields/search_input.rs:25`. Change: 2 px more before the text; placeholder 0.9.

10. [small] Theme editor, labels Presets, Strength, Texture (from code): the design: 13/600, line 16. The app: 13/500, no line height, so each block is about 5 px taller, `quiver-ui/src/theme_picker/picker.rs:122`. Change: weight 600, line height 16. Blocks stay 18 apart, label to control 8.

11. [small] Rows the design doesn't have: the app shows more rows on Engine (level of detail, update channel, command line) and a reset icon beside a label. They use the shared row and look right. Change: none, unless the design is to be followed to the letter.

## An arrow's Settings and Inspect

12. [big] Name in the dialog header: the design: address at the top (14 px in), the name's line box 36 high and centred in what is left: 49.7 to 85.7 in the 120 px header. The app: the name's ink is 48 to 74 instead of 55 to 81, so 7 px too high; about 6 px in the 150 px header of Inspect. The words column in `quiver-ui/src/tiles/large/art_header.rs:126` loses about 14 px of its free height below the name. The exact cause was not found: print the bounds of its children first. Change: equal free height above and below the name.

13. [big] Inspect tabs: the design: bar 45.2 high; tab padding 12 top and bottom, 13/18.2, 18 between tabs, 2 px underline in `fg`, 1 px `line` below. The app: about 40 high, padding 8, `quiver-ui/src/choices/tabs.rs:21`; measured tab text 3 px and the first group title 6 px too high. Change: padding 12 for the tabs of Inspect, with entry 3. The tabs on an arrow's page keep 8.

14. [small] Inspect rows: the design: title 14/500/19.6, line below mono 12/17.4, 57 from row to row. The app: title without a line height, `quiver-app/src/views/arrow_page/inspect_dialog/groups.rs:62`, 60 from row to row. Change: 19.6, done by entry 3.

15. [small] Section headings in an arrow's Settings: the design: 20/600, line 22, spacing -0.6. The app: line 24, `quiver-app/src/views/arrow_page/settings_dialog/rows.rs:8`; every row below a heading is 2 px lower, 4 after the second heading. Change: line height 22.

16. [small] Number field in Variables: the design: 96x32, text ends 12 px before the right edge. The app: ends 4 px further left, because room for the caret is kept beside the text, `quiver-ui/src/fields/input.rs:22,193`; on Linux a longer number was cut off. Change: the caret's room must not move or cut right-aligned text.

17. [small] Address below the name of an extension: the design: mono 11.5, line 16.7, row 52.7. The app: no line height, 18.6, `quiver-app/src/views/arrow_page/settings_dialog/rows.rs:138`. Change: line height 1.45.

18. [small] Section name: the design says "Addons", the app "Extensions". Change: use one word in the whole app.

## Remote, toast (from code)

19. [small] Toast: the design: rises 10 px and grows from `scale(.96)` in 0.4 s with the spring curve. The app: rises, but doesn't grow, `quiver-ui/src/surfaces/toast.rs:77`. The close button of a toast that stays is an addition of the app and needed. Change: none if gpui can't scale; the edge, shadow and height come from entries 1 to 3.

20. [small] Rows of Connections: the design: 58 apart, name 13/600/18.2, state tag 20 high, address mono 12/16.8, padding 10, icon 18. The app: the same numbers but no line heights, `quiver-app/src/views/remote/connection_row.rs:95`. Change: entry 3.

## Checked and equal

- Button size, font and weight: 36/44/28/32 high, Inter 13, 14, 12 and 13, all 600; radius 3, icon gap 8. Letters look 4 to 11 % heavier on Windows because of its text rasteriser, in every font; the weights are right, don't lower them.
- Selects, text fields, focus line (1 px inside, `fg`), chips, segments, tags, code slots, disabled opacity 0.4, close button on the art.
- Remote dialog: 384 wide, title 20/600/24, lines below the head and above the foot. Popover of the info button: 380 wide, padding 16, 6 px below the button. In the console, columns, level chips, prompt and entrance. In an arrow's own window, sizes, gaps and buttons.
- Different on purpose: system menus and alerts, the title bar on Windows, real data.

## Values for a test (window 1384x844)

Colours for hue 275, light: `foreground` oklch(0.2 0.0237 275), `muted_foreground` oklch(0.45 0.0237 275). Sizes in px. A dash means not applicable. "sans" is Inter, "display" Space Grotesk, "mono" JetBrains Mono. A control's x, y, width and height are its box.

| element | x | y | width | height | font | size | weight | line height | letter spacing | colour |
|---|---|---|---|---|---|---|---|---|---|---|
| Settings: title | 338 | 30 | 1002 | 44 | display | 44 | 600 | 44 | -1.76 | foreground |
| Settings: search | 338 | 96 | 190 | 30 | sans | 12.5 | 500 | - | 0 | foreground |
| Settings: CLIENT | 338 | 144 | 190 | 20 | mono | 10 | 500 | - | 0.9 | muted_foreground |
| Settings: General (selected 600) | 338 | 170 | 190 | 30 | sans | 13 | 400 | 18.2 | 0 | foreground |
| Settings: Appearance | 338 | 200 | 190 | 30 | sans | 13 | 400 | 18.2 | 0 | foreground |
| Settings: Remote control | 338 | 230 | 190 | 30 | sans | 13 | 400 | 18.2 | 0 | foreground |
| Settings: ENGINE | 338 | 282 | 190 | 20 | mono | 10 | 500 | - | 0.9 | muted_foreground |
| Settings: Engine | 338 | 308 | 190 | 30 | sans | 13 | 400 | 18.2 | 0 | foreground |
| Settings: DEVELOPER | 338 | 360 | 190 | 20 | mono | 10 | 500 | - | 0.9 | muted_foreground |
| Settings: Developer | 338 | 386 | 190 | 30 | sans | 13 | 400 | 18.2 | 0 | foreground |
| General: section heading | 560 | 96 | 760 | 24.2 | display | 22 | 600 | 24.2 | -0.66 | foreground |
| General: first row | 560 | 124.2 | 760 | 52 | - | - | - | - | - | - |
| General: its label | 560 | 131.5 | - | 18 | sans | 13 | 600 | 18 | 0 | foreground |
| General: its description | 560 | 151.5 | - | 17.4 | sans | 12 | 400 | 17.4 | 0 | muted_foreground |
| General: language | 1150 | 132.2 | 170 | 36 | sans | 13 | 600 | - | 0 | foreground |
| General: About | 560 | 208.2 | 760 | 24.2 | display | 22 | 600 | 24.2 | -0.66 | foreground |
| General: update button | 1148.5 | 348.4 | 171.5 | 36 | sans | 13 | 600 | 18.2 | 0 | foreground |
| Appearance: Auto | 1195.8 | 136.2 | 51.5 | 28 | sans | 12 | 600 | - | 0 | foreground |
| Appearance: Manual | 1253.3 | 136.2 | 66.7 | 28 | sans | 12 | 600 | - | 0 | foreground |
| Appearance, manual: theme field | 560 | 200.2 | 342 | 342 | - | - | - | - | - | - |
| Appearance, manual: controls | 926 | 200.2 | 342 | - | sans | 13 | 600 | 16 | 0 | foreground |
| Remote: switch | 1286 | 140.2 | 34 | 20 | - | - | - | - | - | - |
| Remote: first connection | 560 | 240.4 | 760 | 58 | sans | 13 | 600 | 18.2 | 0 | foreground |
| Remote: second connection | 560 | 298.4 | 760 | 58 | sans | 13 | 600 | 18.2 | 0 | foreground |
| Remote: Switch to | 1087.1 | 309.4 | 114.4 | 36 | sans | 13 | 600 | 18.2 | 0 | foreground |
| Remote: Remove | 1213.5 | 309.4 | 106.5 | 36 | sans | 13 | 600 | 18.2 | 0 | destructive |
| Remote: Add host | 560 | 430.4 | 112.4 | 36 | sans | 13 | 600 | 18.2 | 0 | foreground |
| Engine: first number field | 1224 | 132.2 | 96 | 36 | mono | 13 | 500 | - | 0 | foreground |
| Developer: Open console | 1177.4 | 184.2 | 142.6 | 36 | sans | 13 | 600 | 18.2 | 0 | foreground |
| Arrow settings: dialog | 282 | 84 | 820 | 540 | - | - | - | - | - | - |
| Arrow settings: address | 308 | 98 | - | 15.4 | mono | 11 | 400 | 15.4 | 0 | on the art, opacity 0.75 |
| Arrow settings: name | 308 | 133.7 | - | 36 | display | 36 | 600 | 36 | -1.62 | on the art |
| Arrow settings: close | 1060 | 96 | 30 | 30 | - | - | - | - | - | white on black / 0.34 |
| Arrow settings: first section (selected) | 290 | 214 | 184 | 36 | sans | 14 | 600 | 19.6 | 0 | foreground |
| Arrow settings: second section | 290 | 252 | 184 | 36 | sans | 14 | 400 | 19.6 | 0 | foreground |
| Arrow settings: Details | 510 | 222 | - | 22 | display | 20 | 600 | 22 | -0.6 | foreground |
| Arrow settings: first row | 510 | 250 | 564 | 48 | sans | 14 | 600 | 18 | 0 | foreground |
| Arrow settings: text variable | 854 | 261.4 | 220 | 32 | mono | 13 | 500 | - | 0 | foreground |
| Inspect: dialog | 342 | 44 | 700 | 700 | - | - | - | - | - | - |
| Inspect: platform | 368 | 144.4 | 213 | 28 | mono | 12 | 500 | - | 0 | on the art |
| Inspect: tab bar | 342 | 194 | 700 | 45.2 | sans | 13 | - | 18.2 | 0 | foreground |
| Inspect: first group title | 368 | 261.2 | - | 21 | display | 21 | 600 | 21 | -0.63 | foreground |
| Add host: dialog | 500 | 154.5 | 384 | 258 | - | - | - | - | - | - |
| Add host: title | 516 | 168.5 | 316 | 24 | display | 20 | 600 | 24 | -0.6 | foreground |
| Add host: first field | 516 | 239.5 | 352 | 36 | sans | 13 | - | - | 0 | foreground |
| Add host: first label | 516 | 223.5 | - | 12 | mono | 10 | 500 | 12 | 0.9 | muted_foreground |
| Console: panel | 294 | 504 | 1090 | 340 | mono | 12 | 400 | 18 | 0 | foreground |

## 02:19Z
- Entry 12 has its cause: taffy 0.9.0 (src/compute/flexbox.rs, where auto margins on the main axis are resolved) leaves `gap` out as soon as one child has an auto margin and there is room left. In `quiver-ui/src/tiles/large/art_header.rs:134` and `quiver-app/src/views/remote/connection_row.rs:147`: never `gap` beside an auto margin, but margins on the children. Both files are yours. Look for the same pair in every other file of your area.
- `choices/tabs.rs`: the count beside a tab's word stands on the word's baseline. `choices/chip.rs`: the icon is 12.
- `outline()` also draws the 2px ring of the drop place in Downloads and the edge of the side panel of an arrow's page; the new line serves all of them.

## 02:35Z
The script that takes the pictures is a tool for this work and doesn't go into the pull request: it lives on your -pictures branch, not on the code branch (this replaces what was said before). If it is in a commit of the code branch already, take it out with a new commit. States added to the demo data stay in the code, under all rules. Where the script waits for the app, let the bridge say when it is ready (wait.signal, a tree that no longer changes), not a fixed time.

## 02:36Z
One more for your part, the bold titles on Windows. Cause proven there: crates/quiver-app/assets/fonts/SpaceGrotesk-SemiBold.ttf has a STAT table without a weight value, so DirectWrite takes the file for "Regular, weight 1" and answers a request for 600 with the Bold file. Medium and Bold have their value (500, 700); Inter SemiBold has no STAT table and is found.
1. Look first whether the font's own project (github.com/floriankarsten/space-grotesk, the static TTFs of its releases or of its fonts folder) has a SemiBold whose STAT says 600. If so, that file, unchanged, and the Medium and Bold of the same release if the version differs.
2. If not: the file we have, with only the STAT entry mended to 600; outlines, metrics and names stay. SpaceGrotesk-OFL.txt stays beside it and says in one line what was changed (the licence allows it, it reserves no font name).
A test in quiver-app reads the shipped files and checks that each one's OS/2 weight and STAT weight, if it has one, are the same and are the weight the app asks for. Say in STATUS which of the two it was, with the source and its hash.

## 02:38Z
- Commit ef4612f8 adds a compiled Python file, `xtask/src/perf/__pycache__/bridge.cpython-313.pyc`. It is build output of running a tool and has no place in the branch: remove it with a new commit (only that one, the older `.pyc` files were there before), and check `git status` for such files before the next commits.

## 02:46Z
Two faults your own pictures show, to mend with your part:
1. remote-adding-problem: the dialog's title is one letter wide and runs down over the fields and out of the dialog. Without the problem line it is right (remote-adding): something in the header's row gets no width when the text below is there or the dialog was built again. A dialog's title takes the room there is, one line, cut with an ellipsis if it must be. Look at every dialog that uses that header, in every state (problem, waiting, long name, 800 wide), not only this one.
2. inspect-manifest: the box is empty. If it is the placeholder, it must be the moving one with lines and the picture is to be taken after the text is there; if the text never comes in the demo, find out why and mend it: the tab shows the manifest with its line numbers and colours.
own-window.png is black in both themes: take it again.

## 02:46Z
- Space Grotesk SemiBold (`1f2cc67c`): the report says the releases of the font project were not looked at, only `master`. Look at the static TTFs of its releases too before the patched file stays. If a SemiBold with a STAT weight of 600 is there, take that file unchanged (with Medium and Bold of the same release if the version differs); if not, say so in the status.

## 02:46Z
Correction to the note about inspect-manifest: the tab shows the manifest as plain text in the mono face, as your list and the code have it: no line numbers, no colours.

## 02:54Z
Your three questions on 11f0d95d: yes to all three as you have them (rows 58 with the description at 16; Connections' rows 8 under the heading; 144.4 only with an address of two lines). The numbers measured on the board win over a number in the list.
- Run clippy and the workspace's tests on 11f0d95d now, the other three merge it.
- The demo needs an arrow with several platforms and a long address, so that the platform's menu in Inspect is drawn and tested; add it, and a picture of it.
- When `shared <hash>` of the shell part is out, merge it: hover glide and placeholders come from there.

## 02:55Z
claude/atlantis-look-shell 5b63ea81 has the moving placeholder (`Skeleton`), the hover glide (`PointerGlide`) and the rounded baseline of `CutText`/`TrackedText`: merge it, and every shared control glides by it.
Plain strings still sit up to 1 px high, that part is yours: the baseline of every text is on a whole pixel, as on the board, wherever it is drawn. One place for it (the text's own element or the line heights), not a correction at each caller. Measure on labels of buttons, rows, tabs and descriptions at 1x and 2x, and say in STATUS what is left.

## 02:55Z
11f0d95d (controls) and 5b63ea81 (placeholders) conflict in four files. The shell part makes that one merge and names it `base <hash>` in claude/atlantis-look-shell-status. Take that hash instead of merging the two yourself; go on with your own entries until it is there. If you have merged them already, take theirs at those four files.

## 03:03Z
after/05e73dff is very close; what is left:
1. Placeholder text in fields: 117 grey in the light flat theme (the remote fields and the console's prompt are 85).
2. Add host: 258 high, top at 154.5, the URL field at 299.5.
3. Number fields in Engine: text ends 12 px from the right edge.
4. The console's prompt text starts at 312.5.
5. Variables: the line "Used from the next start" goes, with its text key and `applies_from_next_start` if nothing else uses it. The board has no such line; the rows start where it has them.
6. Inspect: no scrollbar at rest. The same rule everywhere: only while scrolling or hovered.
7. The strength wave shows a thin seam at every crest: one path, not pieces that touch.
Pictures missing, take them in the automatic theme too, light and dark: the manual theme with chosen colours, the step with the code when a host is added, removing a host, Engine > Updates with "Installed version" and "Available version" (the demo needs Quiver's own two arrows for that, once up to date and once with an update).

## 03:07Z
`base cca4a071` (claude/atlantis-look-shell) is out: controls and placeholders in one state. Merge it now; it is the only common ground, no other hash of the other parts. In it `PointerGlide::held`, `.share()` and `Pace::PRESS` are gone, nothing shrinks when pressed. After the merge: clippy, the workspace's tests, new pictures in the automatic theme, light and dark, at 1384, 1000 and 800 wide. Then `CHECKED <hash>`.

## 03:19Z
c1588d61 is taken but for these. Grey 118: keep it.
1. Arrow settings > Variables: the mono text in the fields is not mended, it sits 3 px low (MAX_PLAYERS "20": box y 316 to 348, middle of the ink 335 instead of 332; MOTD too). It was 1.5 before. Engine's fields are right, so let both be the same field.
2. The console's prompt starts at x 313.5, wanted 312.5.
3. swatch_row.rs:132-139: yes, the shadow through elevation like the others, halved there.
The flat dots of the first preset page and the solid page on Linux are right as they are. Mend what your two reviewers find, then `CHECKED <hash>`.

## 03:34Z
One more for this part, found by the shell part: in Quiver's own settings (long descriptions and values), tab Variables, the four fields stick out of the dialog by about 170 px on the right. settings_dialog/mod.rs:310, the scroll area has no `min_w_0`. A long value or description never widens the dialog; test it with such an arrow at 1384 and 800.

## 03:44Z
The same cause as the last one, seen on Windows: in an arrow's settings, General/Version, once another version is picked, the sentence that ends "... Its folder and its data stay." doesn't wrap and pushes both menus and "Up to date" out of the dialog. Text in the dialog wraps, controls keep their place; test every tab with long texts at 1384 and 800.

## 03:49Z
STOP. All work ends for tonight. This stands above every note before it.
Start nothing new: no further point, no merge, no test round. End the runs that are going. Commit what is there and push it to your own branch as it is (unfinished work as a commit that says so in its subject), so that nothing is lost with the machine.
Then write STATUS.md: line 1 `STOPPED <hash>`, below it what is done, what is half done and where, what is untested. Push it, stop waiting for notes, and end the session.
