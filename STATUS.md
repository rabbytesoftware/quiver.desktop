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
