WORKING ten rounds of what waits, on Core 42d87223
2026-12-25T01:23:26Z

da6c51e9 with one scenario more. The Desktop in it is 0abd75f0. The report on the whole set stands in this file's history, at da6c51e9.

## `switch_waits`, against Core 077ba18c (claude/atlantis-switch2): 10 of 10
An app is opened while the steps of its switch run. Core's job names it in `waiting_for`. "Waiting for E2E Desktop to close" stands in Downloads and on the arrow's page. Quiver and Core are ended and started again, the open app runs on, and both places still say it. Once the app is closed, the switch goes on by itself, the new row has version `beta-1.0`, and the old one leaves the library.

`version_picker` against the same Core: 10 of 10.

## Seen in a picture
On the arrow's page at 1200 px the button cuts the sentence: "Waiting for E2E Desktop t…". So the person doesn't read what to do, even with a short name. The whole sentence is only in the label. The scenario reads the label and doesn't notice.

## Checks on ec5c99fc
fmt, clippy (also with `e2e-bridge`), `check-layout`, `check-deps`, `check-ids`: ok. Tests of the workspace: 3268 passed, 0 failed, 48 ignored. A reader who wrote nothing went through it and the commit before: no findings. The app's own code hasn't changed since da6c51e9, so the Windows check wasn't run again.

## No outside code in Quiver
This branch adds none. `vendor/xattr` was there before it.

The whole set waits for a Core with output, downloads and switching in one.
