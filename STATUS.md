STOPPED b4857d32
2026-12-26T01:58:36Z

- **Done:** both notes, 01:04Z and 01:34Z. b4857d32 is the checked state, reported below. Everything is pushed.
- **Half done:** nothing.
- **Untested:** macOS and Windows, where the see-through layers and the place of the menus have to be looked at, and the 48 E2E scenarios of the box. No test holds that each control of the hosts' rail uses the rail's glass.
- The open questions below still stand.

Goes on from claude/atlantis-join 2bbcaa80 (merged as ffba048b).

## Open questions
- **Washes and lines on the page** (`crates/quiver-theme/src/tint.rs`, `soft`, `soft_strong`, `line`) and shadows still lose glass on macOS and Windows. By the arithmetic up to about 15 of 255 too dark on a bright desktop. Their tokens also stand on opaque cards, so they need a second place like the sidebar's. Not asked for, not done. I would do it if it shows on the Mac.
- **The texture of a Manual theme** loses glass as well (`crates/quiver-ui/src/painted_window/window_paint.rs`).
- **Quiver's own page in the first launch** also says that Core is away. A test had set `Disconnected` there and installed nevertheless; it now sets `Starting` (`crates/quiver-app/src/views/first_launch/tests.rs`, `install_on_the_page_takes_its_four_steps`). If Install should work there without a Core, say so.

## See-through layers (01:04Z)
1. **The page is one layer.** `WindowPaint` paints veil and fill as one beside the page, and veil, fill and pane as one in its place. `AppFrame` says where the page is: both sides, docked, hidden, floating, and with the hosts open. A gradient stays. Edges lie on whole pixels. In a round corner two shapes meet; where they share a pixel it can be up to 24 of 255 darker.
   Checked on Linux with a see-through window forced in a build that is not committed: the alpha read from the window is 220 of 255 on the page (0.863) and 116 in the sidebar (0.455), so nothing lies under the page. Linux blends alpha the usual way, so the sum itself is only checked by the model.
2. **Washes over the sidebar** go through `SidebarGlass::wash`: search field, mode bar, tabs, rows, lines, buttons, placeholders, the hosts' rail. A floating sidebar and a button on a selected row keep their tokens.
3. **Tests** with a model of GPUI's blending: page at most 2 of 255 (also over black and white), each wash at most 4. Two tests hold that today's painting is over that. Looks: no colour, Auto with art, three presets, light and dark, both see-through backings.
   The glass colours are ones near what the inks are solved for: light 184 to 250, dark 26 to 62. **Outside that a wash is not within 4:** in the dark over white up to 35 too dark on Windows and 30 on macOS, in the light over black up to 10 too bright. White can't be painted brighter than white.
4. Opaque windows: pictures compared with those before. Moving signs, hover glides, scroll bars and menus differ; nothing else moved.

## First launch without a Core
The card's page said nothing. Install played its steps to the end, and only Discover said that there is no Core. Now the disconnected page stands in its place while Core is away, and only then. "Check Engine settings" puts the first launch off: the window works as usual from there and the next start begins with the first launch again. Without that the button would have led to a page with no way back.

## The four of 01:34Z
1. **Menus** of every `Select` and of the `...` of the banner open under their button, left edges in line, by mouse as by key. Right clicks stay at the pointer. How it looks on macOS isn't seen by me.
2. **A card of a version that is gone** takes name, description, icon and banner of any row of the same arrow. Only those: with the whole row its menu and its running step would have been those of the other version.
3. **The sentence** says "Game v1 becomes Game v2 · stable", the way the line above it writes both. A pinned version reads as before.
4. **Size and files** go as soon as the arrow isn't installed, and what was measured is forgotten. They are measured again when the dialog is opened again.

## Checks at b4857d32
- Tests: 3458 passed, 0 failed, 48 ignored (the E2E scenarios of the box, never run here).
- clippy with `-D warnings`, fmt, check-layout, check-deps, check-ids: clean.
- Two second readers. Mended: the rail beside a floating sidebar, the track on a dark tab, a third level of indentation, the borrowed row of a download, a too strong wash. Not mended: no test holds that each control of the rail uses the rail's glass.
- Pictures: after/891641ca at 491900bd (shell, first-launch-away, see-through). The two commits after 891641ca change only see-through washes and a card whose row is gone, which no picture shows. The see-through ones are from the build before the rail was mended.
- Not run on macOS or Windows.

claude/atlantis-join is merged at 02e130c1, the newest hash its STATUS called CHECKED.

## Placeholders stand where the page comes (00:30Z)
How far each was off, and what is so now. "Same" means: the same numbers lay out both, and a test compares the bounds.

| placeholder | was | now |
|---|---|---|
| Large card (Downloads, Discover, an arrow's page, a collection) | no address; the words centred, so all of them off; two lines everywhere; one button of 120 | same: address, icon and name, one or two lines, buttons 180 (224 with the info button), 44, the round one of Discover |
| Cards of Downloads | second line 3 px too high | same |
| Cards of the lists | right | same |
| Row of the sidebar | every 28 px instead of 40, no picture | same: picture and name, five rows |
| An arrow's page opened from a card | the words moved when the buttons came | room for the buttons is kept |
| README of an arrow's page | text 5.5 px too low under its heading | the heading's own height and the gap of the README |
| Settings and Inspect under the banner | 4 px narrower each | 92 and 88, as they are without a number |

- The layout of a large card's words has one home, tiles/large/card_words.rs; the card and LargePlaceholder both use it. LargeCardFit::height was needed by the old placeholder only and is gone with its test.
- **Tests:** a large card and its placeholder, whole bounds of every part, at six widths, page and download (quiver-ui, tiles/awaited_banner.rs). In the app, the corners of both states at 800, 1000, 1280 and 1384: Downloads with its first card, Discover, the first card of the library, the first row of the sidebar (views/grid_page/awaited.rs). An arrow's page has no such test in the app; its pictures were laid over each other.
- **What can't be known before the answer:** how many lines an address or a description has. An arrow and Discover take one line and two, Downloads and a collection one and one. A collection with "1 unresolved", or an address of two lines, still moves. On Discover the section Continue is there only once the library has something in it, and pushes Popular down.

## 00:40Z
`Awaited` and its test have a file of their own.

## Checks
- e6192637: workspace tests 3461 passed, 0 failed, 48 ignored (the scenarios of the box, not run); clippy, fmt, check-layout, check-deps, check-ids clean.
- c810727a moves test code of quiver-ui into another file: its tests (407), clippy and the four checks ran again on it and are clean.
- A second reader found no change in the real large card. Its other points are mended: the new widgets are in the gallery, the test isn't in the full folder shell/.

## Pictures: after/1ba03804 (21daef6c of the -pictures branch), 74
The loading states, light and dark, and the pages that come, to lay over each other. After it only tests and the gallery changed.

---

## The three points of 00:03Z
1. **Downloads:** while the queue is read, placeholders stand in the places of the large card, its bar and three cards of the queue, moving as elsewhere. A failed read shows "Couldn't load this page" with Try again, as the other lists do; the button asks Core at once and doesn't wait for the next try of its own (up to 30 s). A queue that was read once stays when a later read fails.
2. **The lost click was the picture tool, not the app.** The window manager holds each press until it has passed it on; the tool moved the pointer away right after the click. With the window manager stopped for a moment, 6 of 6 clicks that should have changed the tab were lost when the pointer moved away, and none when it stayed. It now waits before it moves the pointer. Ruled out from the code: a tooltip or a new drawing between press and release takes no click (press and release are kept by the id of the tab). Nothing in the app was changed for it.
3. **A word wider than its column** breaks after "-", "_", "/" or "." in the last third of its row. It applies to the app's own text: addresses of banners, dialogs and cards, and the names and versions in an arrow's settings.
   - **One exception, mine:** not when it would cost a row more. The header of Inspect has a fixed height, and one more row of the address pushes the platforms out of it. So two addresses still break inside a word: the very long one in the banner at 1280 ("every-versi/on") and in Inspect.
   - Descriptions in an arrow's settings and the README keep the text of GPUI, which breaks such a word where the room ends.
   - Emoji are drawn in the app's own text now; before they were left out.

## Checks of 392e4d48
Workspace tests 3457 passed, 0 failed, 48 ignored (the scenarios of the box, not run); clippy, fmt, check-layout, check-deps, check-ids clean. Two second readers read the commits; what they found (line breaks and emoji in descriptions, an ask that was left over, one level of indentation) is mended.

## Pictures
- **What changed:** after/50dd26b9 (bc679ea3 of the -pictures branch), 177 pictures. 392e4d48 only moves lines into a function after it. Compared with 6898786a by pixel: only the points above differ, and the date of finished downloads, because midnight passed.
- **The rest of 6898786a** (dark, 1280, 1920, hovered) is looked through now, as overview sheets and enlarged where something looked tight. Nothing is cut or overlaps.

## Seen, not changed
- A hovered card rises 30 px. In the first row of Collections it ends about 4 px under the page's title, in Library over the lower edge of the chips.
- A line of a README that starts with several spaces, in a room where only its first word fits, breaks that word.
- Code in an item with a box is still Inter 14.
- Windows and macOS: nobody has looked.

---

The STOP of 23:21Z was read late, at the end of the pictures: between it and now this session looked at LEAD.md too seldom. After it only pictures were taken and looked at; the last commit of the code is older. Every app, display and build is ended; only the command that looks for a new note here once a minute goes on.

## Done (points of 23:13Z)
1. **Merged** 4036b3e2 as 1c3d6edb. Eight files in conflict; every test that is gone was taken away by one of the two parents with its code. One expectation of large_card_fit.rs is now 280.5 and not 280.6: the picture is rounded to 561, as the design has it.
2. **Mended:** spaces before a word wider than the page give no empty row (80912581). A press and a release up to 4 px apart open the link under the press; 14 px mark and open nothing (701c0661).
3. **The section Extensions** isn't drawn when the library has been read, there are none, nothing is typed and no kind is chosen (6898786a). So such an app has no field for extensions on its page any more.
4. **Full round of 6898786a:** workspace tests 3452 passed, 0 failed, 48 ignored (the scenarios of the box); clippy, fmt, check-layout, check-deps, check-ids clean. A second reader found the merge clean.

## Pictures: after/6898786a (5549e096 of the -pictures branch), 888 of them, names in INDEX.txt
Folders page, lists, settings and shell; light and dark in the automatic theme, 1384, 1280, 1000, 800 (and 1920). tool/take-all.sh takes them all. 998 wide was not taken, 1000 was.

## Half done
Looked at: most states in light at 1384 and 800, a choice in dark and at 1000, the narrow cards enlarged four times, every tab of an arrow's settings with long texts, the page while Core is away. Not looked at one by one: the rest in dark, 1280 and 1920, the hovered ones. So this is **not CHECKED**.

## Found, none of it mended
- **One click was lost, once, cause unknown.** In one run a click on Variables in an arrow's settings (light, after hovering its X) left General open. It didn't happen again in 6 runs of the same steps nor in 116 clicks made for it, under load and with the pointer moving. It can be the tool or the app. That picture was taken again.
- Downloads shows only its title while it loads and when the read failed (lists/downloads.*.loading, .failed; views/downloads/mod.rs:141 knows only "nothing").
- An arrow's settings: a word wider than its column breaks where the room ends, although "-" or "_" would be near: FOLDER_FOR_EVERYTHING_THAT_IS_DOWNL/OADED at 800, every-version-...-all-syst/ems at 1384 (settings/*/arrow-settings-long-variables-800, -long-version). Nothing is cut or overlaps.
- Code in an item with a box (README of Minecraft Server: MOTD, DIFFICULTY) is still Inter 14: such items always go to the Markdown element. It was so at d4654144.
- A line of a README that starts with several spaces, in a room where only its first word fits, breaks that word (laid_text.rs, words_of).

---

## Open questions
None. Point 4 (the whole set of claude/atlantis-join) waits: LEAD.md names no hash of it yet.

## Checks of a28acdc4
- Workspace tests: 3370 passed, 0 failed, 48 ignored (the scenarios of the box, not run).
- clippy with -D warnings (Rust 1.101.0), fmt, check-layout, check-deps, check-ids: clean.
- The reader of a line has 228 lines of source; since the numbers below it also hands back a line with a tab or another control character. Compared once more: 6 million lines, 108400 read, 0 differ.
- A new second reader read the rewrite. Mended: that tab. Left: code that starts with two spaces, before a word wider than the page, gives an empty first row (laid_text.rs, rows_of).

## Pictures: after/a28acdc4 (6d35241e of the -pictures branch)
All 200 of d4654144, light and dark, compared by pixel. Nothing moved. What differs is the moment of the shot: the dots of running arrows in the sidebar, the moving placeholders, tooltips and hover, the scrollbar that fades after a resize, one banner (arrow-extensions at 1280, light) sharpened one frame later, and on Discover the order of two badges with the same name in the tree. Looked at enlarged: the README with code in its lines, Caddy in Downloads at 1280 (whole), the very long name at 1280.
after/91c00cd8 is the same set one commit earlier.

## Not certain
- No picture shows a word that is too wide and ends in an ellipsis; only the test at 96 widths does.
- The shape of the pointer over a link: the test platform doesn't tell it; the places of the links are tested.
- Windows and macOS: nobody has looked.

---

## The reader of a line, made small (9642a9a7)
- **228 lines of source** without tests (445 before; 280 and its types at d4654144), in six files. It reads code between plain words, `*`, `**` and plain links; code may stand in any of them, a link in bold or italics. Every other line goes back whole.
- Compared with the parser of the Markdown element on 16.5 million made-up lines: 379234 were read, **0 differ**.
- What it costs in the README of the pictures: **nothing**. Its three lines with code (the first paragraph with `**`, `*` and code, and the two items `MOTD` and `MAX_PLAYERS`) are all still read.
- What it costs elsewhere: a line with code that also has a bare address, `_`, `~`, a backslash, `<`, `&`, `@`, a picture, a lone `*` or `[` outside its code has its code in Inter 14 again, as the Markdown element draws it.
- Struck text left the pieces of FlowingText with it: nothing else used it.

## Second reader (wrote nothing), commits since d4654144
Mended: double or trailing spaces could give an empty row (laid_text.rs, its test now has them); a number after a bullet went on counting over an empty line (list_item.rs); a bare "https://" became a link (gone with the addresses); sizes without a name (gone).
Left: a press and a release on two sides of a letter's middle count as a marking, so the link under them doesn't open (flowing_words.rs, let_go_or_open). It was so before. A few pixels of tolerance would mend it; nobody asked for it.

## The three small ones
All in, with tests: a title never breaks inside a word (96 widths, page and Downloads), ListLevel has its own file, links have places of their own for the pointer.

---

STOPPED d97dc782
2026-12-25T03:55:15Z

## Last checked state
d4654144: workspace tests 3365 passed, 0 failed, 48 ignored (the scenarios of the box, not run); clippy with -D warnings, fmt, check-layout, check-deps and check-ids clean. Pictures: after/d4654144 of the -pictures branch.

## Done after it, not checked as a whole
Up to 727cb510: a title wraps at spaces only and a word that is too wide ends in an ellipsis (tested at 96 widths from 330 to 1157, page and Downloads); `ListLevel` has its own file; links have hitboxes of their own, so the pointer turns as it moves. All tests of quiver-ui passed (381). The workspace's tests, clippy, the xtask checks and pictures have not been run on it.

## Half done: d97dc782 (wip)
What a second reader found in the code of a line, all written:
- quiver-ui/src/text/flowing/: the listeners read the state as it is and not as it was painted (a quick click could miss a link and leave the marking on); a mark goes when the text changes; no row that is empty or starts with a space.
- quiver-state readme/: rules under a paragraph stay rules; numbers go on over an empty line; at most nine digits.
- quiver-state readme/inline/: rewritten, a line it isn't sure of goes back to the Markdown element. Compared with the parser of that element on 3 million made-up lines: it read 548056 and differed in 2, both with a mark inside the brackets of a link.

**One test fails:** `a_line_is_read_piece_by_piece` in readme/inline/tests.rs. It wants `x` *a **b* read as italic; the last change hands that line back. The line belongs in the test's other list (what is left to the Markdown element).

Left to do: that expectation; the 2 lines (hand back when a bracket opens before a mark that closes); then fmt, all tests, clippy, the xtask checks and new pictures.

## Untested
- d97dc782 as a whole: only the tests of the README (12 of 13) and of the flowing text (7 of 7) ran on it or shortly before.
- The race of a click within one frame: GPUI gives a test no way to send two events in one frame.
- The shape of the pointer over a link: the test platform doesn't tell it; only the places of the links are tested.
- Windows and macOS: nobody has looked.
- Code in table cells, headings, and lines with images, HTML, reference links or mail addresses is still Inter 14.
