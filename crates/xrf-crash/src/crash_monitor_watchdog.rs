use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use xrf_process::Process;

/// Watchdog that ends a monitor stuck in one call. The program waits for each call without a limit of its own, and is
/// let go when the monitor's sockets close.
#[derive(Default)]
pub(crate) struct CrashMonitorWatchdog {
  /// Start of the call that runs now.
  entered: Arc<Mutex<Option<Instant>>>,
}

impl CrashMonitorWatchdog {
  /// Time one call may take, the writing of a dump included.
  pub(crate) const LIMIT: Duration = Duration::from_secs(10);

  /// Pause between looks at the call.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Starts the watchdog on a thread that lasts as long as the process. A call may take `limit`.
  pub(crate) fn start(limit: Duration) -> Self {
    let watchdog: Self = Self::default();
    let entered: Arc<Mutex<Option<Instant>>> = Arc::clone(&watchdog.entered);

    thread::spawn(move || {
      while !Self::read(&entered).is_some_and(|entered| entered.elapsed() > limit) {
        thread::sleep(Self::PERIOD);
      }

      Process::terminate_current(1)
    });

    watchdog
  }

  pub(crate) fn enter(&self) {
    *self.entered.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
  }

  pub(crate) fn leave(&self) {
    *self.entered.lock().unwrap_or_else(PoisonError::into_inner) = None;
  }

  fn read(entered: &Mutex<Option<Instant>>) -> Option<Instant> {
    *entered.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
