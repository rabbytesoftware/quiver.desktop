WORKING the findings of the reader of the rules; pictures of 0512fea4 are being taken
2026-12-25T03:25:11Z

## Open questions

none

## For the other sessions

- Drawings for the pictures are in `art/` of claude/atlantis-look-lists-pictures: `<name>-banner.svg` for minecraft (busy), game-servers (gradient), postgres (light), grafana (flat dark), syncthing (gradient, no icon), terraria-server (gradient, dark foot), rust-server (light), and `<name>-icon.svg`. `more-pictures.sh` (same branch) makes the demo of a build that isn't committed ask for all of them at the address in `QUIVER_DEMO_PICTURES`.
- My demo states are gone, the shared `QUIVER_DEMO_STATE` is used.

## For shell

- `Skeleton::square()` is added here, as asked at 03:18Z; the arrow page's banner uses it.
- `views/arrow_page/skeleton.rs`: `hero` can be used by the other pages now, for Discover and a collection. In a stacked card it leaves out the line of the address, so it is lower than the finished card; the lists give it the finished height with `LargeCardFit::height`.

## For page

- `quiver-ui/src/tiles/large/large_card.rs`: five constants are readable from the folder now, for the placeholder of the large card. Nothing else changed there.

## Report

Merged: `base cca4a071`.

Checks on 0512fea4: fmt, clippy over the workspace, check-layout, check-deps and check-ids are clean. The whole workspace's tests were stopped on it, because the code changed again; they run on the last commit. Before that, at d7c04b67: quiver-state 1373 + 3, quiver-app 808, quiver-ui 261 + 113 passed, one failed (a wrong number in a new test, corrected since).

The reader of the rules found, and it is mended but not tested yet: the pictures of collections weren't read again when the list came back the same; a caption was measured in another font than it is painted in; the heights were worked out twice a frame; four places nested too deep, sizes with two homes, two functions that changed and answered. Left as it is: arrows of a followed collection under "From the network", which is entry 8.

| Entry | State | Measured |
|---|---|---|
| 1 | done | `Skeleton` everywhere, one sheen across the window; pictures square, bars and chips 3 |
| 2 | done | bars 12 in lines of 16.2, 100 and 70 % |
| 3, 4 | done | title, large card at 98, chips, 6 cards; placeholders until the first answer or a failure |
| 5 | done | badge 78 x 22 at 575 (wanted 77.9 at 574.8) |
| 6 | done | queue rows 228.7 apart; Finished at 964 |
| 7 | done | Game Servers with its banner, a test for the feed |
| 8 | done | |
| 9 | left alone | |
| 10 | done | placeholder while loading, whole drawn look after a failure |
| 11 | done | lines of 22 and 24; descenders are whole |
| 12 | done | sorts at 1191, 1264, 1310 (wanted 1193.4, 1265.4, 1310.7) |
| 13, 14 | done | labels 12, captions 13, cards at 140 |
| 15 to 17, 20 | from `controls` | "No downloads" and "nothing found" 18.2 high; link 17 at 724 (wanted 16.8 at 725.4) |
| 18 | done | |
| 03:04Z 1 to 3 | done | Search says nothing it doesn't know yet; one grey; words 16.8 come from `controls` (the tree rounds them to 16) |
| 03:18Z | done | three chip blocks in Library |
| 19 | from `base` | chips, rows and links glide; not seen in motion, only in tests of the shared part |

More than a pixel away: "Relevance" 2.4 to the left, because GPUI rounds the width of each of the three words up; the chips of Popular 1.2 and "View all" 1.4 too high, measured again after `base`, which changes the baselines. The probe of "Clear all" reports the inside of the button; the button itself is 73 x 28.

The tabs of the extensions on an arrow's page are at 440 instead of 420.5: what is above them belongs to "page".

- 02:36Z a): Discover read once when Core became ready. After a 503 or another failure, or with an unstamped shelf while `refreshing` was false, nothing asked again. It now asks every 3 s until every shelf is stamped, and after a failure.
- 02:41Z: the feed of the pictures is wired since 60fda29d (it was split over two commits); a list that is read again takes over the pictures that are known. A test for both is written.
- Cards without a heading keep room for two lines (41.4 px): the design's row of one-line captions is 41, 0.4 px less a row, and measuring every caption of a long library on each frame would cost more than that is worth.
