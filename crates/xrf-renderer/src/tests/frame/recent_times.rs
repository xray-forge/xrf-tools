use std::time::Duration;

use crate::frame::timing::pacing::recent_times::RecentTimes;

#[test]
fn answers_the_slowest_time_until_the_window_is_full() {
  let mut times: RecentTimes = RecentTimes::default();

  assert_eq!(times.get_slowest(), None);

  times.push(Duration::from_millis(3));
  times.push(Duration::from_millis(7));
  times.push(Duration::from_millis(5));
  assert_eq!(times.get_slowest(), Some(Duration::from_millis(7)));
}

#[test]
fn leaves_lone_hitches_out_of_a_full_window_and_forgets_old_times() {
  let mut times: RecentTimes = RecentTimes::default();

  for _ in 0..RecentTimes::KEPT - RecentTimes::LEFT_OUT {
    times.push(Duration::from_millis(4));
  }

  for _ in 0..RecentTimes::LEFT_OUT {
    times.push(Duration::from_millis(50));
  }

  assert_eq!(times.get_slowest(), Some(Duration::from_millis(4)));

  times.push(Duration::from_millis(9));
  assert_eq!(times.get_slowest(), Some(Duration::from_millis(9)));

  for _ in 0..RecentTimes::KEPT {
    times.push(Duration::from_millis(2));
  }

  assert_eq!(times.get_slowest(), Some(Duration::from_millis(2)));
}
