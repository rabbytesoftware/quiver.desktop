WORKING switch_waits against Core 077ba18c
2026-12-24T23:24:17Z

`switch_waits` (the switch that waits for an open app) is pushed; it has not run yet against a Core that has `waiting_for`.

da6c51e9 holds claude/atlantis-join at 0abd75f0 and claude/atlantis-console through it.

## The whole set on the joined Desktop with Core f3c684fc
Each scenario once: 44 of 46 passed. `needs_attention`, `update_running`, `failed_install` and `banner_name` are all green now. The two others failed again each time they were run on their own: `version_picker` three times, the other twice, before I mended it, always the same way:

1. **`version_picker`: Core.** f3c684fc has no version switching: `POST /v0/arrow/…e2e-updatable@stable/switch` answers 404, and the scenario ends with "timed out … in the library at beta-1.0". It can't pass for that reason alone. With claude/atlantis-switch fee94bc38 and the same Desktop: **10 of 10**.
   Something to look at in Desktop: with this Core it still offers the Switch button, since it only learns from the 404 that Core can't do it. After the press the dialog closes and the arrow stays as it was. Whether a line says so was not checked.
2. **`update_core::update_from_the_arrow_page`: the scenario.** It expected "Up to date" for the available version before anybody had asked. The joined Settings says "Unknown" until then, and its own tests ask for exactly that. The scenario now sees "Unknown", presses Check, and then expects "Up to date", at the start and after the swap. **10 of 10** since.

So with a Core that can switch, no scenario is red that I know of.

## `BadWindow` on claude/atlantis-join b810579e: gone
A throwaway merge of b810579e with 13b77cbe, the joined Core 01d459cd, four boxes at once. Every scenario of `arrow_apps` and `arrow_window` 25 times: **200 of 200 passed**. Quiver never ended by itself, and no log holds an X error, not even one that was survived.

| Scenario | Passed |
|---|---|
| `arrow_apps::a_late_app_gets_its_window…` | 25 of 25 |
| `arrow_apps::every_app_that_is_started…` | 25 of 25 |
| `arrow_apps::stop_on_the_page…` | 25 of 25 |
| `arrow_apps::chat::…` | 25 of 25 |
| `arrow_apps::ended::…` | 25 of 25 |
| `arrow_window::closing_the_window…` | 25 of 25 |
| `arrow_window::nothing_is_left…` | 25 of 25 |
| `arrow_window::the_window_leads_to_the_details…` | 25 of 25 |

Two of them go home by `sidebar.tab.home`, which is `sidebar.mode.discover` there; for this run I used the new id. On my own branch, without the joined windows, one of these still ends with `BadWindow` in about every second whole run.

Twice in the 25 rounds the app logged `window not found` from GPUI. Nothing followed from it.

## The points of 22:18Z, on the joined base
1. `needs_attention` no longer waits to see `stopping`, nor for the state after it: the refused run in Core proves the press. 10 of 10 green: the page tells the reason now.
2. The refused checksum: code `checksum_mismatch`, and Core's own sentence both in Settings and on the page. 10 of 10.
3. `version_picker`: what is picked in Settings and switched to is the row's new name, its version is `beta-1.0`, and the old row leaves the library. What is picked on the page is added under that name and installed at that version. 10 of 10.
4. The switch that waits is written and kept apart, on a branch that isn't pushed. It needs Core's `waiting_for`, and no Core branch has the field yet. Core only waits for an app that was opened outside Quiver while the steps ran, so the scenario has a small desktop arrow of its own and opens it that way. Everything but the field and the sentence was seen working with fee94bc38: the job waits, the app is closed, the switch goes on by itself. Name the Core and it goes in.
5. The box: Ubuntu by digest, noVNC by commit, Go 1.26.2 and rustup 1.29.4 with their checksums for both architectures, `--locked` for every cargo call. The image was built and its tools answer; the scenarios themselves did not run inside it. The workspace names no Rust version anywhere (CI says `stable`), so I took 1.97.0, the one the checks ran with. The apt packages have no fixed versions. A missing quiver.chat stops compose; I saw the option in its resolved file, not the message itself.
6. `tell_when_announced` has two tests: told once the announcing is over, and also when it was left out or broke off.
7. `arrows`, `core_update` and `protocol` are folders with one type in each file. `Ref` is called `AvailableRef` there.

## Checks on da6c51e9
fmt, clippy (also with `e2e-bridge`), `check-layout`, `check-deps`, `check-ids`: ok. Tests of the workspace: 3268 passed, 0 failed, 47 ignored. `cargo xwin check` for Windows: ok. A reader who wrote nothing went through the points above; the merge and the last commit have not been read by another. The workflows haven't run, and macOS wasn't tried.

