## 02:19Z
This is the list. Order: 1, 3, 4, 7, 5, 6, 9, then the small ones. Who does what, where lists overlap:
- Entry 1: checked in taffy's source; it is the cause of most of what looks wrong. `large_card.rs` and `large_card_fit.rs` are yours; `art_header.rs` (headers of dialogs) is done by "settings", `search/parts/top.rs` by "lists", `remote/connection_row.rs` by "settings".
- Entry 2 is done by "settings" (its STATUS, claude/atlantis-look-settings-status, will say `controls <hash>`: merge that hash and use the line for the side panel and the preview).
- Entry 4: `words()` and `pieces()` in quiver-ui/src/text/shaped_text.rs are yours; "settings" changes the font features in the same file, nothing else there.
- Entry 7: while something runs, what the person can do about it (stop a running arrow, cancel, retry) stays reachable, as icon buttons in the one row; nothing wraps, the banner never grows past its art.
- Entry 8, the placeholder of the arrow page, is done by "shell", with the moving placeholder it makes for all.
- Entry 13: the labels of the side panel get a line of 12 where they are used; `views/caption.rs` itself gets 13 from "settings".
- Entry 15: the size and colour of a link in the panel are given where it is used; the line of `word_button.rs` (16.8) comes from "settings".
- Entry 18: the title of a step as it is drawn: Inter 12/500, `muted_foreground`; not 14.
- Entries 21 and 22: `tabs.rs` and `chip.rs` are changed by "settings" (count on the baseline of the word, icon of a chip 12); that the tabs are always there is yours.
- The tight step for containers of 761 to 900 stays as it is. The empty room at the right of Settings and Inspect is not copied.
- A number that contradicts what you measure or another number here: say so in STATUS with both, and take the one that makes the picture right.

# Arrow page and every banner

What makes the area look wrong overall:

1. Every gap between the lines of a banner is lost: the title touches the description, the buttons sit too high, and the missing room collects under them. One layout bug, in every banner of the app.
2. On Windows and Linux no 1px outline is drawn at all: the side panel, the step preview, menus' cards and dialogs have no edge.
3. The banner's ground is one flat colour where the design shades it from top to bottom like the picture's left edge, so a seam shows; and the address breaks in the middle of a word.
4. The README has another look: headings in the text's font and grey, square bullets, rounded code blocks with large text.
5. While the page is read there is nothing in its shape, and while something runs the banner grows a second row of buttons.

Measures are relative to the window, at 1384x844, scale 1. App paths are relative to `crates/`. `h` is the hue the open page gives, `k` its strength (0 to 1). "Ink" is the colour of text on a banner (white, or `#14120f` on a light one).

## The banner's rule

Container = width of the page's column = window width - 382 (sidebar 294, padding 44 on both sides).

- Two columns: text `minmax(0,1fr)`, art `min(56%, 720px)`, art always 2:1 and whole, centred on the height.
- Padding `clamp(16px, 2.6cqw, 28px)` top and bottom, `clamp(22px, 3.4cqw, 34px)` left and right. Gap `clamp(5px, 1cqw, 10px)`.
- Title Space Grotesk 600, `clamp(26px, 4cqw, 52px)`, line .95, tracking -.045em. Description Inter 14.5/1.45, at most 400 wide and 2 lines, ink 86%. Address JetBrains Mono 11/1.4, ink 75%.
- Address at the top (`margin-bottom:auto`); title and description together; buttons `margin-top:auto`, 14 of padding over them, 10 between; an empty last element with `margin-top:auto`, so the free room is shared in three.
- Up to 760: the art is on top over the whole width, the text under it.
- 761 to 900: padding 12/20, gap 4, description 13, all buttons 34 high.
- Downloads' large card: padding 16 top and bottom, gap 6, title `clamp(24px, 3.2cqw, 36px)`, icon 1.05em with radius .2em, .3em before the title.

| container (window) | art | padding y/x | gap | title size/line/tracking | description | buttons |
|---|---|---|---|---|---|---|
| 600 (982) | 600x300 on top; text block 196.1 high | 16/22 | 6 | 26/24.7/-1.17 | 14.5/21.025 | 44 |
| 760 (1142) | 760x380 on top; text block 214.2 high | 19.76/25.84 | 7.6 | 30.4/28.88/-1.368 | 14.5/21.025 | 44 |
| 898 (1280) | 502.9x251.4 | 12/20 | 4 | 35.92/34.124/-1.616 | 13/18.85 | 34 |
| 1002 (1384) | 561.1x280.5 | 26.052/34 | 10 | 40.08/38.076/-1.804 | 14.5/21.025 | 44 |
| 1152 (1534) | 645.1x322.5 | 28/34 | 10 | 46.08/43.776/-2.074 | 14.5/21.025 | 44 |

`quiver-ui/src/tiles/large/large_card_fit.rs` holds the same rule with the same numbers. See "Not a difference" about 20 and 34.

## Big

1. [big] Every banner (arrow page, Discover, collection, Downloads' large card, headers of dialogs): the design: the gap of the table between all lines; at 1384 the title starts at y 140.9, the description at 189.4, the button at 262. The app: no gap at all. Measured at 1280 (gap 4) on the same arrow: title 4, description 9, button 12 too high; at gap 10 it is 10, 20 and 30 by the same rule. Cause: taffy 0.9.0 (`src/compute/flexbox.rs:1666-1693`) leaves `gap` out as soon as one child has an auto margin and there is room left. Places: `quiver-ui/src/tiles/large/large_card.rs` `words()` (`.gap(px(fit.gap))` with `.mb_auto()` and `.mt_auto()`) and `quiver-ui/src/tiles/large/art_header.rs:134`; the same trap with `ml_auto`: `quiver-app/src/views/search/parts/top.rs:38`, `quiver-app/src/views/remote/connection_row.rs:147`. Change: never `gap` beside an auto margin. Title, description and notes get a top margin of `gap`; the buttons a top padding of 14 + `gap`; the empty last element a height of `gap`. That gives the design's positions exactly. Test the four y values at two widths.

2. [big] All 1px outlines on Windows and Linux: the design: `0 0 0 1px` in `line` (light `oklch(.2 .03*k h / .14)`, dark `oklch(.95 .01 h / .14)`), outside the box (side panel: box 340 wide, line around it). The app: nothing is drawn. Cause: `outline()` in `quiver-ui/src/style/elevation.rs:17` is a shadow with blur 0; GPUI 0.2.2 handles blur 0 only in the Metal shader, the Windows and Linux shaders divide the blur into steps of 0 and draw nothing. Touches `card_edge` (`quiver-app/src/views/arrow_page/side_card/mod.rs:110`), `popover`, `raised`, `pill`, `carried`, `toast`, `dialog`, `floating_sidebar`, and the 2px ring of the drop place in Downloads. Change: draw the line as a border: an absolute child 1px outside the box, no shadow.

3. [big] Ground of a banner whose left edge changes from top to bottom: the design: `linear-gradient(180deg, ...)` through six colours of the picture's left edge; DOOM `#100604, #320d0c, #430b0c, #460e0d, #3d0b0a, #2f0606`. The app: one flat dark red, with a visible seam to the art. Cause: `ONE_COLOR_SHARE` is 0.4 (`quiver-theme/src/art/surface.rs:11`), and one colour covers about 0.61 to 0.64 of DOOM's edge (measured on pictures, not on the banner file). The design shades DOOM and keeps Docker (0.74) flat. Change: about 0.7. Test with banners the design shades (7-Zip, Blender, Discord, DOOM, Go, Krita, Pumble, Raycast, VLC, WinRAR) and ones it keeps flat (Docker, Obsidian, Slack, VS Code, the yellow Quiver one).

4. [big] Address on every banner: the design: may break after every `/`; inside a piece only when the piece alone is wider than the line: "github.com/rabbytesoftware/quiver.essentials/" and under it "doom@master". The app: "...quiver.essentials/doom@mas" and "ter". Cause: `words()` in `quiver-ui/src/text/shaped_text.rs:159` splits at spaces only, and `pieces()` (`:172`) cuts anywhere. Change: let a word also end after `/` for the address (`naming()` in `large_card.rs`), nowhere else.

5. [big] README, headings: the design: Space Grotesk 700, `foreground` in full, sizes 18, 16, 14 by level, line 1.25, 24 above every level, 10 below. The app: Inter, the text's ink of 78%, line 22, 24, 20 or 16 above by level, and about 5px more under it from the Markdown element (`quiver-app/src/views/arrow_page/overview/readme.rs:12-17,65-78`). Change: per heading block the family, ink and line of the design, 24 above every level, take the extra padding back. Paragraphs are right already (14/22, 78%, 10 between).

6. [big] README, lists, code, tables: the design: round bullets, text 18 from the left, line 22; code in a line JetBrains Mono 12 on `soft_strong`, padding 1/4; code block JetBrains Mono 12/19.2 on `soft_strong`, padding 10/12, square corners, scrolls sideways; table 12.5, cells 4/8, 1px `line`; links underlined in the text's colour. The app: small black squares with text about 12 from the left, code in a line on `soft`, code blocks at 14 with round corners, and syntax colours of the light theme on a dark page (hard to read). Cause: the Markdown element's defaults; only sizes and gaps are set in `readme.rs:36-78`, and `quiver-ui/src/style/install.rs` sets neither the mode nor the highlight colours. Change: set the code block's style and the highlight theme with the mode; draw the bullets in the app.

7. [big] Banner while something installs, updates or a method runs: the design: one block takes the place of ALL buttons (224x44 at 372,255: verb Inter 14/600/16.8, under it the step 11.5/13.8 at 60%, bar 3 high at the bottom, track 18%). The buttons never wrap; they may shrink. The app: Stop, info and menu stay and the block with its own buttons comes after them (`quiver-app/src/views/arrow_page/hero/actions.rs:132-168`), then wraps (`flex_wrap` in `acting()`, `large_card.rs`). The banner grows past its art (305 for 296 at container 1058) and shows strips of ground over and under the picture. Change: with a block, show the block only; no wrapping. Where a job's own buttons (cancel, retry) must stay, put them in the same row as icon buttons.

8. [big] Loading: the design language is the moving placeholder in the shape of the page. The app: opened from a card, the banner is there but nothing under it; opened without a card, four still tiles in a row (`quiver-app/src/views/arrow_page/mod.rs:145-155`, `views/grid_page/states.rs:37`). Change: banner 1002x280.5 at (338,68); tags row (338,348.5) with three tags 20 high and two buttons 28 high; from y 424.5 a heading, five lines of text (14 in 22, the last 60% wide) in 618, and the panel 340 wide at x 1000 with three sections. Motion: a light band at 120 degrees, 200% wide, 2s linear, without end, started 1s in; band white 64% light, 4% dark; radius small.

9. [big] Collection's banner, "1 unresolved": the design: a tag 20 high, as wide as its words, white on `oklch(.2 .1 25 / .55)`, in a row (8 between, 2 above). The app: a bar over the whole width of the text (`quiver-app/src/views/collection/parts/hero.rs:54`). Cause: a child of a column stretches. Change: put the notes into a row.

## Small

10. [small] Icons in banner buttons: the design: 18, Start and Stop as outlines. The app: 16 and filled (`quiver-app/src/views/banner_controls.rs:28,53,54`, `collection/parts/hero.rs:77`). Change: 18, `PlayBold` and `Stop`. Pause stays filled; icon-only buttons are right.
11. [small] Tags row, Inspect: the design: magnifying glass, 14. The app: layers (`quiver-app/src/views/arrow_page/meta_row.rs:86`). Change: `MagnifyingGlass`.
12. [small] Tags row, number in Settings: the design: 16 after the word, JetBrains Mono 10/500, 60%; button 113.9 wide with one digit. The app: 8 after it, no weight set (`meta_row.rs:64-70`). Change: 8 more, 500.
13. [small] Side panel, labels: the design: JetBrains Mono 10/500, line 12, tracking .9, `muted_foreground`; 8 below for Version, Maintainers, Links, Build match, 6 below for Runs on, Network, Quiver's own versions, Dependencies. The app: line 14 and 8 everywhere (`quiver-app/src/views/caption.rs:6`, `side_card/mod.rs:27`), so every section is 2 to 4 taller and all below moves down. Change: line 12, 6 for those four.
14. [small] Runs on: the design: every system in `foreground`, the computer's own in `tint`. The app: the others in `muted_foreground` (`side_card/runs_on.rs:25`). Change: `foreground`.
15. [small] Links: the design: Inter 12/600/16.8, `foreground`, underline 3 below, 6 between. The app: 11.5, muted, line 16 (`quiver-ui/src/buttons/word_button.rs:15,99`). Change: 12, `foreground`. A long one is cut with an ellipsis at 300 (on the board it runs over the padding; do not copy that).
16. [small] Version pickers: the design: rows at least 32 high, 10 between name and value. The app: 28 and 12 (`side_card/mod.rs:23-24`). Change: 32 and 10 for rows with a picker; Quiver's own versions stay 28. The picker itself matches; add the most width of 200.
17. [small] Auto-made, warnings under the meter: the design: icon 14 in `oklch(.68 .17 60)`, centred on the line, text 12.5/500, at least 22 high, 6 above. The app: grey icon at the top, 10 above (`side_card/build_match.rs:15,34,37`). The meter matches.
18. [small] Step preview (the info button): the design: number in 18, then 10, words 28 from the left; title 14/18.2/600, tracking -.28; "Uses ..." and Configure 12 apart; Configure 12/400 muted, no underline. The app: words at 18, no tracking, "Uses ..." and Configure 10 apart, Configure 11.5 underlined (`arrow_page/hero/preview.rs:23-25,74-90`).
19. [small] Requirements strip: the design: heading tracking -.32; cells padded 16 top, 0 bottom, 14 right, 22 left from the second on; unit JetBrains Mono 11/500, tracking .44; decimals as a 1px muted outline of the digits. The app: heading 0; bottom 16; unit 400 and 0; decimals solid muted (`arrow_page/overview/requirements.rs:16-60`). Change: the first three. GPUI cannot outline text; solid muted may stay.
20. [small] Extensions row: the design: under the cards "All 5 extensions" with an arrow, 12.5/600 `foreground`, 14 above, whenever there are more than three; it opens the search. The app: only "Open in search", only after typing, 12 muted (`arrow_page/extensions/mod.rs:228-243`; `goes_on` in `quiver-state/src/arrow_details/page/shelf/extension_shelf.rs`). Change: show it always when there are more; 12.5 `foreground`.
21. [small] Extensions row, tabs: the design: always there when the arrow takes more than one kind; count on the word's baseline; tab 36.2 high (13/18.2, padding 8, line 2). The app: none while nothing is installed and nothing typed; count centred. Change: both.
22. [small] Extension's page, the chip "Extension for ...": the design: icon 12. The app: 14 (`quiver-ui/src/choices/chip.rs`). Change: 12.
23. [small] Titles in two lines (Minecraft Server, Game Servers): older pictures show the second line over the description. The code has changed since. Change: none known; look at a new picture after entry 1.

## Not a difference

- Padding 20, buttons 34 and the title of 36 at a window of 1280: that is the design's own step for containers of 761 to 900. Measured in the same arrow at the same width: the title is equally wide (95) and high. The title only looks small because its gaps are missing (entry 1).
- The gap between README and panel: 44 in both, panel 340 in both.
- Requirements: large under the README only before an install, and as rows in the panel always: decided earlier, fixed by a test (`requirements_are_large_only_before_the_arrow_is_installed`). The boards show them large always and never in the panel.
- Menus and pickers are the system's own; the word is "extension" where boards say "addon".

## Table for a test

Window 1384x844. Colours are theme tokens or ink. "SG" Space Grotesk, "JB" JetBrains Mono. `-` = not text, or not measured.

| element | x | y | w | h | font | size | weight | line | tracking | colour |
|---|---|---|---|---|---|---|---|---|---|---|
| **Arrow page, running** | | | | | | | | | | |
| way back | 338 | 30 | 150.9 | 24 | JB | 11 | 500 | 11 | .66 | `muted_foreground` 70%, name `foreground` |
| banner | 338 | 68 | 1002 | 280.5 | - | - | - | - | - | edge of the art |
| art | 778.9 | 68 | 561.1 | 280.5 | - | - | - | - | - | - |
| address, 2 lines | 372 | 94 | 372.9 | 30.8 | JB | 11 | 400 | 15.4 | 0 | ink 75% |
| title | 372 | 140.9 | - | 38.1 | SG | 40.08 | 600 | 38.076 | -1.804 | ink |
| description, 2 lines | 372 | 189.4 | - | 42.05 | Inter | 14.5 | 400 | 21.025 | 0 | ink 86% |
| main button | 372 | 262 | 180 | 44 | Inter | 14 | 600 | 19.6 | 0 | Stop: white on `oklch(.2 .08 25 / .55)` |
| info button | 552 | 262 | 44 | 44 | - | icon 18 | - | - | - | as the main button |
| menu button | 606 | 262 | 44 | 44 | - | icon 18 | - | - | - | ink, 1px ink 45% |
| tags row | 338 | 348.5 | 1002 | 42 | - | - | - | - | - | - |
| first tag | 338 | 366.5 | 52.4 | 20 | JB | 10 | 500 | 10 | .4 | `muted_foreground`, 1px `line` |
| Settings, no number | 1119 | 362.5 | 107.9 | 28 | Inter | 12 | 600 | 16.8 | 0 | `foreground`, 1px `line` |
| Inspect | 1236.9 | 362.5 | 103.1 | 28 | Inter | 12 | 600 | 16.8 | 0 | `foreground`, 1px `line` |
| extensions header | 338 | 420.5 | 1002 | 36.2 | SG | 20 | 600 | - | -.6 | `foreground` |
| extensions search | 1020 | 421.6 | 320 | 34 | - | - | - | - | - | `foreground` 7%, radius 12 |
| first extension card | 338 | 472.7 | 324.7 | 162.3 | - | - | - | - | - | - |
| "All 5 extensions" | 338 | 690.4 | - | 17.5 | Inter | 12.5 | 600 | 17.5 | 0 | `foreground` |
| README column | 338 | 741.9 | 618 | - | Inter | 14 | 400 | 22 | 0 | `foreground` 78% |
| side panel | 1000 | 741.9 | 340 | 250.9 | - | - | - | - | - | `card`, 1px `line` outside |
| Maintainers, section | 1000 | 745.9 | 340 | 76 | - | - | - | - | - | - |
| its label | 1020 | 761.9 | - | 12 | JB | 10 | 500 | 12 | .9 | `muted_foreground` |
| initial | 1020 | 781.9 | 24 | 24 | Inter | 11 | 600 | - | 0 | on `soft_strong`, radius 2 |
| maintainer | 1054 | 784.8 | - | 18.2 | Inter | 13 | 600 | 18.2 | 0 | `foreground` |
| Runs on, section | 1000 | 821.9 | 340 | 72.3 | - | - | - | - | - | - |
| its marks | 1020 | 856.9 | - | 18.2 | Inter | 13 | 400 | 18.2 | 0 | `foreground`, own `tint` |
| **Arrow page, not installed** | | | | | | | | | | |
| add button | 606 | 262 | 44 | 44 | - | icon 18 | - | - | - | ink, 1px ink 45% |
| side panel | 1000 | 424.5 | 340 | 367.9 | - | - | - | - | - | `card`, 1px `line` outside |
| Version, section | 1000 | 428.5 | 340 | 116 | - | - | - | - | - | - |
| Version, rows | 1020 | 464.5, 496.5 | 300 | 32 | Inter | 13 | - | - | 0 | `foreground` |
| Version, first picker | 1168 | 466.5 | 152 | 28 | JB | 12 | 500 | - | 0 | on `card`, 1px `line` |
| Maintainers, section | 1000 | 544.5 | 340 | 77 | - | - | - | - | - | - |
| Runs on, section | 1000 | 621.5 | 340 | 72.3 | - | - | - | - | - | - |
| Links, section | 1000 | 693.8 | 340 | 94.6 | - | - | - | - | - | - |
| first link | 1020 | 732.8 | - | 16.8 | Inter | 12 | 600 | 16.8 | 0 | `foreground` |
| requirements strip | 338 | 860.6 | 618 | 94 | SG | 40 | 600 | 40 | -2 | `foreground`, decimals muted |
| **Installing** | | | | | | | | | | |
| title | 372 | 147.9 | - | 38.1 | SG | 40.08 | 600 | 38.076 | -1.804 | ink |
| block | 372 | 255 | 224 | 44 | Inter | 14 | 600 | 16.8 | 0 | verb at x 388; step 11.5/13.8, 60% |
| **Update** | | | | | | | | | | |
| Update | 372 | 262 | 180 | 44 | Inter | 14 | 600 | 19.6 | 0 | `oklch(.2 .03 h)` on white |
| Start, icon only | 562 | 262 | 44 | 44 | - | icon 18 | - | - | - | ink, 1px ink 45% |
| **Not found** | | | | | | | | | | |
| label | 338 | 144 | - | 12 | JB | 10 | 500 | 12 | .9 | `muted_foreground` |
| title, 2 lines | 338 | 166 | - | 88 | SG | 44 | 600 | 44 | -1.76 | `foreground` |
| button | 338 | 290 | 124 | 36 | - | - | - | - | - | - |
| **Discover** | | | | | | | | | | |
| banner | 338 | 98 | 1002 | 280.5 | - | - | - | - | - | - |
| address | 372 | 124 | - | 30.8 | JB | 11 | 400 | 15.4 | 0 | ink 75% |
| title | 372 | 170.9 | - | 38.1 | SG | 40.08 | 600 | 38.076 | -1.804 | ink |
| description | 372 | 219.4 | - | 42.05 | Inter | 14.5 | 400 | 21.025 | 0 | ink 86% |
| Install | 372 | 292 | 180 | 44 | Inter | 14 | 600 | 19.6 | 0 | `oklch(.2 .03 h)` on white |
| plus | 562 | 292 | 44 | 44 | - | icon 18 | - | - | - | ink, 1px ink 45% |
| round button | 622 | 292 | 44 | 44 | - | icon 20 | - | - | - | ink on ink 18% |
| **Collection** | | | | | | | | | | |
| banner | 338 | 68 | 1002 | 280.5 | - | - | - | - | - | - |
| address, 1 line | 372 | 94 | - | 15.4 | JB | 11 | 400 | 15.4 | 0 | ink 75% |
| title | 372 | 126.6 | - | 38.1 | SG | 40.08 | 600 | 38.076 | -1.804 | ink |
| description | 372 | 175.2 | - | - | Inter | 14.5 | 400 | 21.025 | 0 | ink 86% |
| Following | 372 | 260.8 | 180 | 44 | Inter | 14 | 600 | 19.6 | 0 | ink |
| **Downloads** | | | | | | | | | | |
| banner | 338 | 96 | 1002 | 280.5 | - | - | - | - | - | - |
| icon | 372 | 175.1 | 33.7 | 33.7 | - | - | - | - | - | radius 6.4 |
| title | 415.3 | - | - | 30.46 | SG | 32.064 | 600 | 30.46 | -1.443 | ink |
| description | 372 | 216.8 | - | - | Inter | 14.5 | 400 | 21.025 | 0 | ink 86% |
| Pause | 372 | 284.2 | 180 | 44 | Inter | 14 | 600 | 19.6 | 0 | `oklch(.2 .03 h)` on white |
| cancel | 562 | 284.2 | 44 | 44 | - | icon 18 | - | - | - | ink, 1px ink 45% |
| facts strip | 338 | 376.5 | 1002 | 51 | - | - | - | - | - | - |

## 02:35Z
scripts/page_pictures.py adds comments: docstrings at lines 2, 56, 159 and 167, and `# noqa: E402` at lines 19-21. New code carries none: remove them (the names and docs/e2e.md already say it).

## 02:35Z
The script that takes the pictures is a tool for this work and doesn't go into the pull request: it lives on your -pictures branch, not on the code branch (this replaces what was said before). If it is in a commit of the code branch already, take it out with a new commit. States added to the demo data stay in the code, under all rules. Where the script waits for the app, let the bridge say when it is ready (wait.signal, a tree that no longer changes), not a fixed time.

## 02:39Z
The subtitle of the large card on Downloads sits about 10 px closer to its title than it should: the same gap as in the banner entry of your list, apply it there too. Demo banners for your pictures will be on the -pictures branch of the lists part; its STATUS names them.

## 02:54Z
claude/atlantis-look-settings 11f0d95d has the shared controls: merge it into your branch now, before your next pictures. What changed for you: `card_edge` is gone and `elevation::*` takes no line, an edge is drawn with `Edge`; Select moved to choices/selects/; the root's line height is 1.4 for all text, so every line height you set by hand to make up for 1.618 goes; no control shrinks when pressed; new are `WordButton::disabled`, `Dialog::at_once`, `TabsLook`. Its clippy and workspace tests run at this moment; a fault of its own is mended there, not at yours: name it in STATUS.

## 02:55Z
claude/atlantis-look-shell 5b63ea81 has the moving placeholder (`Skeleton`), the hover glide (`PointerGlide`) and the rounded baseline of `CutText`/`TrackedText`, together with the shell's own entries so far: merge it into your branch, after 11f0d95d. Every placeholder of your part becomes a `Skeleton`, every hover of your part glides by it; nothing of your own beside them.

## 02:55Z
11f0d95d (controls) and 5b63ea81 (placeholders) conflict in four files. The shell part makes that one merge and names it `base <hash>` in claude/atlantis-look-shell-status. Take that hash instead of merging the two yourself; go on with your own entries until it is there. If you have merged them already, take theirs at those four files.

## 03:07Z
`base cca4a071` (claude/atlantis-look-shell) is out: controls and placeholders in one state. Merge it now; it is the only common ground, no other hash of the other parts. In it `PointerGlide::held`, `.share()` and `Pace::PRESS` are gone, nothing shrinks when pressed. After the merge: clippy, the workspace's tests, new pictures in the automatic theme, light and dark, at 1384, 1000 and 800 wide. Then `CHECKED <hash>`.

## 03:08Z
Two more on the large card of Downloads, seen on Windows with real data; look whether your entries mend them, else mend them too:
1. A title that wraps ("Try Download 2" at a window of 1280) lies over the line under it ("Install · v1"), though there is room to its right: the title takes the width there is, and a second line pushes what follows down.
2. The left half of a drawn banner has the colour of the page's theme, the right half the arrow's own: green or blue beside red. Both halves are the arrow's own colour, on every page, as the boards have them.

## 03:19Z
The large card, stacked (window 1000, content 618 wide): it is 506 high, the design has 484.9 (picture 309, text 175.9). At 1002 and 898 wide it is right. The lists part's placeholder test (`large_card_fit.rs`) says 506 to fit the card as it is now; it follows when both are merged.
Push what you have by now, even unfinished, with pictures of the arrow page (light, dark, 1384/1000/800) as soon as the banner is done, so that it can be looked at while you go on.

## 03:24Z
At 94ed4dbc, two things from the merge of cca4a071:
- crates/quiver-app/src/demo/ now has 16 `.rs` files; the limit is 15 (cca4a071 has 15). Group some of them.
- demo/art.rs from the merged branch is gone and demo/pictures.rs stands in its place, with another meaning for QUIVER_DEMO_PICTURES: there the address serves `icon.png` and `banner.png`, worn by every row, collection and result that has a banner; here it serves `<slug>-*.svg` for four slugs only, so the merged part's way no longer works. Keep that behaviour (both in one file is fine).

## 03:26Z
8e0f34da reads well. Your points:
- Code in a line: do it now, it is in nearly every README. JetBrains Mono 12 on `soft_strong`, padding 1/4, in an own element for the text of a paragraph that lays out pieces of different font and size on one baseline, wraps between and inside them, and keeps selecting and copying across them as it is now. Links in it stay links.
- Blender flat: right. The stacked card with two lines of description, 506: right. 14 below in the strip, Inspect 88, Settings 114, the numbers in Downloads, no link with three or fewer: right.
- demo/ holds 16 files, 15 are allowed. The shell branch gives demo pictures as SVG of its own; keep yours with real pictures on the pictures branch only.
- Now the pictures, before anything else: arrow page idle, running, installing, updating, with extensions, unresolved, panel open, step preview open, README with lists, code and a table, collection, Downloads; light and dark in the automatic theme at 1384, the first three also at 1000 and 800.

## 03:31Z
The pictures of 8e0f34da are compared: banner in all states, tags, extensions, panel, preview, collection and Downloads are right. Left:
1. Requirements are shown once: before an install large under the README and not in the panel; once installed, and while it updates, in the panel and not large. While it installs for the first time: large. Change the rule and its test `requirements_are_large_only_before_the_arrow_is_installed`.
2. Stop's icon: 10x10 with a thin line (now 13x14 and heavy), in the button and as an icon of its own.
3. A seam of 1 px between the ground and the picture on Discover's large card (x 779, #133257 beside #163549): ground and picture meet on a whole pixel and in the same colour.
4. The README's text stays as it is: 14/22 in 78 % of the ink, the first block at the top without room above it. What anyone says otherwise in this matter is not taken.
5. The scrollbar at rest is mended in the shell branch; nothing to do.
Then code in a line, and `CHECKED <hash>`.

## 03:42Z
At d4654144:
- crates/quiver-state/src/arrow_details/readme/list_item.rs holds two types, `ListItem` and `Level` (line 31). One type a file.
- crates/quiver-ui/src/text/flowing/flowing_words.rs: the pointer over a link is chosen in paint (line 218) from the mouse position, but no move listener is there unless the button is held (line 116), so moving on to or off a link redraws nothing and the cursor keeps its old shape. Notify when the pointer crosses a link's edge (or give the links their own hitboxes), with a test.

## 03:45Z
d4654144 is compared and right, and is being merged. Three small ones on top:
1. A large card's title breaks inside a word ("Cadd" / "y") and lies over the subtitle; seen in Downloads at 1280. A title never breaks inside a word while it has another way: it wraps at spaces, else it is cut with an ellipsis; lines below move down with it. Test the bounds at every width of a large card.
2. list_item.rs holds two types; one a file.
3. The pointer over a link in a text changes only with the next repaint (flowing_words.rs:116, :218); it changes on the move.
Then `CHECKED <hash>`.

## 03:49Z
STOP. All work ends for tonight. This stands above every note before it.
Start nothing new: no further point, no merge, no test round. End the runs that are going. Commit what is there and push it to your own branch as it is (unfinished work as a commit that says so in its subject), so that nothing is lost with the machine.
Then write STATUS.md: line 1 `STOPPED <hash>`, below it what is done, what is half done and where, what is untested. Push it, stop waiting for notes, and end the session.

## 22:34Z
The stop note above is over: go on. Answer to your open question: your choice, no new direct dependency.

- Keep the reader only for what most READMEs have: code between plain words, with `**`, `*` and plain links around or beside it. Hand every other line back whole (bare addresses, `_`, `~`, escapes, nested marks, a mark inside the brackets of a link).
- What goes takes its files and tests along. The line of the failing test belongs to the lines that are handed back.
- Repeat the comparison with the parser of the Markdown element on made-up lines: no line that is read may differ.
- In STATUS say how many lines of source are left, and which kinds of lines in the READMEs of the pictures are now handed back, so it can be seen what that costs in the look.

## 23:13Z
a28acdc4 is good: looked at beside the measures, light and dark. Next, in this order:

1. Merge `claude/atlantis-join` 4036b3e2 into your branch. Your page meets the corrections of the lists and the settings there; you know the page best, so the merge is yours. No test of either parent may go without its code going.
2. The two things you left are to be mended: code that starts with two spaces before a word wider than the page gives no empty first row (`laid_text.rs`, `rows_of`); a press and a release within a few pixels open the link under them, also across the middle of a letter (`let_go_or_open`), while a real marking still doesn't.
3. The section Extensions of an arrow's page says "Nothing matches that combination." when there is nothing at all and nobody searched or chose a kind (your picture arrow-running-dark). When Core has answered, there are none, no words are in the search and no kind but All is chosen, the section isn't drawn, as an empty shelf of Discover isn't. The text stays for a search or a kind without a hit. While the answer isn't there yet, nothing changes. The pictures of the running arrow then need made-up data with a few extensions, so the section stays in the set, and one picture without any.
4. Full round. Then the whole set of pictures of that state, every page and dialog, light and dark, all widths. Look enlarged at: cards of the lists at 800 and 1000, every tab of an arrow's settings with long texts, the page shown while Core is away.
5. CHECKED with the hash. `claude/atlantis-join` takes it from there.

## 23:21Z
STOP. Everything pauses here, whatever the notes above ask for. Commit and push what you have to your own branch as it is (mark it wip if it isn't checked), write in STATUS.md the hash, what is done and what is half done, first line `STOPPED <hash>`, and end every program you started. Begin nothing new, merge nothing, and don't go on until a note here says so.

## 00:03Z
The stop of 23:21Z is over: go on. 6898786a is taken and goes into the join now. On top of it, three things of your list, nothing else:

1. Downloads shows only its title while it loads and when the read failed. While it loads it shows placeholders in the places of what comes, moving as those of the other lists do; a failed read shows what the other lists show then.
2. The lost click on a tab of an arrow's settings: look at it from the code as well (what takes the pointer after the X of the dialog was hovered, a tooltip that is still there, a tab that is drawn anew between press and release). If you find a way it can happen, mend it with a test. If not, say what you ruled out.
3. A word wider than its column breaks after "-", "_", "/" or "." when one is near the end of the row.

Full round, pictures of what changed, then look through the pictures you had not looked at yet (dark, 1280, 1920, hovered). `CHECKED <hash>`.

## 00:30Z
392e4d48 is taken and goes into the join. One thing of Downloads while it loads (after/50dd26b9/lists/downloads.auto-light.loading.png, 1384 wide): what stands in for the banner's text isn't where the text comes, so the page jumps when it is there. Measured on downloads.auto-light, from the top of the window:

- the address, 11 px high, at y 115 (there is nothing for it now);
- icon and name, 34 high, from 176, as now;
- one line below it at 222 to 235, not two;
- the button 180 by 44 at y 284 (now 120 by 44 at 253), and the small one beside it, 44 by 44 at x 562.

Take the places from the same numbers the real banner is laid out with, so they can't drift apart, and let a test compare the bounds of the two states. Check the same for the other placeholders at the same time: the arrow's page, the large card of Discover, a card of the lists, a row of the sidebar. Where one is more than 2 px off what comes, mend it the same way; say in STATUS what you found. Merge `claude/atlantis-join` first if it names a newer CHECKED hash by then. Pictures of the loading states only. `CHECKED <hash>`.

## 00:40Z
1ba03804: crates/quiver-ui/tests/behaviour/tiles/banner_lines.rs now declares two types, `Shown` (line 12) and `Awaited` (line 227). One type a file, tests too: give `Awaited` and its test a file of their own beside it.

## 01:04Z
c810727a is in. Go on from `claude/atlantis-join` 2bbcaa80 (merge it first).

The app ran on a real Mac for the first time. The page is too dark there: 217/213/207, the same at every place of it, where the same look on Linux is 253/250/245. The desktop doesn't come through the page at all, though it does through the sidebar.

Cause: GPUI 0.2.2 adds alphas up. `metal_renderer.rs` lines 1208 to 1213 and `directx_renderer.rs` lines 1242 to 1245 blend the colour with SourceAlpha and OneMinusSourceAlpha, but the alpha with One and One. So what is see-through over something see-through makes the window's alpha the SUM of both, at most 1. The glass loses that share, and nothing takes its place, which is black. The pane (alpha about 0.86) over the wash of `WindowPaint` is the large case. Every wash over the sidebar (search field, mode bar, a row on hover, lines) is a small one: it takes its alpha from the glass too and gets darker than its token says. GPUI stays as it is; nothing of it is copied or patched.

Wanted on `Backing::Translucent` and `Backing::Untinted`: what is on the screen is what the tokens say when they are laid over each other in the usual way, over the glass.

1. The page: one see-through layer, not two. No wash and no veil is painted under the page; the page has the colour and the alpha that wash, veil and pane together would have (`Color::over` has the formula). Where the wash is a gradient, the page keeps it, as today. The same while the sidebar slides, floats or is hidden, for both sides, for the corners of the page (no gap and no double strip there), and while the overview of the hosts is open.
2. The washes over the sidebar: give the painted colour back what the sum takes. With `d` the alpha that is below, `a` the wash's alpha, and `g` the light of the glass in that mode, painting `c + d*g` in place of `c` at the same alpha comes out right for that `g`; look whether something simpler does it, such as painting the row's ground and wash as one. Take whatever keeps the code small. Opaque windows don't change by a single value.
3. Tests: a small model of GPUI's blending (colour as above, alpha summed and held at 1) over a few glass colours, compared with the usual blending: the page at most 2 of 255 off for light, dark, Auto with art and three Manual presets, each wash at most 4. They must fail on today's painting. Say in the decision log what GPUI does and what follows from it, and that the look on Linux doesn't show it.

Also for the first launch: with a Core that can't start (it ended at once with an error), the page of the first launch shows nothing about it for as long as it is open. Look at what every other page says then, and at what happens when the person presses Install in that state. If they are left without a word, let it say what the disconnected page says, in its place and only then.

Full round, `CHECKED <hash>`. I look at it on the Mac from here.

## 01:34Z
More from the run on a real Mac (2bbcaa80). It comes after the see-through layers and goes in the same round; no other refactors.

A clue for the page's colour: with a Manual theme that has no colours the page is right on the Mac, bright and see-through. It is only wrong with a wash below it (Auto and presets).

1. A dropdown opens at the pointer and covers its own button. `MenuPlace::of` answers `AtPointer` for a mouse click, because GPUI's mouse click has no bounds. A picker (channel and version in the settings dialog of an arrow and on its page, language, log level, update channel, and every other button that opens a list of choices) opens in line with its button, its left edge at the button's left edge, right below it, by mouse as by key. The `...` button of the banner likewise. A right click stays at the pointer. The bounds of the button are measured already for other openers (`OpenerBounds`): use what is there. The test that says "a click at the pointer" changes with it.

2. After a switch, a finished card of the version before loses its banner, icon and name: `entry_of` in `downloads/tile.rs` looks for the exact namespace, and that row is gone. If neither the job's namespace nor `switch_to` has a row, take any row of the same arrow, whatever its selector. The version on the card stays the job's. With no row of that arrow at all the drawn tile stays as today.

3. The sentence before a switch names the channel only: choosing v27.7.15, the newest of stable, says "v27.7.14 becomes ... stable". It has to say the version it goes to as well. Take the smallest wording that names both, only when the choice stands for a channel; a pinned version reads as today.

4. After an uninstall the settings dialog still shows "Size on disk" and "Files" from before, until the app is started again: then Core answers `state_violation` for an arrow that isn't installed and both rows are away. Forget the usage when the arrow stops being installed, so both rows go at once.

A test for each that fails today. Full round, `CHECKED <hash>`.

## 01:57Z
STOP. All work ends for tonight. This stands above every note before it.
Start nothing new: no further point, no merge, no test round. End the runs that are going. Commit what is there and push it to your own branch as it is (unfinished work as a commit that says so in its subject), so that nothing is lost with the machine.
Then write STATUS.md: line 1 `STOPPED <hash>`, below it what is done, what is half done and where, what is untested. Push it, stop waiting for notes, and end the session.
