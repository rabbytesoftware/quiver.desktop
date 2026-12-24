FINISHED 14e5eaeb
2026-12-24T18:00Z

# Open questions

1. crates/quiver-app/src/services/arrow_windows/embedded/page/downloads/page_downloads.rs, came_too_soon: "the same file" means "the same address". A page that makes a new blob for each click has two addresses after a double click, so the person sees "Couldn't save export.json" although the first one was saved. I would also count the same suggested name within that second as the same file. The price: two different files of one name in one second would lose the second with only a log line. Not built.
2. crates/quiver-app/src/arrow_windows/unsaved_files.rs: a page that asks for hundreds of differently named files at once gets as many alerts, one after the other, and the window is blocked meanwhile. I would keep a small limit and log the rest. Not built, because it leaves failures untold.

# Report

Points, on top of e79fda6e:
- R1 done. Each refusal while the same address runs excuses one failure without a file name. It is forgotten when nothing of that address runs any more. With two refusals, two failures are excused. Tests: reported, not reported, a real failure after a refusal, two refusals, and a refusal while nothing runs.
- R2 done, type-checked only. After an interruption that isn't a pause, Quiver tells the failure, stops listening to that download and cancels it, so the late "cancelled" can't touch another file of that name.
- R3 done. The native alert has a second form with one button, "OK", a text that existed. Files are told one after the other, a name that is waiting isn't added twice. When the alert can't be shown, or the window goes before it was answered, the main window's toasts tell it, one by one.
- R4 done. PrivateFolder::make makes the folder and returns the error, hang calls it, and the address returns its own reason.
- R5 done. choice answers, acts_on opens the browser or logs.
- R6 done. a (1).txt that was taken becomes a (2).txt.
- R7 done, tried on WebKitGTK 2.52 with a small program: a refused download is recognised and logs nothing more, a real failure still logs its reason.
- R8 done. Also tests/second_start.rs, which left a socket too. No quiver folder is in the temp folder after a whole run.
- R9 done. R10 done, see question 1.
- The feature NSEnumerator is named in quiver-platform's Cargo.toml.

Checks on 14e5eaeb, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2608 passed, 0 failed, 2 ignored (as before)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- clippy with all targets for x86_64-pc-windows-msvc, quiver-app and quiver-platform, with stand-in C tools: type-checked, never run
- clippy with all targets for aarch64-apple-darwin, quiver-platform alone: type-checked, never run

A separate review read b3052070. Its two findings about lost notices are fixed in fb711153, which was not reviewed again. The other findings are the two questions and the first uncertainty below.

Changed macOS code: quiver-platform/src/macos/alert/ (mod.rs, notice.rs), macos/mod.rs, instance/ (Unix); quiver-app services/native_alert/sheet.rs and the navigation handler in embedded/page/mod.rs. The last two were not compiled for macOS here.
Changed Windows code: embedded/native/windows/downloads.rs, services/native_alert/task_dialog.rs, the same navigation handler.

Not certain:
- macOS: if WebKit doesn't report refusals, a real failure after one is only cleaned up when the page closes, and isn't told. When the person saves the same address again meanwhile and that fails too, both wait for the close.
- The one-button alert was only tested with a stand-in, never seen on a screen on any of the three systems.
- Windows: whether WebView2's window offers nothing to resume after the cancel.
