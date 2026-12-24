FINISHED e79fda6e
2026-12-24T17:09Z

# Report

Each part ends at: 1 at 92ec3782 + bee06a29 + 0c881d95, 2 at 005185a1 + 5721c728, 3 at af30c84f + 4dd75ebb + e79fda6e, 4 at 7b9fee78. The later commits are fixes from a review. All checks below ran on e79fda6e.

Checks, all exit 0:
- cargo fmt --all --check
- cargo test --workspace --no-fail-fast: 2594 passed, 0 failed, 2 ignored (both were ignored before)
- cargo clippy --workspace --all-targets -- -D warnings
- cargo xtask check-layout, check-deps, check-ids
- cargo check and clippy for x86_64-pc-windows-msvc with stand-in C tools: type-checked only, never run
- clippy of quiver-platform alone for aarch64-apple-darwin, on a copy with the NSEnumerator feature added

Tried with real programs on Linux: two Quivers on one folder (the second ends with 0 in 0.06 s, a frozen first gives the message after 10 s, after a crash the next one starts); a real arrow page in WebKitGTK 2.52 that saves names with spaces and accents, a taken name, a plain blob link, an unusable folder, and a window closed in the middle of a 400 MB file.

To check on a Mac (quiver-app can't be checked for macOS here):
- page/mod.rs guarded, saving, telling_ends; native/macos.rs; asks/ (Press isn't compiled there any more); web_mark.rs; quitting.rs.
- One blob saved twice within a second while the first still runs: the second is refused. If WebKit reports that refusal as a failure, the running download is discarded and a toast shown.
To check on Windows: WebView2's download window, the pipe's rights and owner check, Zone.Identifier.

Open or worth knowing:
- instance/stuck.rs: a stuck first Quiver is told in a message box on Windows, on macOS and Linux only on the error output. I would add the system's alert there too, if wanted.
- Windows: a download that breaks off and is resumed from WebView2's window is no longer Quiver's: no mark from Quiver, and its name may be given again.
- A saved .env is still named env: the rule against hidden files is older and unchanged.
- The 1 GB is looked at when a download begins, not while it runs.
- A first Quiver that runs as administrator can't be reached by one that doesn't; the second ends with the message.
- doorbell_address also creates its private folder on Unix when it is missing; Instance is in instance_held.rs, because instance/instance.rs trips a clippy lint.
- quiver-platform alone doesn't compile for macOS (NSEnumerator missing in its features). It was so before; in the workspace another crate brings the feature.
