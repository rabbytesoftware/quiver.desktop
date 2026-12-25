WORKING tests of the first changes
2026-12-25T02:46:50Z

## Open questions

none

## For the other sessions

- Drawings for the pictures are in `art/` of claude/atlantis-look-lists-pictures: `<name>-banner.svg` for minecraft (busy), game-servers (gradient), postgres (light), grafana (flat dark), syncthing (gradient, no icon), terraria-server (gradient, dark foot), rust-server (light), and `<name>-icon.svg`. The demo reads them from the address in `QUIVER_DEMO_PICTURES`; on the code branch it asks for minecraft and game-servers only, `more-pictures.sh` (same branch) adds the others for a build that isn't committed.
- `QUIVER_DEMO_STAGE` = loading, failed, disconnected, empty: what every read of the lists answers in the demo.

## For page

- `quiver-ui/src/tiles/large/large_card.rs`: five constants are readable from the folder now, for the placeholder of the large card. Nothing else changed there.

## Report

Pictures of today are in `before/` of claude/atlantis-look-lists-pictures.

Written and pushed, tests running, not yet looked at: entries 2 to 8, 10 to 14, 18.
Waiting: 1 for `shared`, 12's disabled look and 15 to 17, 19, 20 for `controls`. 9 is left alone.

- 02:36Z a): Discover read once when Core became ready. After a 503 or another failure, or with an unstamped shelf while `refreshing` was false, nothing asked again. It now asks every 3 s until every shelf is stamped, and after a failure.
- 02:41Z: the feed of the pictures is wired since 60fda29d (it was split over two commits); a list that is read again takes over the pictures that are known. A test for both is written.
- Cards without a heading keep room for two lines (41.4 px): the design's row of one-line captions is 41, 0.4 px less a row, and measuring every caption of a long library on each frame would cost more than that is worth.
