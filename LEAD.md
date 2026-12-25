## 02:18Z
This is the list. Who does what, where lists overlap:
- Entry 1: the moving placeholder itself is made by the session "shell"; its STATUS (claude/atlantis-look-shell-status) will say `shared <hash>`: merge that hash and use it. Begin with entries 5 to 8 and 10 to 13 until it is there.
- Entries 2, 3 and 4 are yours, and with them the placeholders of all pages with cards: Discover, Library and Popular (a row of chips 28 high at y 128, cards from y 184), Collections, a collection (large card 1002 wide at (338,68) with its art 561.1x280.5 at the right, then 8 cards 240 wide in 4 columns from y 443.7), Search (6 cards from (560,140) in 3 columns, beside the filters). The placeholder has the page's own columns at every width. The bars under a card: 12 high in lines of 16.2, 100 % and 70 % wide, radius 3. The arrow page and the sidebar are done by "shell".
- Entry 7: no change of the interface of Core. The answer of the list has no banner; read the details of the collections that are shown (the answer has icon and banner), one request for each, kept with the list, a card without them until they are there; a failure leaves the drawn look.
- Entry 8: the design holds: "In your library" is what has a row in the library or is installed; an arrow that is only known through a followed collection is under "From the network". `is_held` and its comment go if nothing else needs them.
- Entry 9: leave it, it is looked at on a Windows machine.
- Entry 10: while a banner loads the card shows the placeholder for its art; when it fails, the complete drawn look.
- Entries 13, 14, 16, 19 and 20 are done by "settings" (its STATUS will say `controls <hash>`: merge it when it is there and measure again), entry 15 by "shell". Entry 17: "settings" gives the root a line of 1.4; you check your places after merging.
- A number that contradicts what you measure or another number here: say so in STATUS with both, and take the one that makes the picture right.

# Lists: Discover, Library, Popular, Collections, Search, Downloads, extensions

What makes the area look wrong overall:

1. Everything that loads is a still, flat grey block of the wrong shape. Nothing moves, and the real cards don't land where the blocks were.
2. Discover loads without its large card, so the whole page jumps down by about 320 px when the answer arrives.
3. Small parts inside every card are off: badge glyphs are 16 instead of 12, titles sit 2 px too high, and on Windows they also look bold.
4. Rows on Downloads and on an app's extension search are 16 to 19 px too far apart, because each caption reserves room for lines it doesn't have.
5. Some cards show the wrong content: collections have a drawn letter instead of their own picture, and "In your library" lists arrows marked "Not installed".

All positions are relative to the window, at 1384x844 (sidebar 294, page padding 30 top, 44 sides, 64 bottom, content 1002 wide), unless a width is named. `w` is the width of a card.

## Differences

1. [big] Loading, on Discover, Library, Popular, Collections, a collection and Search. The design draws no loading state; the values here come from the model for what the design leaves out. A placeholder has a muted fill (here `soft_strong`) with a sheen running over it: a linear gradient at 120 degrees, transparent at 40 %, highlight at 50 %, transparent at 60 %, twice as wide as the window, moving left by two window widths every 2 s, linear, without end, started 1 s in. The gradient is fixed to the window, so one sheen crosses all blocks together, not one per block. Highlight: white at 64 % in light, white at 4 % in dark. The app: still blocks filled with `soft_strong`, no sheen (`crates/quiver-app/src/views/grid_page/states.rs:37-59`). Change: one shared placeholder element in `quiver-ui` that paints the fill and the window-wide sheen, used by every loading state. With reduced motion the blocks stay still. Corners: the model rounds its blocks by 6 px, but cards here are square, so keep the picture block square.

2. [big] The shape of a loading card, same screens: a card is a picture of `w` x `w/2`, then 9 px, then two caption lines of 16.2 each, so a row is `w/2 + 41.4` high and the next starts 22 lower. The app: picture, then 10 px, then one bar 12 high and 70 % wide (`grid_page/states.rs:9-11,43-52`). The reserved row height is right, the drawing in it is not. Change: picture block, then two bars, each 12 high and centred in its 16.2 line, the first starting 9 px below the picture; first bar full width, second 70 %, radius 2. (The bars' height, widths and radius are a proposal; no source gives them.)

3. [big] Discover while loading: the finished page is the title, the large card (at y 98, 1002x280.5; 251 high at a window of 1280), then shelves 40 px apart. The app: title, a "Popular" header and six blocks; no large card, no chips, no "View all" (`home/parts/shelf.rs:87-89`, `home/parts/mod.rs:21-33`, `quiver-state/src/home/model.rs:109`). When the answer arrives, everything moves down by the large card plus 40 (320.5 px). Change: while loading, draw a placeholder for the large card at the height the real one will have at that width, then the Popular header with a row of chip placeholders (28 high, radius 3, gap 8, 14 below the rule, 18 above the cards), then the cards. Nothing may move when the content replaces them.

4. [big] Discover on a second start: a picture of the running app shows neither the large card, nor Popular, nor placeholders. The placeholder is drawn only when the answer is empty and a refresh is already running (`quiver-state/src/home/model.rs:109-111`), so an empty answer with no refresh yet shows nothing. Change: show the placeholders whenever nothing has been received yet, until the first answer or a failure.

5. [big] Badge on a card (Running, Update, Updating, Needs attention): the design: glyph 12x12, gap 6 to the text, 8 px padding, 22 high; "Running" is 77.9 wide. The app: glyph 16x16, "Running" about 82 wide (`crates/quiver-ui/src/badges/badge.rs:72` sets no size, so the default 16 of `spinners/status_glyph.rs` applies). Change: give the glyph a size of 12 there.

6. [big] Row height on Downloads (queue and finished) and in the extension search of an app. The design: a row is as high as its tallest card. A caption with a heading is 16.2 + 3 + its description lines (one line: 35.4; never less than 32), 9 px below the picture; the next row starts 22 lower. At 1384 the queue's rows are 228.7 apart. The app: every card reserves heading + 3 + two lines (60.6 with the gap), whatever it holds: rows are 244.9 apart, and cards without a heading in the extension search leave 19.2 px of empty room (`crates/quiver-ui/src/tiles/tile_caption.rs:27-33`, `tiles/card_grid.rs:54-63,151-165`). Everything below moves too: the Finished heading, "Clear all", the "Searched ... sources" line (61 instead of 42 px under the pictures). Change: measure per row, using the tallest caption in that row; count the heading only for cards that have one.

7. [big] Collection cards, on Discover's Collections shelf and on Collections: the design: the collection's own banner with the banner title (22 px, shade). The app: always the drawn letter art, because the list's data has no banner and no icon (`crates/quiver-state/src/domain/collection.rs:19-26`, `dto/collection.rs:34`). Change: carry `banner` and `icon` in the list item and pass them to the card. This needs the data from the list answer or from each collection's details; see "Not decided".

8. [big] Search, the group "In your library": the design: only arrows in the user's library; all others are under "From the network". The app: also every arrow known from a followed collection, so the group is full of cards that say "Not installed" (`crates/quiver-state/src/search/results/shelves.rs:25`, `domain/search.rs:66-68`). Change: put an arrow there only if it has a library row or is installed. A comment in the code says the present rule is on purpose; see "Not decided".

9. [big] Titles in the display face on Windows (page title, shelf titles, card names) look bold. The design: Space Grotesk 600; a stem of the 44 px title is 5.06 px wide. The app on Windows: 5.76 px, wider than the real Bold (5.54), and 12 % more ink in the word "Discover". On Linux the app equals the design exactly. Change: find out on Windows which face is loaded and how text contrast is set, then make the stem match the design to within 0.3 px. Do not lower the weight for all systems.

10. [big] A card whose banner is loading or has failed. The design has two looks only. With a banner: the picture, a shade and a 22 px title, no publisher. Without: drawn art, a 28 px mark, a 24 px title with the publisher below, no shade. The app mixes them: drawn art below, with the banner's shade and 22 px title above and no publisher (`crates/quiver-ui/src/tiles/tile_art.rs:212-217,227-231`). Change: a failed banner gets the complete drawn look. While it loads, use the placeholder of entry 1 or the complete drawn look, never the mix.
    - The second title painted over "Minecraft Server" in an older picture was this case and was not meant: the drawn art still carried its own title then. In today's code the name appears once.
    - Banners that already carry the product's name (Codex, Discord, 7-Zip and others) still get the card's name over them in the design. That is meant; keep it.

11. [small] Card titles sit too high, on every card. The design: line height 1. Banner title 22/22 with the shade block 68 high; drawn title 24/24. The app: line height 1.2 (`crates/quiver-ui/src/tiles/art/art_text.rs:12`), so the banner title is 2.2 px too high and its shade begins 4.4 px too high (72.4 high); the drawn title is 2.4 px too high. Change: line height 1, and make sure descenders (g, p, y) are not cut off.

12. [small] Search, the top row: the design: "Relevance", "Name", "Stars" are always at the right, and there is no text about searching. The app: adds "Searching the network..." after the count and shows the three words only when results can be sorted (`crates/quiver-app/src/views/search/parts/top.rs:23-41`). They appear late and the row changes. Change: always draw the three words, disabled while there is nothing to sort; remove the text and let the placeholders show the waiting. Keep the message for a search that failed.

13. [small] Search, group labels: the design: the label's box is 12 high (10 px text) and the cards start 14 below it (label y 114, cards y 140). The app: the box is 10 high, so the cards start at y 138, and each further group is another 2 px off (`crates/quiver-ui/src/text/ruled_label.rs:29`). Change: line height 12.

14. [small] Search, captions of the filter column (FOR, TYPE, TAGS, SOURCE): the design: 13 high. The app: 14 (`crates/quiver-app/src/views/caption.rs:6`), so the field is 1 px low (90 instead of 89), the tag rows 2, the source rows 3. Change: 13.

15. [small] Search, the field under FOR: the design: text starts 32 px from the field's left edge, placeholder in `muted_foreground` at 90 %. The app: text starts at 30 and the placeholder is at 100 % (`crates/quiver-ui/src/fields/search_input.rs:23-31`). Change: 2 px more before the text; placeholder at 90 %.

16. [small] The extensions section on an arrow's page: the design: tabs 36.2 high (8 + 18.2 + 8 + 2 px line), cards 16 below, at y 472.7. The app: the tabs set no line height, so the text line is 21 and the tabs are 39 high; the cards sit 2.8 px low (`crates/quiver-ui/src/choices/tabs.rs:87,139-146`). Change: line height 18.2 on the tabs.

17. [small] Quiet text with no line height of its own. One cause: the framework's default is 1.618, the design's is 1.4. "No downloads": 18.2 high, app 21 (`downloads/parts/empty.rs:21-29`). Search's "nothing" sentences: 18.2, app 21 (`search/parts/results.rs:112-125`). "No apps" and "No tags" (`search/parts/filters.rs:77-87`), the notice of an empty page (`grid_page/states.rs:27-32`), a card that could not load (`crates/quiver-ui/src/tiles/unloaded_tile.rs`). Change: 1.4 times the text size, best set once for the page.

18. [small] Empty pages (Library, Popular, Collections, Discover): the design draws none of these. Its one empty pattern is at the left: a column aligned to the start, gap 10, 90 px above and below. The app: centred, 18 px semibold, 96 around, gap 16 (`grid_page/states.rs:13-35`). Change: align to the content's left edge (x 338), gap 10, 90 above and below.

19. [small] Hover: the design: the fill of chips, filter rows and small buttons fades in over 0.12 s; round buttons 0.15 s. The app: the fill changes at once (`crates/quiver-ui/src/choices/chip.rs:129`, `choices/filter_row.rs:121`). Change: fade the fill over 120 ms, both ways. No other movement.

20. [small] "View all" and the sort words: the design: line 16.8 high. The app: 16 (`crates/quiver-ui/src/buttons/word_button.rs:17`). Change: 16.8.

## Equal, leave as it is

- Page padding, page title, back link, 40 between shelves, header rule, chips, columns and gaps, badge position, mark, dot pattern, large letter, corner buttons, drop line, "Clear all".
- Hover on a card: picture up 30 px in 40 ms, back in 300 ms, 30 px strip below.
- The progress row on Downloads: 52 high, percent 24/600, words 13/600, gap 20. The "on disk" number is left out on purpose.
- Extension cards offer one action on hover: Install, or Update when there is one.
- Columns: at most 3 (Continue, Popular shelf, Search, Downloads, extensions) or 4 (library, Popular page, collections), as many as fit with cards of at least 190. The design keeps 3 or 4 at every width, which gives cards of 56 to 130 px at a window of 800. The app's rule is better there; at 1280 and wider both are the same: 290 and 214 at 1280, 374.7 (three) at 1920.

## Values for a test

Window 1384x844, light. Colours below use hue 275, the hue of the design's Discover page; the hue follows the theme. `foreground` oklch(0.2 0.0237 275), `muted_foreground` oklch(0.45 0.0237 275), `line` oklch(0.2 0.0237 275 / 0.14), `soft` the same at 0.06, `soft_strong` at 0.11, `card` oklch(1 0.00237 275), `pane` oklch(0.986 0.00553 275), `tint` oklch(0.5 0.1343 275). Dark: `foreground` oklch(0.95 0.01 h), `muted_foreground` oklch(0.74 0.03 h), `card` oklch(0.25 0.028 h), `pane` oklch(0.205 0.024 h), `line` foreground at 0.14.

Fonts: SG = Space Grotesk, IN = Inter, JB = JetBrains Mono. "-" = does not apply or not measured. Text widths depend on the words.

| Element | x | y | width | height | font | size | weight | line height | letter spacing | colour |
|---|---|---|---|---|---|---|---|---|---|---|
| Discover: title | 338 | 30 | 1002 | 44 | SG | 44 | 600 | 44 | -1.76 | foreground |
| Discover: large card | 338 | 98 | 1002 | 280.5 | - | - | - | - | - | - |
| Discover: Continue header | 338 | 418.5 | 1002 | 37.2 | SG | 22 | 600 | 24.2 | -0.66 | foreground, 1 px line below |
| Discover: Continue, card 1 | 338 | 473.7 | 324.7 | 162.3 | - | - | - | - | - | - |
| Discover: Continue, card 2 | 676.7 | 473.7 | 324.7 | 162.3 | - | - | - | - | - | - |
| Discover: Continue, card 3 | 1015.3 | 473.7 | 324.7 | 162.3 | - | - | - | - | - | - |
| Card 1: badge "Running" | 574.8 | 483.7 | 77.9 | 22 | IN | 11 | 600 | 11 | 0 | on card, radius 2 |
| Card 1: badge glyph | 582.8 | 488.7 | 12 | 12 | - | - | - | - | - | as the badge text |
| Card 1: banner title | 352 | 602.1 | - | 22 | SG | 22 | 600 | 22 | -0.88 | white |
| Card 1: title shade | 338 | 568.1 | 324.7 | 68 | - | - | - | - | - | transparent to black 0.55 |
| Card 1: caption, 2 lines | 338 | 645.1 | 324.7 | 32.4 | IN | 12 | 400 | 16.2 | 0 | muted_foreground |
| Card 1, hover: strip | 338 | 606.1 | 324.7 | 30 | JB | 10 | 400 | 10 | 0 | foreground on card |
| Discover: Popular header | 338 | 717.4 | 1002 | 37.8 | SG | 22 | 600 | 24.2 | -0.66 | foreground |
| Discover: "View all" | 1276.9 | 725.4 | 45.1 | 16.8 | IN | 12 | 600 | 16.8 | 0 | muted_foreground |
| Discover: chip "All" | 338 | 769.2 | 39 | 28 | IN | 12 | 600 | - | 0 | foreground |
| Discover: chip "browser" | 385 | 769.2 | 71.7 | 28 | IN | 12 | 600 | - | 0 | foreground |
| Library: back link | 338 | 30 | - | 24 | JB | 11 | 500 | 11 | 0.66 | foreground |
| Library: title | 338 | 66 | 1002 | 44 | SG | 44 | 600 | 44 | -1.76 | foreground |
| Library: chips | 338 | 128 | - | 28 | IN | 12 | 600 | - | 0 | foreground |
| Library: cards 1 to 4 | 338, 592, 846, 1100 | 184 | 240 | 120 | - | - | - | - | - | - |
| Collections: card 1 | 338 | 138 | 240 | 120 | - | - | - | - | - | - |
| Collection: large card | 338 | 68 | 1002 | - | - | - | - | - | - | - |
| Search: "FOR" | 338 | 70 | 190 | 13 | JB | 10 | 500 | 13 | 0.9 | muted_foreground |
| Search: field | 338 | 89 | 190 | 30 | IN | 12.5 | 400 | - | 0 | foreground at 0.07, radius 9 |
| Search: filter row 1 | 338 | 123 | 190 | 30 | IN | 13 | 400 | 18.2 | 0 | foreground |
| Search: "TAGS" | 338 | 235 | 190 | 13 | JB | 10 | 500 | 13 | 0.9 | muted_foreground |
| Search: "SOURCE" | 338 | 606 | 190 | 13 | JB | 10 | 500 | 13 | 0.9 | muted_foreground |
| Search: count | 560 | 76 | - | 12 | JB | 10 | 500 | 12 | 0.9 | muted_foreground |
| Search: "Relevance" | 1193.4 | 73.6 | 60.1 | 16.8 | IN | 12 | 600 | 16.8 | 0 | foreground |
| Search: "Name" | 1265.4 | 73.6 | 33.3 | 16.8 | IN | 12 | 400 | 16.8 | 0 | muted_foreground |
| Search: "Stars" | 1310.7 | 73.6 | 29.3 | 16.8 | IN | 12 | 400 | 16.8 | 0 | muted_foreground |
| Search: group label | 560 | 114 | - | 12 | JB | 10 | 500 | 12 | 0.9 | muted_foreground |
| Search: cards 1 to 3 | 560, 824.7, 1089.3 | 140 | 250.7 | 125.3 | - | - | - | - | - | - |
| Search: nothing found | 560 | 116 | - | 18.2 | IN | 13 | 400 | 18.2 | 0 | muted_foreground |
| Downloads: title | 338 | 30 | 1002 | 44 | SG | 44 | 600 | 44 | -1.76 | foreground |
| Downloads: large card | 338 | 96 | 1002 | 280.5 | - | - | - | - | - | - |
| Downloads: progress row | 338 | 376.5 | 1002 | 52 | IN | 13 | 600 | 18.2 | 0 | foreground; white on tint |
| Downloads: percent | 354 | - | 42.1 | 24 | SG | 24 | 600 | 24 | -1.2 | as the row |
| Downloads: Queue heading | 338 | 460.5 | - | 24 | SG | 20 | 600 | 24 | -0.6 | foreground |
| Downloads: queue, card 1 | 338 | 496.5 | 324.7 | 162.3 | - | - | - | - | - | - |
| Downloads: queue, caption 1 | 338 | 667.9 | 324.7 | 35.4 | IN | 12 | 600, then 400 | 16.2 | 0 | foreground, then muted_foreground |
| Downloads: queue, row 2 | 338 | 725.2 | 324.7 | 162.3 | - | - | - | - | - | - |
| Downloads: Finished heading | 338 | 964 | - | 24 | SG | 20 | 600 | 24 | -0.6 | foreground |
| Downloads: "Clear all" | 1267.5 | 964.5 | 72.5 | 28 | IN | 12.5 | 500 | - | 0 | foreground |
| Downloads: finished, card 1 | 338 | 1004.5 | 324.7 | 162.3 | - | - | - | - | - | - |
| Downloads: "No downloads" | 338 | 102 | - | 18.2 | IN | 13 | 400 | 18.2 | 0 | muted_foreground |
| Arrow page: extensions title | 338 | 425.6 | - | 26 | SG | 20 | 600 | normal | -0.6 | foreground |
| Arrow page: tabs | 427.7 | 420.5 | - | 36.2 | IN | 13 | 600 chosen, else 400 | 18.2 | 0 | foreground, else muted_foreground |
| Arrow page: extension card 1 | 338 | 472.7 | 324.7 | 162.3 | - | - | - | - | - | - |

## 02:19Z
- taffy 0.9.0 leaves `gap` out as soon as one child of a row or column has an auto margin and there is room left. `quiver-app/src/views/search/parts/top.rs:38` has that pair (`ml_auto` beside `gap`): margins on the children instead. Look for it in every file of your area; it explains distances that are missing though the constant is right.

## 02:35Z
The script that takes the pictures is a tool for this work and doesn't go into the pull request: it lives on your -pictures branch, not on the code branch (this replaces what was said before). If it is in a commit of the code branch already, take it out with a new commit. States added to the demo data stay in the code, under all rules. Where the script waits for the app, let the bridge say when it is ready (wait.signal, a tree that no longer changes), not a fixed time.

## 02:36Z
From a clean start on Windows, belongs to your placeholders and shelves on Discover:
a) Seen once: Core had 8 and 6 arrows in its two shelves, and the open window still showed Discover without them 15 s later. Find why the page doesn't hear of it (the event of a refreshed home, a lost event while the connection was coming up, a read that answered 503 in the first seconds) and mend it with a test: a shelf that is filled later always appears by itself.
b) A clean home answers /v0/home with 503 for the first seconds, then with shelves that have no `refreshed_at`: placeholders are right until each shelf is stamped, each shelf by itself. A shelf that comes back empty goes, without a jump of what is below it while someone looks at it.

## 02:39Z
Pictures: most demo arrows have no banner, so a card with a banner, a cover with a gradient, a light title on a picture can't be compared. For the pictures only, on your -pictures branch and never on the code branch, give the demo five or six arrows a banner and an icon: drawings of your own (a flat dark one, a light one, a busy one, one without its own icon), no product's logo. Name the files in STATUS, the other three use them too.

## 02:41Z
From a read of 14e1d7e4:
- `crates/quiver-app/src/views/collections/media_feed.rs` is compiled by nothing: no `mod media_feed;` in `views/collections/mod.rs` and no caller of `start_media_feed`, so no collection card gets its picture (the build will not complain). Wire it where the followed list is followed (Collections and Discover's shelf) and test that the pictures arrive.
- Once wired: a reconnect makes `grid_page/reading.rs` read the list again, which replaces the items with empty `media` while the epoch stays the same, so `AskedMedia` (`quiver-state/src/collections/media.rs`) asks for nothing and the pictures are gone. Keep what was read and give it to the new list.
- `crates/quiver-state/src/queries/home_feed.rs` holds two types, `Moment` and `HomeFeed`: one file each.

## 02:42Z
b) of the note of 02:36Z, taken back: an empty shelf goes at once, wherever the page stands, and what is below moves up. No kept room, no memory of it: a hole on the first page a new user sees is worse than one move.

## 02:54Z
claude/atlantis-look-settings 11f0d95d has the shared controls: merge it into your branch now, before your next pictures. What changed for you: `card_edge` is gone and `elevation::*` takes no line, an edge is drawn with `Edge`; Select moved to choices/selects/; the root's line height is 1.4 for all text, so every line height you set by hand to make up for 1.618 goes; no control shrinks when pressed; new are `WordButton::disabled`, `Dialog::at_once`, `TabsLook`. Its clippy and workspace tests run at this moment; a fault of its own is mended there, not at yours: name it in STATUS.

## 02:55Z
claude/atlantis-look-shell 5b63ea81 has the moving placeholder (`Skeleton`), the hover glide (`PointerGlide`) and the rounded baseline of `CutText`/`TrackedText`, together with the shell's own entries so far: merge it into your branch, after 11f0d95d. Every placeholder of your part becomes a `Skeleton`, every hover of your part glides by it; nothing of your own beside them.

## 02:55Z
11f0d95d (controls) and 5b63ea81 (placeholders) conflict in four files. The shell part makes that one merge and names it `base <hash>` in claude/atlantis-look-shell-status. Take that hash instead of merging the two yourself; go on with your own entries until it is there. If you have merged them already, take theirs at those four files.

## 03:04Z
after/9058354f: Library, Collections, Search and the queue's cards match. Left:
1. While Search is loading it says "0 results", "No apps", "No tags": it doesn't know that yet. Placeholders there, the words only when the answer is in.
2. The large card's placeholder is two greys (225 and 202): one colour, as in the arrow page's placeholder of the shell part.
3. Sort words are 16 high, 16.8 wanted.
4. Downloads, the progress line: "43.5 MB on disk" after the time left. If the app has it and the demo lacks the number, give the demo one; if the app has no such word, add it: it stands there while a job knows how much it has written.
After `base` of the shell part: the moving placeholders, the hover glide, then the dark ones, hover, the other widths, all in the automatic theme too, and Discover with a collection's banner.
The large card's title, its gap and its icon come from the page part.

## 03:04Z
Point 4 of the last note ("on disk" in the progress line) is taken back: `received` is the bytes on the disk and stands on the right already. Nothing to do there.

## 03:07Z
`base cca4a071` (claude/atlantis-look-shell) is out: controls and placeholders in one state. Merge it now; it is the only common ground, no other hash of the other parts. In it `PointerGlide::held`, `.share()` and `Pace::PRESS` are gone, nothing shrinks when pressed. After the merge: clippy, the workspace's tests, new pictures in the automatic theme, light and dark, at 1384, 1000 and 800 wide. Then `CHECKED <hash>`.

## 03:18Z
d7c04b67 is right so far. `Skeleton::square()`: add it yourself in quiver-ui, the shell part doesn't touch it any more; every placeholder of a picture that is square on the page (cards, the large card, the arrow page's banner) uses it, text bars keep their corners. Library's loading: as many chip blocks as the page has chips, three.

## 03:38Z
9a443f39 is right: Discover, Library, Search, Collections, Downloads, loading, dark and the narrow widths. The large card's gaps and heights come from the page branch. One thing left: Search at 800, "12 results" and the sort words under it touch; 8 px between the two lines when they wrap. Then the full round and `CHECKED <hash>`.

## 03:44Z
Seen on Windows: on narrow cards the title lies over the icon (Downloads at a window of 998, Search at 998 and 1202; a card about 190 wide, drawn, with icon, owner line and badge). Icon, title and owner never overlap, down to the narrowest card there is; the boards' smallest drawn card has the same order. Test the bounds at the narrowest width of every grid. With it the round and `CHECKED <hash>`.

## 03:45Z
effbe1f2 is being merged. "No downloads" before the queue is read: right, nothing until it is known.
Left: the note before this one (title over the icon on narrow cards). As a new commit on top, then `CHECKED <hash>`.

## 03:49Z
STOP. All work ends for tonight. This stands above every note before it.
Start nothing new: no further point, no merge, no test round. End the runs that are going. Commit what is there and push it to your own branch as it is (unfinished work as a commit that says so in its subject), so that nothing is lost with the machine.
Then write STATUS.md: line 1 `STOPPED <hash>`, below it what is done, what is half done and where, what is untested. Push it, stop waiting for notes, and end the session.
