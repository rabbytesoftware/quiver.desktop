WORKING the checks of a388ca7, where the review points are in
2026-12-24T17:20:37Z

## Checks of e5ae777f

| Command | Result |
| --- | --- |
| `cargo test --workspace --no-fail-fast` under Xvfb with lavapipe | 2598 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | no warning |
| `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, with stand-ins for the C compiler and the archiver, nothing linked | no error |
| `cargo xtask check-deps`, `check-layout`, `check-ids` | ok, ok, ok |
| `cargo fmt --all --check` | nothing to change |

Not run: the end-to-end scenarios, which need the box, and anything on macOS or a real Windows.
