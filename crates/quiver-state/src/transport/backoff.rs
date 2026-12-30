use std::time::Duration;

const FIRST: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_secs(30);
const GROWTH: u32 = 2;

pub struct Backoff {
    next: Duration,
}

impl Default for Backoff {
    fn default() -> Self {
        Self { next: FIRST }
    }
}

impl Backoff {
    pub async fn wait(&mut self) {
        tokio::time::sleep(self.next).await;
        self.next = (self.next * GROWTH).min(LONGEST);
    }

    pub fn reset(&mut self) {
        self.next = FIRST;
    }
}

#[cfg(test)]
mod tests {
    use tokio::time::Instant;

    use super::*;

    async fn waited(backoff: &mut Backoff) -> u64 {
        let before = Instant::now();
        backoff.wait().await;
        before.elapsed().as_secs()
    }

    #[tokio::test(start_paused = true)]
    async fn each_wait_is_twice_the_last_up_to_half_a_minute() {
        let mut backoff = Backoff::default();
        for expected in [1, 2, 4, 8, 16, 30, 30] {
            assert_eq!(waited(&mut backoff).await, expected);
        }
        backoff.reset();
        assert_eq!(waited(&mut backoff).await, 1);
    }
}
