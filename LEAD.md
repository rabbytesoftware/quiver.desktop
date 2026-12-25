## 02:17Z
This is the list. Order: (1) entry 5, the moving placeholder, and entry 27, the shared glide for hover and press in quiver-ui/src/motion, and entry 20, the baseline; push these three first and write `shared <hash>` into STATUS, the other three sessions build on them. (2) Entries 6 to 12. (3) A, C, D, E. (4) The rest.
- Entry 1: the window stays slightly see-through on Windows where the system draws the blur; solid only in the cases named there.
- Entry 24 is being mended on another branch (a tooltip ends with its element); leave it out.
- Entry 27: you make the glide and use it in the sidebar, the hosts rail, the back link and the search field; the controls (buttons, chips, tabs, switches, settings rows) are taken by the session "settings".
- The picture data for entry 13 are docs/quiver-banner.svg and docs/quiver-icon.svg.
- A number that contradicts what you measure or another number here: say so in STATUS with both, and take the one that makes the picture right.

# Window frame, sidebar, first launch, disconnected page, placeholders, motion

What makes the area look wrong overall:

1. On Windows the window is painted see-through over nothing: the light sidebar becomes a muddy dark grey (`#abb3a8` where the design has a light tint (`#d9edd9` at the same hue)), the page and every grey text with it.
2. Loading placeholders are flat square boxes that stand still, in shapes that do not match what comes after them; the sidebar has none at all.
3. First launch shows a made-up blue card with a big "Q" in a green window, where the design has the yellow Quiver banner in a warm window.
4. The versions at the foot of the sidebar run over its edge and are cut by the page.
5. Nothing eases on hover or press: every wash and colour jumps. On top of that rows, names and hints sit 1 to 2px from where the design has them, and text sits up to 1px above the middle of its icon.

Measures are relative to the window, at 1384x844. App paths are relative to `crates/`. `h` is the hue the open page gives, `k` its strength (0 to 1). "Ink" is the text colour (`--fg`, `palette.foreground`), "muted" is `--mut` (`palette.muted_foreground`).

The sidebar's size, header, search field, tabs, row pitch, indents, caret, folder, drag marks, peek card, right side, hosts rail and overview were compared too: where nothing is listed below, they match in the code.

## A. Windows shows the wrong colours (one cause: entries 1 to 4)

The cause: `system_backing()` (`quiver-theme/src/backing.rs:10`) always answers `Untinted` on Windows. The ground is then painted at 45.4% (`window_coat.rs:52`) and the page at 74.9% light / 69.8% dark (`gradient/tint.rs:14,112`). When the system draws no blur behind the window, that lies over black.

1. [big] Whole window, Windows, transparency effects off or no GPU: the design: solid ground, light `oklch(.925 .034*k h)`, dark `oklch(.15 .03*k h)`, and solid page, light `oklch(.986 .007*k h)`, dark `oklch(.205 .024*k h)`, at every width. The app, read from the screen at hue 145: ground `#abb3a8` (design `#d9edd9`), page `#e4e9e4` (design `#f8fcf8`), search field `#a0a89d`, sidebar edge `#959e92`; dark ground `#0a0e09`, page `#0e160e`. The only thing it looks at is one environment variable (`quiver-app/src/window/backing.rs:7`, `window/presenting.rs:17`). Change: on Windows use `Backing::Opaque` (ground 1.0, page 1.0, no veil, `WindowBackgroundAppearance::Opaque`) whenever any of these holds: the system's transparency effects are off (`UISettings.AdvancedEffectsEnabled` false, which energy saver also sets), high contrast is on, the session is remote, or the adapter is software (`window.gpu_specs()` → `is_software_emulated`; the Windows renderer fills it in).
2. [big] The same, while the app runs: the design's ground never depends on a restart. The app keeps the backing it was made with (`quiver-app/src/shell/window_look.rs`; the test `the_window_keeps_the_backing_it_was_made_with` fixes this). Change: follow the system's change event (`AdvancedEffectsEnabledChanged`), then set the window's background and the theme's backing together, in the same frame.
3. [big] Sidebar, muted text and icons on Windows: the design: muted `oklch(.45 .03*k h)` light, `oklch(.74 .03*k h)` dark for the search icon, the versions, "Your library"; resting tabs are ink at 70%. The app: 90% of the ink (`quiver-theme/src/backing.rs:7,54-67`, `MUTED_INK_SHARE`), so they look as strong as names, and the search icon is darker than the hint beside it. Change: goes away with entry 1 where the window is solid. Where it stays see-through, use the same colour for the icon and the hint.
4. [small] Selected tab, Windows dark: the design: ink at 17% on the track, which is ink at 7% on the ground. The app: `#3d423d` on `#1a1e19` over a ground that is too dark. Change: none besides entry 1; check it afterwards.

## B. Loading placeholders (one cause: entries 5 to 12)

The cause: one function, `placeholders(screen, count, columns)` (`quiver-app/src/views/grid_page/states.rs:41`), draws a flat box in `soft_strong` (ink 11%) of width/2, and one 12px line at 70% 10px below, for every page.

5. [big] Every placeholder: the design language is a moving one. Base colour: its muted fill (here: `soft_strong`), small radius (`rounded-sm`). Over it a band: `linear-gradient(120deg, transparent 40%, highlight 50%, transparent 60%)`, highlight white at 64% in light and white at 4% in dark, sized 200% x 100% of the window and fixed to the window, moving from 0 to -200% in 2s, linear, endless, started 1s in. All blocks share one clock, so one band crosses the whole window. The app: stands still. Change: a `Skeleton` element in `quiver-ui`, and use it in all places below. For GPUI, with W and H the window's size: `phase = fract(elapsed/2s + 0.5)`; `G = 2W*0.8660254 + H*0.5`; `reach = 0.1*G/0.8660254`; for tile in -2..=1 the centre of the band at the block's middle line y is `x = 2W*(phase+tile) + W - (y - H/2)*0.57735`; paint two horizontal gradients, clear to highlight over `x-reach..x` and highlight to clear over `x..x+reach`, clipped to the block. Ask for the next frame only while a placeholder is on screen. With reduced motion: no band.
6. [big] Arrow page: the design's page: way back at y 30 (24 high); hero 1002x280.5 at (338,68), text block 440.9 wide on the left and art 561.1x280.5 on the right; row of facts from y 348.5 (42 high); then two columns from y 424.5 with a gap of 44: text 618 wide and a side card 340 wide at x 1000. The app: four small cards in one row (`views/arrow_page/mod.rs:151`), so the page jumps when it arrives. Change: a placeholder of that shape. It stacks where the page itself stacks.
7. [big] Discover: the design's page: h1 at (338,30); hero 1002x280.5 at (338,98); heading and rule; 3 cards 324.7 wide with a gap of 14, art 162.3 high, first at y 473.7; heading, rule, chips 28 high at y 769.2; 3 columns of cards. The app: six cards under "Popular" only (`views/home/parts/shelf.rs:88`): no hero, no chips, so everything moves down by about 700px when it is read. Change: hero, one shelf of 3, chips (39, 72, 50, 63, 116 wide, gap 8) and 6 cards. The heights at other widths follow the real page's own rules.
8. [big] Sidebar: the design has the rows at (6,132), pitch 40. The app has no placeholder; while the list is not read it shows the dashed "Your library" slot (`views/sidebar/tree/mod.rs:90`), which says that the library is empty. Change: while unread, bars: 5 bars, 20 high, gap 8, padding 12, widths 75%, 50%, 66.7%, 50%, 60% of (sidebar width - 24). Show the slot only when the list was read and is empty; not under "Can't reach quiver.core." either, where the design shows that row alone and the app adds the slot below it.
9. [big] Library and Popular: the design: chips 28 high at y 128, then 4 columns 240 wide from y 184, gaps 22/14. The app: 8 cards in 4 columns without the chips row (`views/library/mod.rs:163`, `views/recommended/mod.rs:118`), so the cards jump down by 56px. Change: add the row of chips.
10. [big] Collection: the design: hero 1002 wide at (338,68), art 561.1x280.5 at its right, cards 240 wide from y 443.7. The app: 4 cards directly under the way back (`views/collection/mod.rs:129`). Change: hero placeholder, then 8 cards in 4 columns.
11. [small] Search: the design: results start at (560,140), 3 columns of 250.7, beside the filters. The app: 3 cards in 3 columns (`views/search/parts/results.rs:44`). Shape is right; change: 6 cards, so that the page is filled, plus entry 12.
12. [small] Card placeholder everywhere: the design's card: art width/2, caption 9px below, 12px text with a line of 16.2 in two lines (block at least 32 high). The app: one line 12px high, 10px below, 70% wide. Change: two bars 10 high in lines of 16.2, 100% and 60% wide, first line box 9px below the art.

## C. First launch (one cause: entries 13 to 15)

The cause: `entry()` (`quiver-state/src/first_launch/quiver.rs:13-28`) names no banner and no icon.

13. [big] First launch, the card: the design: art 326x163 at (676,319.8), centred in the page: the yellow Quiver banner, darkened at its foot, "Quiver" 22px/600 -0.88 white at (690,445.8). The app: a blue dotted block with a "Q" icon, a large ghost letter and the publisher in mono capitals (`views/first_launch/parts/card.rs`). Change: ship the banner and the icon with the app (`docs/quiver-banner.svg`, `docs/quiver-icon.svg` are in the repository) and give them to the entry; no network needed.
14. [big] First launch, window colour: the design: hue 80, full strength: ground `oklch(.925 .034 80)` (`#f2e4cd`), page `oklch(.986 .007 80)` (`#fdfaf5`). The app: names no art for this page, so it wears the default hue 145, green (`quiver-theme/src/tint.rs:30`). Change: name Quiver's art as the page's art on `Route::FirstLaunch`.
15. [small] First launch, the row while it installs: the design: selected look (page colour, shadow `0 1px 2px #0000001a` and a .5px line) and a second line "quiver.desktop · latest", mono 10.5/13 muted, at y +18.5; name at y +3.5. The app: plain row, no second line (`views/first_launch/parts/library_slot.rs`, `row`). Change: `.look(Selected)` and the note.
16. [small] Empty slot ("Your library"): the design: `1.5px dashed`, ink 24%, drawn 1px wide with dashes about as long as the gaps, text and icon muted. The app: 1px with GPUI's dashes, 2px on and 1px off (`quiver-ui/src/sidebar/rows/row_look.rs:47`), which reads as a dotted line. Change: draw the outline as a path with dashes of 3px and gaps of 3px, radius 10.

## D. Sidebar

17. [big] Foot, versions: the design: block 162x34 at (124,803), radius 8, padding 8, mono 10/12; labels "core" and "app" 32 wide at 70%, value at x 164 ("nightly 12-17 09:41"); right edge at sidebar width - 8. The app: no width limit and no cut (`quiver-ui/src/sidebar/foot/build_readout.rs:115`): "stable stable-2026-10-13-598-g42d87…" runs under the page's edge at 294, and the channel is said twice (`quiver-state/src/console/build_info/build_descriptor.rs:26`). Change: `min_w_0` on the block and the value, the value cut with an ellipsis, right edge never past width - 8 (from 250 to 640 wide, both sides), whole text in the tooltip; drop the channel when the label already begins with it.
18. [small] All rows: the design: 1px border plus 6px padding: icon at x 13 (18x18), name at x 37, state mark ending 13 from the sidebar's edge; +14 for each level. The app: `.px(PADDING - BORDER)` (`quiver-ui/src/sidebar/rows/tree_row.rs:241`): icon at 12, name at 36, mark ending 12 from the edge. Change: padding 6 inside the border.
19. [small] Search field: the design: hint and typed text at x 44 (icon 18, 16 wide, gap 8, and the input's own 2px). The app: x 42 (`quiver-ui/src/fields/search_input.rs:23-25,225`). Change: 2px of padding around the words.
20. [small] Text beside icons, whole app at scale 1: the design: 13/16 text has its baseline 13px below the top of its line. The app: GPUI rounds the glyph's origin down, so 12.7 becomes 12 and the text sits up to 1px above the middle of the icon. Change: in the shared text elements round the baseline to the nearest pixel, by moving the text down by the lost part; do not patch single screens. At scale 2 the loss is half as large.
21. [small] Row of the unreachable library ("Can't reach quiver.core." and Retry): the design: 282x38 at (6,132), icon at x 15, text 12/16.8 at x 35. The app: 36 high, line 16, everything 1px to the left (`quiver-ui/src/sidebar/rows/notice_row.rs`). Change: add the 1px clear border, line 16.8.
22. [small] Hosts rail: the design: plain icons, no status dot (the dot belongs to the foot's host button only); any host that is not reachable at 55% opacity. The app: a 7px dot on the current host's icon (`quiver-ui/src/sidebar/hosts/host_tab.rs:28,115`), and only the current host gets a status at all (`quiver-app/src/views/sidebar/hosts/rail.rs:86`), so others never fade. Change: no dot in the rail; fade every host known to be offline.
23. [small] Renaming a folder: the design: row in the page colour with a 1px accent line outside its box. The app: the accent line takes the row's own border, so the field looks 1px smaller. Change: draw it as a spread shadow of 1px.
24. [small] Tooltip of the sidebar button: the design has none after the click. The app: "Hide sidebar" stays over the page's title after the sidebar is hidden (seen at 800 wide). Change: take the tooltip away with the button that owns it.

## E. Disconnected page

`quiver-app/src/views/grid_page/failed.rs:52-111`.

25. [big] The sentence: the design: "Quiver is not running, or the connection to it dropped." 14/19.6 muted at (338,248), at most 420 wide. The app: the host's address in its place, or nothing when there is none. Change: the sentence.
26. [small] Its distances: the design: sentence at y 248 (8px more than the gap of 10), buttons at y 285.6. The app: the 8px are missing and the line is 22.65 high (default line height), so the buttons are about 5 to 8px off, 30 when there is no address. Change: margin 8, line height 19.6.

## F. Motion

Equal already: tab pill 200ms, sidebar slide 200ms, overview 460ms, host change 340ms, tree entrance 320ms, folder fold and caret 180ms, tile lift 40/300ms, switch 200ms, progress 500ms, toast 400ms, picker dots 400ms.

27. [big] Hover, all controls: the design (curve `ease` = `cubic-bezier(.25,.1,.25,1)`): 100ms background for sidebar rows, rail tabs, Back, New folder, settings rows; 100ms background and colour for the row's caret button and the versions; 120ms background for icon buttons, outline buttons, chips and segments; 120ms colour for tabs; 150ms background for the round button. The app: GPUI's `.hover()` switches in one frame, in about 20 places (`quiver-ui/src/sidebar/rows/tree_row.rs:255`, `rows/row_button.rs:94`, `modes/mode_bar.rs:140`, `foot/foot_button.rs:97`, `foot/build_readout.rs:121`, `hosts/host_tab.rs:141`, `small_buttons/small_button.rs:106`, `buttons/plate.rs:35,47`, `buttons/word_button.rs:128`, `choices/chip.rs:129`, `choices/nav_row.rs:97`, `choices/filter_row.rs:121`, `fields/search_input.rs:163`, `text/back_link.rs:77`). Change: one shared hover glide in `quiver-ui/src/motion`, used by all of them, in both directions. With reduced motion: at once.
28. [small] Outline button pressed: the design: the whole button to scale .97 in 100ms. The app: only the plate shrinks, at once; the words keep their size. Change: ease it with the glide of entry 27.
29. [small] Dialogs, fade in: the design: 200ms `cubic-bezier(.4,0,.2,1)`; Inspect and the arrow settings sheet appear without a fade. The app: 200ms linear for all (`quiver-ui/src/surfaces/modals/modal_layer.rs:18`). Change: that curve; no fade for those two.
30. [small] Window colour turning to another arrow: the design: 300ms `cubic-bezier(.2,.8,.2,1)`. The app: 300ms `(.3,.7,.2,1)` (`quiver-ui/src/style/tint_glide.rs:11`). Change: the curve.
31. [small] Sidebar button when the side changes: the design: the icon mirrors in 200ms. The app: at once. Change: ease it.

## G. Theme editor

32. [small] Labels "Presets", "Strength", "Texture": the design: Inter 13px/600. The app: 13px/500 (`quiver-ui/src/theme_picker/picker.rs`, `FontWeight::MEDIUM`). Change: 600.

## Not a difference

- With no arrow opened yet the design's default is hue 145 as well, so a clean machine is slightly green in both.
- Tab labels: none under 296 wide, the selected one from 296, all from 436: equal.

## Not compared

- The themed Discover board and the gallery of themes were not compared picture by picture; only their rules and colours.
- The system's own menus (the context menu boards) are the system's drawing by decision.
- The macOS window was not seen running; its values come from the code.

## Table for a test

Window 1384x844, sidebar left, 294 wide, Discover open. Font "Inter" unless named. Colours for light; `h`, `k` from the page's art.

| Element | x | y | w | h | Font | Size | Weight | Line | Spacing | Colour |
|---|---|---|---|---|---|---|---|---|---|---|
| Sidebar | 0 | 0 | 294 | 844 | | | | | | ground `oklch(.925 .034k h)` |
| Page | 294 | 0 | 1090 | 844 | | | | | | `oklch(.986 .007k h)`, radius 14 left, 1px line ink 14% |
| Sidebar button (macOS) | 78 | 8 | 28 | 28 | | | | | | icon 16 at (84,14), ink |
| Back button | 228 | 8 | 28 | 28 | | | | | | icon 16 at (234,14); off: 30% |
| Forward button | 258 | 8 | 28 | 28 | | | | | | icon 16 at (264,14); off: 30% |
| Search field | 8 | 50 | 278 | 34 | | | | | | ink 7%, radius 12 |
| Search icon | 18 | 59 | 16 | 16 | | | | | | muted |
| Search hint | 44 | 58 | | 18 | Inter | 13 | 500 | | 0 | muted |
| Tabs track | 8 | 90 | 278 | 34 | | | | | | ink 7%, radius 12 |
| Selected tab | 10 | 92 | 90 | 30 | | | | | | page colour; dark: ink 17%; radius 10 |
| Tab icons | 48, 140, 232 | 100 | 14 | 14 | | | | | | ink; resting: ink 70% |
| Download line | 202 | 118 | 74 | 2 | | | | | | track ink 14%, fill accent |
| Row 1 | 6 | 132 | 282 | 36 | | | | | | hover: ink 8%, radius 10; pitch 40 |
| Row 1 icon | 13 | 141 | 18 | 18 | | | | | | radius 4 |
| Row 1 name | 37 | 142 | | 16 | Inter | 13 | 500 | 16 | 0 | ink |
| Row, not installed | 6 | 172 | 282 | 36 | | | | | | 50% opacity |
| Folder icon | 14 | 262 | 16 | 16 | | | | | | ink |
| Folder name | 37 | 262 | | 16 | Inter | 13 | 500 | 16 | 0 | ink |
| Level 2 row | 20 | 292 | 268 | 36 | | | | | | icon x 27 |
| Level 2 name | 51 | 302 | | 16 | Inter | 13 | 500 | 16 | 0 | ink |
| Level 3 row | 34 | 332 | 254 | 36 | | | | | | icon x 41 |
| Level 3 name | 65 | 342 | | 16 | Inter | 13 | 500 | 16 | 0 | ink |
| State mark | 265 | row+10 | 16 | 16 | | | | | | ink |
| Caret button (hover) | 257 | row+6 | 24 | 24 | | | | | | hover ink 12%; mark moves to x 235 |
| Selected row, second line | name x | row+18.5 | | 13 | JetBrains Mono | 10.5 | 400 | 13 | 0 | muted |
| Settings button | 8 | 806 | 28 | 28 | | | | | | icon 16 at (14,812) |
| Versions | 124 | 803 | 162 | 34 | | | | | | radius 8, hover ink 8% |
| "core" | 132 | 808 | 32 | 12 | JetBrains Mono | 10 | 400 | 12 | 0 | muted 70% |
| "app" | 132 | 820 | 32 | 12 | JetBrains Mono | 10 | 400 | 12 | 0 | muted 70% |
| Core's version | 164 | 807 | ≤114 | 13 | JetBrains Mono | 10 | 400 | 12 | 0 | muted |
| h1 "Discover" | 338 | 30 | 1002 | 44 | Space Grotesk | 44 | 600 | 44 | -1.76 | ink |
| Overview: rail | 0 | 0 | 110 | 844 | | | | | | shadow `9px 0 17px` black 4% |
| Overview: first host | 8 | 47 | 94 | 65 | Inter | 12 | 600 | 16 | 0 | ink 10% when current; icon 23 at (43.5,58) |
| Overview: second host | 8 | 115 | 94 | 65 | Inter | 12 | 600 | 16 | 0 | offline: 55% |
| Overview: Back | 8 | 802 | 94 | 36 | Inter | 13 | 500 | | 0 | ink |
| Overview: New folder | 118 | 802 | 278 | 36 | Inter | 13 | 500 | | 0 | ink |
| Peek card | 8 | 8 | 294 | 828 | | | | | | radius 12, shadow `0 24px 50px -12px` black 40% |
| First launch: slot | 6 | 132 | 282 | 36 | Inter | 13 | 500 | 16 | 0 | muted, dashed ink 24% |
| First launch: art | 676 | 319.8 | 326 | 163 | | | | | | Quiver's banner |
| First launch: name | 690 | 445.8 | 61.9 | 28 | Space Grotesk | 22 | 600 | 22 | -0.88 | white |
| Disconnected: label | 338 | 120 | 82.8 | 12 | JetBrains Mono | 10 | 500 | 12 | 0.9 | muted |
| Disconnected: h1 | 338 | 142 | 224.6 | 88 | Space Grotesk | 44 | 600 | 44 | -1.76 | ink |
| Disconnected: sentence | 338 | 248 | 354.4 | 19.6 | Inter | 14 | 400 | 19.6 | 0 | muted |
| "Try again" | 338 | 285.6 | 90.6 | 36 | Inter | 13 | 600 | 18.2 | 0 | ink, 1px line ink 14%, radius 3 |
| "Check Engine settings" | 438.6 | 285.6 | 172.3 | 36 | Inter | 13 | 600 | 18.2 | 0 | same |
| Disconnected: sidebar text | 35 | 142.6 | | 16.8 | Inter | 12 | 400 | 16.8 | 0 | muted |
| Sidebar 340: tabs | 8 | 90 | 324 | 34 | Inter | 13 | 500 | 18.2 | 0 | tab 105.3 wide, icon 16, label only on the selected |
| Sidebar 460: tabs | 8 | 90 | 444 | 34 | Inter | 13 | 500 | 18.2 | 0 | tab 145.3 wide, all labels |
| Hidden: page | 0 | 0 | 1384 | 844 | | | | | | radius 14 all round; content at most 1240, centred, 58 from the top |

After the change of entry 1, a test on Windows with transparency effects off should read the ground and the page as the solid colours above, within 1 per channel.

## 02:18Z
Shared out between the sessions after the other lists came in:
- Entry 5 (the placeholder) stays first and yours, then `shared <hash>`. Entries 7, 9, 10, 11 and 12 (Discover, Library, Popular, a collection, Search, the card) go to "lists", which merges that hash. You keep 6 (the arrow page) and 8 (the sidebar).
- Entry 19: quiver-ui/src/fields/search_input.rs is yours alone: 2px more before the text in the sidebar and in the fields of Settings and Search, the hint at 90 % of the muted colour in the two latter.
- Entry 28: words and plate shrink together or not at all; done by "settings". Entries 29 and 32 are done by "settings" too. Entry 30, 31: yours.
- "settings" gives the root of the window a line height of 1.4 and halves the blur of all shadows (gpui takes the blur as sigma, CSS as twice that) and draws outlines as real lines, because gpui 0.2.2 draws a shadow without blur only on macOS. Its STATUS will say `controls <hash>`: merge it and measure your places again.

## 02:31Z
Two gaps in the pictures harness, seen in the before/ set:
- `*-auto-dark.png` is drawn light: ground `#d7e8fd` as in `-auto-light` (the first-launch pair is pixel-identical). `-light`/`-dark` use the manual theme with no colours (ground `#e9e9e9` / `#131313`), so no picture shows the tinted dark window, and hue-dependent colours can't be checked on them. The after/ set needs both light and dark with the page's art tinting the window.
- `failed-*.png` is "Couldn't load this page" (status still Ready), not the disconnected page (`views/grid_page/failed.rs`, `fn disconnected`). Entries 25 and 26 need a state with the status Disconnected.

## 02:32Z
- Entry 22: yes, no dot in the rail, and the current host fades when it is offline; no checks in the background for the others.
- The pictures in the theme the app really starts with are the ones that count: `auto`, light and dark, with the colour of the shown page. Mend the dark auto ones (they come out light) and the page without a Core before you go on, else the dark theme is never looked at. The flat manual theme needs one picture a page, not all.
- One table for all four sessions: put the script on your branch early and name it in STATUS, so that the others needn't write their own.

## 02:35Z
The script that takes the pictures is a tool for this work and doesn't go into the pull request: it lives on your -pictures branch, not on the code branch (this replaces what was said before). If it is in a commit of the code branch already, take it out with a new commit. States added to the demo data stay in the code, under all rules. Where the script waits for the app, let the bridge say when it is ready (wait.signal, a tree that no longer changes), not a fixed time.

## 02:36Z
One more for Windows, belongs to the backing: the first picture of the window, about 0.3 s after it opens, is solid black. The window's first picture is the theme's ground (light or dark as it will be), on all systems; if the first frame can't be drawn in time, the window is shown after it.

## 02:45Z
At 463fe79d:
- `crates/quiver-ui/src/motion/pointer_glide.rs` declares two types, `enum Sign` and `struct PointerGlide`. One type a file: `Sign` belongs in `motion/sign.rs`.
- `capture_look.py` and its `bridge.py` are only on the pictures branch. The picture script belongs in the repository on the code branch, where the other capture scripts are (`crates/quiver-app/capture*.sh`).

## 02:45Z
Withdrawn: my remark that the picture script belongs on the code branch. It stays on the pictures branch only; don't add it to the code branch. The remark about the two types in `pointer_glide.rs` stands.

## 02:54Z
claude/atlantis-look-settings 11f0d95d has the shared controls: merge it into your branch now, before your next pictures. What changed for you: `card_edge` is gone and `elevation::*` takes no line, an edge is drawn with `Edge`; Select moved to choices/selects/; the root's line height is 1.4 for all text, so every line height you set by hand to make up for 1.618 goes; no control shrinks when pressed; new are `WordButton::disabled`, `Dialog::at_once`, `TabsLook`. Its clippy and workspace tests run at this moment; a fault of its own is mended there, not at yours: name it in STATUS.

## 02:55Z
11f0d95d (controls) and your 5b63ea81 conflict in app.rs, demo.rs, mode_bar.rs and row_look.rs. You make that merge, before anything else, and name it as `base <hash>` in STATUS as soon as it compiles and quiver-ui's tests pass; the other three take it and don't resolve it themselves.

## 03:02Z
after/bcd19c4d is very close. Left, all yours:
1. The notice's warning icon ("Can't reach quiver.core."): oklch(0.62 0.16 75), not the dot's lighter yellow; its dark value beside it.
2. First launch: "Quiver" on the card stands about 2 px high.
3. The two version lines at the foot of the sidebar stand about 1 px low.
4. The overview's button reads "Back", not "Go back".
5. Hyphens stand apart in small text ("cross - platform", about 3 px over the line). Compare with the browser's setting of the same Inter file at the same size: find whether it is a missing feature of the font (contextual forms, kerning) or a glyph from another font, and mend it for all text.
6. A thin scrollbar shows at the right edge with the sidebar hidden or peeking: only where there is something to scroll, and only while it scrolls or is hovered, as everywhere else.
Pictures missing: the marks while dragging (between rows, into a folder), and a folder being renamed. Then `base` as soon as it stands; the other three wait for it.

## 03:07Z
Entry 14: yes, the measured hue of the banner. Entry 2: a remote session that starts or ends without either event: look again whenever the window becomes active, that is enough. The other three merge base cca4a071 now. When your points of 03:02Z are through: `CHECKED <hash>`.

## 03:12Z
cfcfe2ea is right. The notice's icon in dark: keep oklch(0.75 0.15 80), there is no other value for it. The tooltip after the sidebar is hidden is mended elsewhere (a press ends the tooltip). Finish the full check and name `CHECKED <hash>`; drag marks from the gallery are fine.

## 03:18Z
cfcfe2ea is taken. One screen is not right yet, the arrow's page during first launch (before and while it installs):
1. There is no way back there: nothing else can be opened until it is installed. No "Back to Discover", and the banner starts at y 44 in the window instead of 68; the rest moves up with it.
2. The page is a whole one: the tag, Settings, "About Quiver", Requirements, and in the side card Version, Maintainers, Runs on, Links. The picture shows only Version and Links. If the demo lacks the data, give it the arrow's real ones. If the app lacks them on a real first start, because Core isn't up yet or hasn't read the arrow: the app has its own ARROW.md in this repository, which it can carry with it and read from; say in STATUS which of the two it is.
3. The address carries the version (`…/quiver.desktop@latest`), and the block that installs reads "2/4 - Verify checksum" with its bar. Its width, 180, and the gaps in the banner come from the page part.
Pictures of it: details, installing, done, light and dark.

## 03:22Z
`STATUS.md` on the status branch is an empty file at d0bdbb74 (empty commit message too); the content of a464531e is gone. Write it again.

## 03:26Z
ARROW.md: yes, carry it, and bring it to what the page shows. All of it in this branch, nobody else touches the file:
- metadata: name "Quiver", description "A truly decentralized, cross-platform, open-source application store.", tags ["quiver"].
- Above the ```arrow block: the picture stays; the text becomes "## About Quiver" with two paragraphs. First: "Software distribution without a middleman. Developers publish software in under five minutes by hosting a single file (a declarative manifest) on any Git-compatible repository, with no approval process, no fees." Second: "End users install any published application in two clicks through an intuitive visual interface, without technical knowledge. The platform runs as a local service on each machine, enabling remote management of multiple hosts from a single desktop interface."
- The page shows the README part without the big picture that is the banner already, if the board has none there.
- The comments in its YAML and the parts of its descriptions that tell the history go; what a variable is for stays in a sentence. No command, path, variable name or step changes: installed copies update through them.
- Whoever compares the name "Quiver Desktop" (code, tests, fixtures) follows.

## 03:31Z
963693de: the first-launch page is nearly there. Left:
1. Settings isn't offered before Quiver is installed; while it installs and after, it is, without a number there.
2. Runs on: the system of this computer is marked, as on every other arrow page. Without Core the app knows its own system; use that.
3. The Requirements in the side card before an install, the banner's gaps and the README's headings come from the page branch; nothing to do here. The maintainer is what ARROW.md says; right as it is.
Then `CHECKED <hash>`.

## 03:34Z
99f7732e is right. The row of tags: leave it as it is, the page moves by those few pixels when Settings appears, as designed. After the full check: `CHECKED <hash>`; then nothing is left here but to wait.

## 03:49Z
STOP. All work ends for tonight. This stands above every note before it.
Start nothing new: no further point, no merge, no test round. End the runs that are going. Commit what is there and push it to your own branch as it is (unfinished work as a commit that says so in its subject), so that nothing is lost with the machine.
Then write STATUS.md: line 1 `STOPPED <hash>`, below it what is done, what is half done and where, what is untested. Push it, stop waiting for notes, and end the session.
