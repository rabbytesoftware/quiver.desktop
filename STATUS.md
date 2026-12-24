WORKING the points of the design review
2026-12-24T18:20:33Z

# Report

Both pieces are built, on claude/atlantis-sidebar up to b78f86a3 (13 commits after e5ae777f).

## Checks

| Command | Dragging, ebb7b042 | Both, b78f86a3 |
| --- | --- | --- |
| `cargo fmt --all --check` | passed | passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed | passed |
| `cargo test --workspace --no-run`, then each of the 21 binaries under its own Xvfb, 4 at a time | 2625 passed, 1 failed, 1 skipped | 2639 passed, 0 failed, 1 skipped |
| `cargo test --workspace --doc` | passed | 0 passed, 0 failed, 1 skipped |
| `cargo xtask check-layout`, `check-deps`, `check-ids` | passed | passed |
| `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, stand-in tools | passed, but not a clean run: its checkout changed meanwhile | passed |

The one that failed on ebb7b042 is the unsteady test below. The skipped ones were skipped before.

Not run: `cargo test --workspace --no-fail-fast` as one command (the binaries were started side by side instead); the
end-to-end scenarios, whose 24 tests in the count above skip themselves without their box; anything on macOS; the
linking of the Windows build; the whole suite on e5ae777f.

**An unsteady test of the base:** `silent_keychain::a_start_after_a_stop_is_not_lost_with_the_start_before_it` in
quiver-state fails now and then (UnderWay in place of Sent). Repeated on e5ae777f: 4 of 120 runs. Here: 3 of 240. I
changed nothing it uses, and left it.

**Take b78f86a3 for dragging too:** the review found faults in dragging that were fixed after ebb7b042.

## Dragging

- Rows and folders are reordered with the line above or below a row. After an open folder it stands below its last row.
  The middle of a folder has the tint. A folder lands only among the top rows, and extensions stay with their app.
- What is carried is always a sidebar row, held at (24, 18). A card is added where it is dropped, with the two toasts.
- A row left on the page: one system alert, for the uninstall first. The rule is asked again when the answer comes.
- Escape, a release outside the window, an arrow that vanishes or comes, and another host end or correct the drag.

## First launch

- Shown for a new or empty data folder, and again until it was finished. Whoever used Quiver before doesn't see it.
- The card, its menu, the drop and the four steps on the page lead to Discover with an empty history. The page is drawn
  from what Quiver knows itself, so it asks Core for nothing and stays when Core is lost.
- The sidebar's controls stand still at 38%, its edge too: it could have hidden the place of the library for good.

## Seen in pictures (demo, Xvfb with openbox)

1440 and 800 wide, in light and dark. Looked at closely for dragging: 1440 light and 800 dark. For the first launch: rest,
pointer on the card and dragging over the sidebar in 1440 light and 800 dark; the install and Discover after it in all
four. All as described above. The pictures are from before the review's fixes. Those change nothing that is drawn.
At 800 the button of a banner is below the fold, on Discover as on this page. The base does that too.

## What I chose

- Over an extension an arrow lands after its app and all its extensions.
- A press that moves less than 8 points is still a click, and the wheel is locked during a drag, both as in Crowbar.
- The list scrolls at its edges only while the pointer is over its width.
- Cards of the downloads page aren't taken by the sidebar: they are moved within their queue.
- The way back on the page of the first launch is named Discover.
- The scenarios' home now says that the first launch was seen, or all of them would begin with it.
- From Crowbar: `quiver-state/src/sidebar/dragging/`, two small files under the AGPL, with a NOTICE.md beside them.

## Not done or not certain

- Not tried with a real Core, only with the fake one and the demo.
- Not tried on macOS or Windows. No code behind `cfg(target_os = "macos")` changed, but the drag, the alert and the menu
  of the card need a look on a Mac.
- Not tested: that a second drop replaces a question still being read, a changed theme and a reload in the first launch.
- When two rows are left on the page within the two seconds a slow Core may take, only the second is asked about.
