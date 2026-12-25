WORKING code in a line of the README; pictures 1b9c4e8b, after/8e0f34da
2026-12-25T03:28:12Z

## Open questions and contradictions
- Entry 6, code in a line: the ground is `soft_strong`, but GPUI's runs of one text share one size and the Markdown element sets no family for them, so it stays Inter 14 without the 1/4 padding (`overview/readme_text.rs`). JetBrains Mono 12 needs an own element for inline text with its own selection. I would leave it for a change of its own.
- Entry 3: measured on the real banner files, one colour covers 0.33 to 0.61 of the edge of 7-Zip, Discord, DOOM, Go, Krita, Pumble, Raycast, VLC and WinRAR (shaded at 0.7), and 0.75 to 1.0 of Docker, Obsidian, Slack and VS Code (flat). Blender has 0.93 and stays flat; its edge is nearly black from top to bottom (#181911 to #070705). No single threshold shades Blender and keeps Docker flat.
- Stacked card, 506 against 484.9 at 618 wide: that is the second line of the description and no other rule. With one line the card is 484.9 (test `banner_lines.rs`), with two it is 505.9.
- Entry 19: the cells have 14 below, not 0: only then is the strip 94 high as in the table (heading, label 12, 10, number 40).
- Downloads: the three numbers of the table (icon 175.1, description 216.8, button 284.2) fit an address of two lines and a title row 0.06em taller than its icon. Taken so.
- Inspect is 88 wide and Settings with a number 114; the 103.1 and 107.9 of the table hold the empty room that isn't to be copied.
- Entry 20: with three or fewer found there is no link any more; Enter in the field still opens the search.

## Pictures
In after/8e0f34da of the -pictures branch, automatic theme, each with -light and -dark, plain names are 1384 wide, -1000 and -800 the narrow ones:
idle `arrow-absent`, `arrow-ready`; running `arrow-stoppable`; installing `arrow-installing`; updating `arrow-updating`; extensions `arrow-extensions`; panel and steps `arrow-absent`, `arrow-absent-preview`; README with lists, code and a table `arrow-absent-…-scrolled`; unresolved and collection `collection`; Downloads `downloads`.

## Report
| entry | state | measured |
|---|---|---|
| 1 gaps | done | 1002 wide: address 26, title 72.9, description 121.4, button 194 from the banner's top, all within 1 px; also 898, 760, 618, 600, collection, Downloads |
| 2 outlines | from the base | seen at the panel and the preview |
| 3 ground | done | threshold 0.7 |
| 4 address | done | breaks after a slash, inside a piece only when it is wider than the line |
| 5 headings | done | 22.5, 20, 17.5 high; 24 above, 10 below |
| 6 lists, code, tables | done except code in a line | text 18 from the left; block 12/19.2, 10/12; table 12.5 |
| 7 one row | done | block 224x44, shrinks when four buttons stand beside it; Stop or Start, the menu, pause and cancel stay as icons |
| 8 loading | from the base | looked at with and without a card |
| 9 unresolved | done | 20 high, as wide as its words |
| 10 to 18 | done | panel: Maintainers, Network, Requirements, Runs on 72.3, Links 94.6; whole panel 641.9 |
| 19 | done, decimals stay solid | strip 94 |
| 20, 21 | done | |
| 22 | from the base | |
| 23 | gone with entry 1 | |
| 03:08 title that wraps, two colours | done | the title takes the whole width; both halves the arrow's own colour |

Checks on 8e0f34da: fmt clean; workspace tests 3357 passed, 0 failed, 48 ignored; clippy with -D warnings clean; check-layout, check-deps, check-ids ok. Two reviews run now.

Not done: nobody has looked at it on Windows or macOS.
