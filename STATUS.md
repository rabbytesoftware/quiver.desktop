WORKING checks and a review of the points of 18:26Z to 18:29Z
2026-12-24T18:38Z

No open questions.

# Report

Points, on top of e79fda6e:
- R1 done. Each refusal while the same address runs excuses one failure without a file name. It is forgotten when nothing of that address runs any more. With two refusals, two failures are excused. Tests: reported, not reported, a real failure after a refusal, two refusals, and a refusal while nothing runs.
- R2 done, type-checked only. After an interruption that isn't a pause, Quiver tells the failure, stops listening to that download and cancels it, so the late "cancelled" can't touch another file of that name.
- R3 done. The native alert has a second form with one button, "OK", a text that existed. Files are told one after the other, a name that is waiting isn't added twice, and at most five wait (MOST_AT_ONCE); the rest is logged. When the alert can't be shown, or the window goes before it was answered, the main window's toasts tell it, one by one, at most five of them (MOST_TOASTS_WAITING). So the window's own queue ends with the window.
- R4 done. PrivateFolder::make makes the folder and returns the error, hang calls it, and the address returns its own reason.
- R5 done. choice answers, acts_on opens the browser or logs.
- R6 done. a (1).txt that was taken becomes a (2).txt.
- R7 done, tried on WebKitGTK 2.52 with a small program: a refused download is recognised and logs nothing more, a real failure still logs its reason.
- R8 done. Also tests/second_start.rs, which left a socket too. No quiver folder is in the temp folder after a whole run.
- R9 done. R10 done: a second file within the second is told, unless it has the address or the name of the first. Then it is only logged.
- The feature NSEnumerator is named in quiver-platform's Cargo.toml.

Checks on 3c0f6f56, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2611 passed, 0 failed, 2 ignored (as before)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc, quiver-app and quiver-platform, with stand-in C tools: type-checked, never run
- clippy with all targets for aarch64-apple-darwin, quiver-platform alone: type-checked, never run

Two reviews: one read b3052070, one read what came after it up to 2db58c33. Fixed from them: notices that got lost with the window, toasts that replaced each other, WebView2's number before a later dot, and a toast limit that could push out other messages. The last commit, 3c0f6f56, has the fixes from the second review and wasn't reviewed again.

Changed macOS code: quiver-platform/src/macos/alert/ (mod.rs, notice.rs), macos/mod.rs, instance/ (Unix); quiver-app services/native_alert/sheet.rs and the navigation handler in embedded/page/mod.rs. The last two were not compiled for macOS here.
Changed Windows code: embedded/native/windows/downloads.rs, services/native_alert/task_dialog.rs, the same navigation handler.

The price of the rule for names: of two different files with one name in one second, or of a.txt and a (1).txt, the second is only logged. It is in the decision log.

Not certain:
- Windows: where WebView2 puts its number in a name with several dots was not seen. The number is found before every dot.
- macOS: if WebKit doesn't report refusals, a real failure after one is only cleaned up when the page closes, and isn't told. When the person saves the same address again meanwhile and that fails too, both wait for the close.
- The one-button alert was only tested with a stand-in, never seen on a screen on any of the three systems.
- Windows: whether WebView2's window offers nothing to resume after the cancel.
