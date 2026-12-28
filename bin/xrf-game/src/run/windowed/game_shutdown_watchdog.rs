use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::run::windowed::game_shutdown_step::GameShutdownStep;

/// Watchdog of a shutdown, which ends one that takes too long. Dropping it ends the watch.
pub(crate) struct GameShutdownWatchdog {
  steps: Sender<GameShutdownStep>,
}

impl GameShutdownWatchdog {
  /// Starts watching a shutdown at its first `step`. Past `limit`, `expire` is called on the watchdog's thread with the
  /// step it is stuck in.
  ///
  /// A thread that does not start is logged, and the shutdown then has no limit.
  pub(crate) fn start(
    step: GameShutdownStep,
    limit: Duration,
    expire: impl FnOnce(GameShutdownStep) + Send + 'static,
  ) -> Self {
    let (steps, entered): (Sender<GameShutdownStep>, Receiver<GameShutdownStep>) = mpsc::channel();
    let started: Instant = Instant::now();

    if let Err(error) = thread::Builder::new()
      .name(String::from("game shutdown watchdog"))
      .spawn(move || {
        if let Some(stuck) = Self::watch(&entered, step, started, limit) {
          expire(stuck);
        }
      })
    {
      log::error!("The shutdown watchdog's thread did not start: {error}");
    }

    Self { steps }
  }

  /// Notes that the shutdown is now at `step`.
  pub(crate) fn enter(&self, step: GameShutdownStep) {
    // Without its thread nothing watches the steps.
    let _ = self.steps.send(step);
  }

  /// Follows the steps `entered` until the watchdog drops, or returns the current one once `limit` has passed since
  /// `started`.
  fn watch(
    entered: &Receiver<GameShutdownStep>,
    mut step: GameShutdownStep,
    started: Instant,
    limit: Duration,
  ) -> Option<GameShutdownStep> {
    loop {
      match entered.recv_timeout(limit.saturating_sub(started.elapsed())) {
        Ok(next) => step = next,
        Err(RecvTimeoutError::Timeout) => return Some(step),
        Err(RecvTimeoutError::Disconnected) => return None,
      }
    }
  }
}
