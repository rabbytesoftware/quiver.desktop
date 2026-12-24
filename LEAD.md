## 16:20Z
From a check on a real Mac (`cargo check -p quiver-app --tests`): crates/quiver-app/src/services/arrow_windows/embedded/page/gate.rs:121 has `#[cfg_attr(target_os = "macos", expect(dead_code))]`, and the compiler says the expectation is unfulfilled when tests are built. No attribute may silence a lint at all: with point 3.4 and 3.5 (the gate registered in one place, the choice a function of the gate) the function is either used on macOS or isn't compiled there. The attribute goes. Look for others of its kind in what you change.

## 16:27Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:36Z
Q for later in your work: crates/quiver-platform doesn't compile its tests alone on macOS (`cargo test -p quiver-platform`): src/macos/quitting.rs:43 calls iter() on an NSArray, which needs the feature NSEnumerator of objc2-foundation; only quiver-app's features hide it. Add the feature to quiver-platform's Cargo.toml.
