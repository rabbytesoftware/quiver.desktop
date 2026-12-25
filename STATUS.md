WORKING `base cca4a071` merged; building, tests and pictures follow
2026-12-25T03:09:11Z

## Open questions

none

## For the other sessions

- Drawings for the pictures are in `art/` of claude/atlantis-look-lists-pictures: `<name>-banner.svg` for minecraft (busy), game-servers (gradient), postgres (light), grafana (flat dark), syncthing (gradient, no icon), terraria-server (gradient, dark foot), rust-server (light), and `<name>-icon.svg`. `more-pictures.sh` (same branch) makes the demo of a build that isn't committed ask for all of them at the address in `QUIVER_DEMO_PICTURES`.
- My demo states are gone, the shared `QUIVER_DEMO_STATE` is used.

## For shell

- `Skeleton` always rounds its corners by 3, also over a style call. The pictures of cards are square in the list (entry 1); a `square()` on it would do. Until then the blocks of the pictures have corners of 3.
- `views/arrow_page/skeleton.rs`: `hero` can be used by the other pages now (only its visibility changed), for Discover and a collection. In a stacked card it leaves out the line of the address, so it is lower than the finished card; the lists give it the finished height with `LargeCardFit::height`.

## For page

- `quiver-ui/src/tiles/large/large_card.rs`: five constants are readable from the folder now, for the placeholder of the large card. Nothing else changed there.

## Report

Merged: `controls 11f0d95d`. Next: `base`, then every placeholder becomes a `Skeleton`, and the demo states of "shell" (`QUIVER_DEMO_STATE`, `demo/art.rs`) take the place of mine.

Checks at 9058354f and the two small commits after it, only these three crates: quiver-state 1372 passed (before the merge); quiver-ui 247 + 113 passed; quiver-app 796 passed and one failed (a wrong id in my own table, mended; the three table tests pass now, the whole crate hasn't run again). Not run yet: whole workspace, clippy, check-layout, check-deps, check-ids, the two readers.

Seen in the pictures (main pages, light) and measured at 1384x844:

| Entry | State | Measured |
|---|---|---|
| 1 | waits for `base` | blocks are still |
| 2 | done, still without the sheen | bars 12 in lines of 16.2, 100 and 70 % |
| 3, 4 | done, still without the sheen | title, large card at 98, chips, 6 cards; placeholders until the first answer or a failure |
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
| 19 | waits for `base` | |

More than a pixel away: "Relevance" 2.4 to the left, because GPUI rounds the width of each of the three words up; the chips of Popular 1.2 and "View all" 1.4 too high, measured again after `base`, which changes the baselines. The probe of "Clear all" reports the inside of the button; the button itself is 73 x 28.

The tabs of the extensions on an arrow's page are at 440 instead of 420.5: what is above them belongs to "page".

- 02:36Z a): Discover read once when Core became ready. After a 503 or another failure, or with an unstamped shelf while `refreshing` was false, nothing asked again. It now asks every 3 s until every shelf is stamped, and after a failure.
- 02:41Z: the feed of the pictures is wired since 60fda29d (it was split over two commits); a list that is read again takes over the pictures that are known. A test for both is written.
- Cards without a heading keep room for two lines (41.4 px): the design's row of one-line captions is 41, 0.4 px less a row, and measuring every caption of a long library on each frame would cost more than that is worth.
