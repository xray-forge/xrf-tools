use std::time::{Duration, Instant};

use crate::thread::loss_backoff::LossBackoff;
use crate::thread::retry_backoff::RetryBackoff;

#[test]
fn pauses_after_losses_that_follow_soon_and_longer_after_each() {
  let mut backoff: LossBackoff = LossBackoff::default();
  let mut now: Instant = Instant::now();

  assert_eq!(backoff.lose(now), None, "the first restarts at once");

  for pause in [2, 4, 8, 16, 32, 64, 64] {
    now += Duration::from_secs(5);

    assert_eq!(backoff.lose(now), Some(Duration::from_secs(pause)));
  }

  now += RetryBackoff::LONGEST + LossBackoff::CALM;
  assert_eq!(backoff.lose(now), None, "a loss after a calm time is a first one");
}
