WORKING the round on 87abd8c1: narrow cards and Downloads before its queue
2026-12-25T03:49:10Z

## Open questions

- Downloads says "No downloads" while the queue hasn't been read yet (`crates/quiver-app/src/views/downloads/parts/empty.rs`). The list doesn't name it. I'd show nothing there until the queue is known.

## For page

- Downloads at 1280 wide (light, Caddy): the title of the large card breaks inside the word, "Cadd" and "y", and the "y" lies on the line below. It was so before this work too (before/downloads.light.1280.png).
- `quiver-ui/src/tiles/large/large_card.rs`: five constants are readable from the folder now, for the height of the placeholder. Nothing else changed there.

## For shell

- `Skeleton::square()` is here, as asked at 03:18Z; the arrow page's banner uses it. `hero` of `views/arrow_page/skeleton.rs` is used by Discover and a collection too, only its visibility changed.

## Checks, all on effbe1f2

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast`: 3359 passed, 0 failed, 48 ignored.
- `check-layout`, `check-deps`, `check-ids`: ok.
- Merged: `base cca4a071`. Nothing was run on Windows or macOS.

## Pictures

claude/atlantis-look-lists-pictures at 8164df96: `before/`, `after/9a443f39/` (219), `after/effbe1f2/` (what changed since, and cards whose banner loads or failed). `art/` has the drawings for banners and icons, `more-pictures.sh` makes a build ask for them, `look-lists.py` takes the pictures.

## The list

Boxes are laid out on whole pixels. Places at 1384x844 are held by `views/list_places.rs`, the columns at 1000, 1280, 1384 and 1920 too.

| Entry | State | Measured |
|---|---|---|
| 1 | done | `Skeleton` everywhere, one sheen across the window; pictures square, bars and chips 3. Its speed was only seen in single pictures |
| 2 | done | picture, 9, bars of 12 in lines of 16.2, 100 and 70 % |
| 3 | done | title, large card at 98, Popular at 419, 6 cards; stacked too: 506 high at a window of 1000, as the finished card |
| 4 | done | placeholders until the first answer or a failure, by a test |
| 5 | done | badge 78 x 22 at 575, glyph 12 |
| 6 | done | queue rows 228.7 apart, Finished at 964, its cards at 1004 |
| 7 | done | the collection's own banner and icon |
| 8 | done | |
| 9 | left alone | |
| 10 | done | placeholder while it loads, whole drawn look after a failure |
| 11 | done | lines of 22 and 24, descenders whole, shade 68 |
| 12 | done | always there, at the right also when they wrap, 8 below the count |
| 13, 14 | done | labels 12, captions 13, cards at 140 |
| 15, 16, 20 | from the shared controls | field text 32 from its edge; tabs to cards 52 |
| 17 | done | "No downloads" and "nothing found" 18 |
| 18 | done | at 338, 90 around, gap 10 |
| 19 | from the shared controls | not seen moving, only in tests of the shared part |
| 02:36Z a | done | Discover asked once and never again after a failure or with an unstamped shelf; now every 3 s until all are stamped, and after a failure, by a test |
| 02:41Z | done | the pictures are wired, stay when the list is read again, and are read again when it is due, by a test |
| 02:42Z | done | an empty shelf goes at once |
| 03:04Z, 03:18Z, 03:38Z | done | |

More than a pixel away: "Relevance" 2.4 and "Name" 1.4 to the left, because each word's box is rounded up; the chips of Popular 1.2 and "View all" 1.4 too high.

Not tested as values: colours and type. They come from the theme's tokens and were compared by eye only.

## Not the same as asked, with the reason

- Cards without a heading keep room for two lines (41.4). The design's row of one-line captions is 41, 0.4 less; measuring every caption of a long library in each frame costs more than that is worth.
- "Inspect" stands under Search's placeholders while it asks: it opens what the running search does.
- Discover's Continue shelf has no placeholder. On a first load without a saved library it pushes Popular down when the library arrives.
- Popular's tags have six blocks, because their number isn't known before the answer.

## The two readers

- Rules: collections' pictures not read again when the list came back the same, a caption measured in another font than it is painted in, heights worked out twice a frame, nesting, sizes with two homes. All mended. Left: a test asks for two frames by hand, because the test platform has none of its own.
- Pictures: the chip blocks of Library were 2 too narrow, mended. The rest is above.
