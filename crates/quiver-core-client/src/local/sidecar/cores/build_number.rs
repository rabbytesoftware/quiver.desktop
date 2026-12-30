use std::process::Output;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

const ANSWERS_WITHIN: Duration = Duration::from_secs(5);
const BEFORE: &str = "quiver version ";
const NUMBER: &str = " (build ";
const AFTER: &str = ")";

fn number_in(said: &str) -> Option<u32> {
    let mut lines = said.lines();
    let line = lines.next().filter(|_| lines.next().is_none())?;
    let (_, number) = line.strip_prefix(BEFORE)?.rsplit_once(NUMBER)?;
    let number: u32 = number.strip_suffix(AFTER)?.parse().ok()?;
    (number > 0).then_some(number)
}

fn number_of(answer: &Output) -> Option<u32> {
    let said = std::str::from_utf8(&answer.stdout);
    said.ok()
        .filter(|_| answer.status.success())
        .and_then(number_in)
}

pub(super) async fn build_number(mut ask: Command) -> Option<u32> {
    let answer = ask.kill_on_drop(true).output();
    match timeout(ANSWERS_WITHIN, answer).await {
        Ok(Ok(answer)) => number_of(&answer),
        Ok(Err(error)) => {
            log::warn!("[local] a quiver.core could not be asked for its build: {error}");
            None
        }
        Err(_) => {
            log::warn!("[local] a quiver.core did not say its build and was ended");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_line_of_a_released_build_has_a_number() {
        for (said, number) in [
            ("quiver version stable-2026-10-13 (build 185)\n", Some(185)),
            ("quiver version nightly-latest (build 257)", Some(257)),
            ("quiver version nightly-latest (build 257)\r\n", Some(257)),
            ("quiver version dev (build 0)\n", None),
            ("quiver version stable-26.5\n", None),
            ("quiver version stable-26.5 (build )\n", None),
            ("quiver version stable-26.5 (build -4)\n", None),
            ("quiver 26.5 (build 185)\n", None),
            (
                "quiver version a (build 1)\nquiver version b (build 2)\n",
                None,
            ),
            ("", None),
        ] {
            assert_eq!(number_in(said), number, "{said:?}");
        }
    }

    #[cfg(unix)]
    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_program_is_asked_and_a_failure_is_no_number() {
        const LINE: &str = "echo 'quiver version stable-26.5 (build 185)'";
        assert_eq!(build_number(shell(LINE)).await, Some(185));
        assert_eq!(build_number(shell(&format!("{LINE}; exit 2"))).await, None);
        assert_eq!(build_number(Command::new("/no/such/program")).await, None);
    }

    #[cfg(unix)]
    #[tokio::test(start_paused = true)]
    async fn a_program_that_never_ends_is_no_number() {
        assert_eq!(build_number(shell("kill -STOP $$")).await, None);
    }
}
