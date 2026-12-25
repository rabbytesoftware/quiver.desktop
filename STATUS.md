WORKING CHECKED d4654144
2026-12-25T03:43:55Z

## Open questions
None. The demo reads `QUIVER_DEMO_PICTURES` as in the shell branch again; the pictures by name come from `QUIVER_DEMO_PICTURES_BY_NAME`.

## Pictures
after/d4654144 of the -pictures branch (6ba21b06): 200 pictures with their trees, automatic theme, -light and -dark; plain names are 1384 wide, others end in their width. `tool/` has the script.

## Report
| entry | state | measured |
|---|---|---|
| 1 gaps | done | 1002 wide: address 26, title 72.9, description 121.4, button 194 from the banner's top, all within 1 px; also 898, 760, 618, 600, collection, Downloads |
| 2 outlines | from the base | seen at the panel and the preview |
| 3 ground | done | threshold 0.7 |
| 4 address | done | breaks after a slash, inside a piece only when it is wider than the line |
| 5 headings | done | 22.5, 20, 17.5 high; 24 above, 10 below |
| 6 lists, code, tables | done | text 18 from the left; block 12/19.2, 10/12; table 12.5; code in a line JetBrains Mono 12, 1/4 |
| 7 one row | done | block 224x44, shrinks when four buttons stand beside it; Stop or Start, the menu, pause and cancel stay as icons |
| 8 loading | from the base | looked at with and without a card |
| 9 unresolved | done | 20 high, as wide as its words |
| 10 to 18 | done | panel: Maintainers, Network, Requirements, Runs on 72.3, Links 94.6; whole panel 641.9 |
| 19 | done, decimals stay solid | strip 94 |
| 20, 21 | done | |
| 22 | from the base | |
| 23 | gone with entry 1 | |
| 03:08 title that wraps, two colours | done | the title takes the whole width; both halves the arrow's own colour |

| 03:31 requirements once | done | large while absent, removed or first installing; beside while installed or updating |
| 03:31 stop | done | 10x10, line 1 |
| 03:31 seam | done | the art's width is a whole pixel; steps of 0 to 1 per channel across x 779 in five runs, light and dark |

Checks on d4654144: fmt clean; workspace tests 3365 passed, 0 failed, 48 ignored (the scenarios of the box, not run here); clippy with -D warnings clean; check-layout, check-deps, check-ids ok.

Two reviewers who wrote nothing went over 94ed4dbc and the pictures of 8e0f34da. What was right in it is mended: a README that crashed the reading (wide spaces under an item), a fence right under a heading, rules and indented code read as lists, numbers, headings in HTML, tables and code blocks that shrank at some widths, the bar of a quote in dark, the count of "All N extensions". The code in a line came after that; its review runs.

## Not done, not certain
- A line of the README goes to the new element only when it has code and every mark in it is understood. Images, HTML, reference links, entities, mail addresses and table cells stay with the Markdown element: code there is still Inter 14.
- Marking works within one block, as before, not across blocks.
- Nobody has looked at it on Windows or macOS.
