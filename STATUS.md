WORKING the checks of 4a142571 and a second reading
2026-12-24T17:42:05Z

## Checks of a388ca7 (the review points Z1 to Z11; section 2, S1, S2, S4 and S5 are in it too)

| Command | Result |
| --- | --- |
| `cargo test --workspace --no-fail-fast` under Xvfb with lavapipe | 2632 passed, 0 failed, 1 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | no warning |
| `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, with stand-ins for the C compiler and the archiver, nothing linked | no error |
| `cargo xtask check-deps`, `check-layout`, `check-ids` | ok, ok, ok |
| `cargo fmt --all --check` | nothing to change |

Not run: the end-to-end scenarios, which need the box (they compile), and anything on macOS or a real Windows. The Windows build script that puts the manifest into quiver-platform's test program runs only on Windows, so it has not run at all. Behind `cfg(target_os = "macos")` one line moved: `quiver-platform/src/macos/alert.rs` asks `Question::goes_ahead_on_return` whether the button that goes ahead loses its key.

One of the two tests that were ignored before was an example in a comment of `quiver-ui/src/inspect.rs`, which is gone with the comment.

## Checks of e5ae777f

The same commands: 2598 passed, 0 failed, 2 ignored; clippy, the Windows check, check-deps, check-layout, check-ids and fmt without a finding.
