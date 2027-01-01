use std::time::{Duration, Instant};

/// Wait that ends exactly at a set time: it sleeps most of the way, then spins, since a sleep wakes late.
pub(crate) struct SpinSleep;

impl SpinSleep {
  /// Final part of a wait that is spun rather than slept, since a sleep can wake up to this late.
  pub(crate) const SPUN: Duration = Duration::from_micros(1500);

  /// Waits until `due`; returns at once when it has passed.
  ///
  /// The spin never yields: with every core busy, Windows gives a yielded core away for a whole time slice, which ends
  /// the wait up to 15 ms late.
  pub(crate) fn until(due: Instant) {
    loop {
      let left: Duration = due.saturating_duration_since(Instant::now());

      if left.is_zero() {
        return;
      }

      match left.checked_sub(Self::SPUN) {
        Some(sleep) if !sleep.is_zero() => std::thread::sleep(sleep),
        _ => std::hint::spin_loop(),
      }
    }
  }
}
