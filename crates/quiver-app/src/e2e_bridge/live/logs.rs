use std::collections::VecDeque;
use std::io::Write;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const CAPACITY: usize = 2000;

static RING: LazyLock<Mutex<VecDeque<String>>> =
    LazyLock::new(|| Mutex::new(VecDeque::with_capacity(CAPACITY)));

fn ring() -> MutexGuard<'static, VecDeque<String>> {
    RING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn logged(line: &str) {
    writeln!(std::io::stderr(), "{line}").ok();
    let mut ring = ring();
    if ring.len() == CAPACITY {
        ring.pop_front();
    }
    ring.push_back(line.to_owned());
}

pub fn recent(n: usize) -> Vec<String> {
    ring().iter().rev().take(n).rev().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_lines_are_kept_in_their_order() {
        for number in 0..=CAPACITY {
            logged(&number.to_string());
        }
        assert_eq!(ring().len(), CAPACITY);
        assert_eq!(recent(2), ["1999", "2000"]);
    }
}
