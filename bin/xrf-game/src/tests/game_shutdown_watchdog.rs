use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use crate::run::windowed::game_shutdown_step::GameShutdownStep;
use crate::run::windowed::game_shutdown_watchdog::GameShutdownWatchdog;

const WAIT: Duration = Duration::from_secs(5);

fn start(limit: Duration) -> (GameShutdownWatchdog, Receiver<GameShutdownStep>) {
  let (sender, expired): (Sender<GameShutdownStep>, Receiver<GameShutdownStep>) = mpsc::channel();

  (
    GameShutdownWatchdog::start(GameShutdownStep::Screen, limit, move |step| {
      sender.send(step).expect("the test awaits it");
    }),
    expired,
  )
}

#[test]
fn names_the_step_a_shutdown_past_its_limit_is_stuck_in() {
  let (watchdog, expired) = start(Duration::from_millis(100));

  watchdog.enter(GameShutdownStep::Settings);
  watchdog.enter(GameShutdownStep::Game);

  assert_eq!(expired.recv_timeout(WAIT), Ok(GameShutdownStep::Game));
}

#[test]
fn never_expires_once_the_shutdown_ended() {
  let (watchdog, expired) = start(WAIT);

  watchdog.enter(GameShutdownStep::Renderer);
  drop(watchdog);

  // The watchdog's thread ends at once and drops the sender unused.
  assert_eq!(expired.recv_timeout(WAIT), Err(RecvTimeoutError::Disconnected));
}
