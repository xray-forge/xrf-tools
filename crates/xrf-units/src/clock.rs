use std::time::{SystemTime, UNIX_EPOCH};

use crate::duration::duration_to_millis;

/// Returns the wall clock in milliseconds since the Unix epoch, or zero for a clock set before it.
pub fn wall_clock_millis() -> u64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_or(0, duration_to_millis)
}

#[cfg(test)]
mod tests {
  use super::wall_clock_millis;

  const YEAR_2020: u64 = 1_577_836_800_000;

  #[test]
  fn reads_the_wall_clock_and_not_an_arbitrary_origin() {
    // A monotonic reading would be far below any date.
    assert!(wall_clock_millis() > YEAR_2020);
  }

  #[test]
  fn does_not_go_backwards_between_two_reads() {
    assert!(wall_clock_millis() <= wall_clock_millis());
  }
}
