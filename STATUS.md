FINISHED e049a1896555a238b81b44b7c7a2a52175006c50
2026-12-24T17:21:36Z

# Report

**1. The flaky test** (`2f89d5c`). Neither a missed press nor an overtaken save. Every test of the app leaked a whole tokio runtime, about 1000 threads and descriptors in one run. Without a free descriptor the theme's save fails, is only logged, and the old choice is read back. With a limit of 700 descriptors the test failed that way (there an earlier save failed too, so the colours were missing as well). The original run itself was not observed. Now a runtime ends with its test: 29 descriptors at the peak, green with a limit of 256. A second flaky test turned up and was mended: `model/hosts.rs`, `the_last_host_that_was_chosen_wins`, counted a request another thread hadn't sent yet. No test uses `debug_bounds` to prove that something is still shown or gone.

**2. Reduced motion** (`bac25bd`, `3bc95f0`, `413be0a`, `04d5756`, `fcdde8f`, `f6071fc`, `4dd95ea`, `5f8cd00`). `WantedMotion` is the one owner, and a glide can only be read with a `Moment`, which asks it. `Repeated` says what is essential. There is no shimmer and no flight of a card in this code. The caret's blinking belongs to gpui-component and stays.

**3. A toast that stays** (`88aee04`, `eb00a62`, `e049a18`). Auto or Pinned, one at a time. The X has the id `remote.toast.close`.

**Merge** (`9008581`). Nine lines of the other side printed what Core answered, or could, and one of them what a person typed; they now go through `Error::without_what_core_said`.

## Checks on e049a18
- `cargo fmt --all --check`: passed
- `xvfb-run -a cargo test --workspace --no-fail-fast`: 2612 passed, 0 failed, 2 ignored
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo xtask check-layout`, `check-deps`, `check-ids`: passed
- `cargo check --workspace --tests --target x86_64-pc-windows-msvc`, with stand-ins for the C tools: passed
- Two separate readings of the diff; the code after the second one was not read again.

## Not checked
- macOS, never compiled: `macos/motion/motion_watch.rs`, `macos/observer.rs` (moved out of `presence`), `macos/presence/`, and the feature `NSAccessibility` in `quiver-platform/Cargo.toml`.
- Windows only compiles; its test has not run.
- The end-to-end scenarios were not run, and nobody looked at the toast or the X on a screen.

## Chosen
- The X's resting ink is mixed with the card, not see-through as in Crowbar.
- A pinned toast lets no click through to what is under it.
- While a dialog is open it keeps the Tab key, so the X is reached by keyboard after it closes. The pointer reaches it at any time.
- On Linux GTK now starts with Quiver and not with the first menu. The window doesn't wait for it.
- Dialogs fade with the kit's own glide, not GPUI's `with_animation`.

## Left as it was
These lines were in both parents and still log Core's own message: `quiver-state/src/arrow_details/invoke/checks.rs:79` and `quiver-state/src/queries/host.rs:115`. Others of that age may too.
