WORKING 9184c683 taken in, then extensions
2026-12-25T01:28:18Z

The branch stands at 5029e48b, the checked Desktop of claude/atlantis-join. Nothing had to be mended, so there is no commit of its own.

## All 47 scenarios with Core 42d87223: all green
- Each scenario three times: 141 of 141 passed.
- The 21 that wait for something seven times more, so ten in all: 147 of 147 passed. Those are the seven of `update_core`, `headless_update`, `self_update_while_running`, `started_by_an_older_core`, `needs_attention`, `queue`, `dependency_job`, `switch_waits`, `update_running`, `version_picker`, `quit_and_return`, the three of ports and `failed_install`.
- Quiver never ended by itself, and no log of those last seven rounds holds an X error.
- `switch_waits` and `version_picker`, red on GitHub with Core d0752e75, pass here, as that Core had no switching.

## One fault of Desktop, that no scenario notices
On the arrow's page at 1200 px the sentence of a waiting switch is cut: "Waiting for E2E Desktop t…". The part that is missing says what to do. Place: `quiver-ui/src/progress/progress_block.rs:15-16`, the block is 180 or 224 px wide whatever it says. By the code the whole text (`details`) is the tooltip; I have not looked at that.

## What comes later
- **`arrows.auto_retry` goes from Core:** `core_settings.rs` asks for it in lines 66, 86, 88 and 90 and will be red until it is changed with J44. No other scenario uses it.
- **Core's own update as a job that is done before the new Core answers:** no scenario would notice. `update_core`, `headless_update` and `self_update_while_running` wait for the version the new Core reports and for its row. Only the refused checksum reads Core's job, and that one fails before any step. So nothing breaks, but also nothing would tell if a swap that was rolled back left a job saying `done`. The rollback scenario looks at the row alone. If that matters, say what the job should be then, and I add it there.
- **Extensions:** the set has no scenario for them. All three you name are missing: adding one from the page of its parent; the parent uninstalled with its extensions; an update of the parent that no longer fits an extension. No fixture arrow is an extension either. I write them once a Core with extensions is named.

## Checks on 5029e48b
fmt, clippy (also with `e2e-bridge`), `check-layout`, `check-deps`, `check-ids`: ok. Tests of the workspace: 3289 passed, 0 failed, 48 ignored. The Windows check wasn't run again here; the joining session names it green for this commit.
