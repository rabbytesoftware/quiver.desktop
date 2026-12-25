WORKING a parent leaves the library, an extension in its lists
2026-12-25T02:52:50Z

## Core: a good update of Core now and then leaves a job that failed
`an_update_that_went_well_leaves_a_job_that_is_done`, at ccbb6712, Core ec65c96d: **2 of 20 runs are red**. The swap went well each time: the new Core runs, the row says `stable-26.5.91`, nothing is ahead. The job says:

    "stage":"failed","target_ref":"stable-26.5.91","failure":{"code":"interrupted","message":"quiver stopped while the steps ran"}

Core's log of one of them (the runs that went well look the same, only the times differ):

    02:21:30.168 INFO POST /v0/runtime/github.com/rabbytesoftware/quiver.core@stable/update 202
    02:21:33.449 INFO POST /v0/system/shutdown 200
    02:21:33.492 WARN update: shutting down; the row stays outdated until its next update  ns=…/quiver.core@stable
    02:21:34.030 INFO starting quiver daemon version=stable-26.5.91
    02:21:34.064 INFO crash recovery: following the process again  ns=…/e2e-supervised@develop

self-update.log:

    02:21:33.450Z INFO selfupdate: daemon stopping pid=9879
    02:21:34.525Z INFO selfupdate: new daemon healthy

What I take from it, by reading and not proven: the last step hands over to a detached updater, and that asks for the shutdown at once. When the shutdown is there before the end of the step is recorded, `_update` is cancelled (`engine/wizard/admission.go:50`, a one-shot method), so the next Core finds no run that ended well and `jobrunner/recovery.go` `conclude` writes `interrupted`.

The rolled-back swap: 20 of 20 green on the same Core. The row names 26.5.90, the job says done, and both Settings (after Check) and Core's page offer 26.5.91 again. With 42d87223 that job said `interrupted` in the 2 runs I looked at it.

## Desktop: one fault, found by the scenarios of extensions
Desktop 9184c683, Core 1e1444f8 (claude/atlantis-ext-lifecycle). The two red ones stay as they are.

**1. An update of a parent that an extension doesn't survive is refused in words about something else.** Seen on the parent's page, before anything begins:
> Couldn't update E2E Parent: the arrow this extends does not accept it

E2E Parent extends nothing, and the extension that stands in the way isn't named. Core tells it: code `extension_not_accepted`, `detail.namespaces` has the extension and `detail.problems` why. Desktop takes the sentence alone: `quiver-state/src/arrow_details/tries/try_failure.rs:27` (`of_error`, `Refused(err.to_string())`). On the page the sentence is cut as well: "Couldn't update: the arrow this extends does …".
Red: `parent_update_refused`, both of it (a type that is dropped, and one whose steps changed). What they ask for: the name of the extension in `arrow.notice`. That Core refuses it before a job exists, and that parent and extension stay as they were, is checked before and holds.

## 1. What 9184c683 touches
It is in the branch. `core_settings`, `switch_waits`, `queue`, `update_running`, `dependency_job`, `version_picker`, `update_button`, `failed_install`, `row_menu`, `glyphs`, `arrow_page`, `modals`, `generic_outdated_badge`, `needs_attention`, `banner_name`: three times each with Core 42d87223, all green.

## 2. The scenarios of extensions, with Core 1e1444f8, ten runs each
| Scenario | What it shows | Passed |
|---|---|---|
| `extension_found` | found on the parent's page and in the search, a map that doesn't fit the words is gone, the parent's badge opens the parent | 10 of 10 |
| `extension_installed` | from its own page, its step ran in the parent's folder, there is no Start and Core refuses one | 10 of 10 |
| `extension_without_parent` | Install leads to the parent's page and installs nothing; after the parent it works | 10 of 10 |
| `extension_in_settings` | each stands under its type on the page, and both with Uninstall under "Extensions" in Settings | 10 of 10 |
| `parent_uninstalled` | the question names both, Cancel keeps all three, Uninstall takes all three | 10 of 10 |
| `extension_uninstalled` | the parent runs on as the same process, the other extension stays | 10 of 10 |
| `parent_update_refused` (two) | see the fault of Desktop above. That no run and no job of the update began holds each time | 0 of 10, both |

`arrow_page`, `modals`, `search_focus`, `row_menu`, `method_beside`, `dependency_job`, `quit_and_return`, `readme_width` with the same Core: green each time.

Not in the set: removing a parent from the library instead of uninstalling it, and finding an extension in the Library list. Uninstalling an extension asks nothing, as the decision log says.

The stand-in now answers GitHub's search for one topic, `quiver-ext-e2e-parent`; every other search is refused as before. Two ids are new in Desktop: `<page>.tile.<ns>-parent` and `removal.extensions`. Nothing else of the app changed.

## Checks on ccbb6712
fmt, clippy (also with `e2e-bridge`), `check-layout`, `check-deps`, `check-ids`, `cargo xwin check` for Windows: ok. Tests of the workspace: 3297 passed, 0 failed, 57 ignored. A reader who wrote nothing read it at e2f12892; what was right is mended. The changes after that were not read by another.
