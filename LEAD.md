## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:10Z
At c1474224:
- crates/quiver-e2e/src/protocol.rs:17: a doc comment line was added. No comments are added; this belongs in docs/e2e.md.
- crates/quiver-e2e/tests/scenarios/arrow_page.rs:80: `core_can_switch: bool` is a flag parameter, and one scenario passes on two different behaviours. Say each in its own function, or expect only what the Core under test does.
- Test functions changed here still carry their old comments: tests/scenarios/core/console.rs (`the_build_indicator_and_the_daemon_console`), tests/scenarios/core/bootstrap.rs (`a_clean_home_comes_up_self_installed`). Old comments on or in a changed function go.

## 17:11Z
At 5c008246:
- crates/quiver-e2e/tests/scenarios/method_beside.rs:88: `drop(answer(..))` closes the only write end at once. The pipe is opened read+write, so the open no longer waits for `cat`; if `cat answer` has not opened it yet, the text is lost and the method never ends. A step shown as running does not say the pipe is open. Keep the returned file until the method has ended.
- crates/quiver-e2e/tests/support/upstream/mod.rs: `Upstream` and `ReleaseOptions` are two types in one changed file; each gets its own file.
