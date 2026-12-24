FINISHED 9281bf75
2026-12-24T18:22:08Z

Open questions
- settings_dialog/settings_section.rs, applies_to(): the section Version is only there for an arrow a person added. A running arrow that came as a dependency has no button Update anywhere. I would show the section when such an arrow has an update. Not changed.
- page/notice/of_job.rs: a failed job reads "Couldn't install X: a step of the arrow failed: <reason>", so at 800 the end of the reason is cut. I would leave "a step of the arrow failed" out when there is a reason. Not changed.

Checks on 9281bf75 (Linux)
- cargo fmt --all --check: clean
- cargo test --workspace --no-fail-fast: 2581 passed, 0 failed, 2 ignored
- cargo clippy --workspace --all-targets -- -D warnings: clean
- cargo xtask check-layout, check-deps, check-ids: ok
- A second reader went through the diff. Two findings mended: Downloads lost the reason after a restart, and two tests compared one field. A test for a missing guard was added.

Done
- Reason of a failure: the last line of the failed step's output that isn't empty, without colours and control codes, else its error (arrow_details/last_line.rs, run_failure.rs). Downloads takes it from the same function, without Core's sentence before it. A run counts for a job only when it is of the job's own method, so a failed start is no longer shown as the reason of a failed update. On Downloads only the last job of an arrow that ran its steps has it. Restart and the engine's update use the same function, so they give the printed line too.
- Core sends no last returns when the stream opens. listeners/last_returns.rs reads them once for each connection, only for arrows whose job failed at a step, and never replaces a live one.
- Update of a running arrow: in Settings, Version, for ready, outdated and running, without a job or a method under way. Quiver.core's MethodUpdate begins in just these three states; a detached arrow is refused, so it has no button. Id: arrow.settings.update. The banner is unchanged.
- Download bar: the percentage is always whole; time left goes first, then the speed, then the size. After that only the name of a step is shortened.
- Arrow page: an empty overview is left out. 34 px stand above the side card when stacked, and beside an empty overview the card stays at the right.
- Names on a banner: not reproduced on this branch. ee0763b6, which came after 22f55a91, had mended it. A new test has "E2E Needs Tool" and "E2E Broken" on one line on the arrow's page at 800, 1200 and 1440.

Pictures (Xvfb, openbox, light and dark, 800 and 1440)
- Downloads: at 800 "27% Downloading ... 45.0 MB of 168.0 MB", at 1440 also "3.2 MB/s" and "38 s left". The failed card says "factorio.tar.gz: No space left on device".
- Arrow without a README: at 800 the side card follows the row of buttons at the usual distance, at 1440 it stands at the right.
- Failed install: the reason without its colours; whole at 1440, at 800 cut after "No space left on de". The notice takes two rows, as before.
- Settings of a running arrow with an update: "Update available" and the button Update; the banner behind has Stop.
- The demo has no such failure and no such update, so its data was changed for the pictures only. That change isn't in the branch.

Not certain, not done
- A test of the settings dialog sometimes hangs, about 1 run in 100 of that group under load: 2 of 150 runs here, 1 of 150 on ae922335, so it was there before. Seen once in a debugger: a_draft_stays_behind_when_another_version_is_shown. The cause isn't found.
- A failed job whose arrow has no row in the library gives Core's sentence on Downloads.
- Core doesn't say which method a switch runs; an install or an update counts for it.
- Not run: the end-to-end scenarios, macOS, Windows, a real Core.
