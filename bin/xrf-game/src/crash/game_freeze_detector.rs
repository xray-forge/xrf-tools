use std::time::Duration;

use xrf_crash::CrashClient;
use xrf_job::ThreadPulse;

use crate::crash::game_crash_event::GameCrashEvent;
use crate::crash::game_freeze::GameFreeze;
use crate::crash::game_frozen_thread::GameFrozenThread;

/// Detector of freezes in the heartbeats of a run's threads, looked at once a [`Self::PERIOD`].
///
/// It counts its own looks rather than time, so nothing froze while the whole process stood still: in a sleeping
/// computer or under a debugger.
#[derive(Debug, Default)]
pub(crate) struct GameFreezeDetector {
  /// Last pulse of each thread, with the looks for which it has been in the same turn.
  threads: Vec<(ThreadPulse, u32)>,
  /// Looks of the thread that stood still longest, while the run is frozen.
  frozen: Option<u32>,
  /// Freezes found.
  count: usize,
}

impl GameFreezeDetector {
  /// Time between two looks.
  pub(crate) const PERIOD: Duration = Duration::from_secs(1);

  /// Looks after which a thread that stays in one turn is a freeze: 20 s, far above the longest load of a turn.
  pub(crate) const LIMIT: u32 = 20;

  /// Looks after which a thread is named beside the one that reached the limit, as it may have stopped later.
  const NAMED: u32 = Self::LIMIT / 2;

  /// Freezes told of a run: as many as get a dump, with one left for a panic. A run that keeps freezing tells nothing
  /// new.
  pub(crate) const MOST: usize = CrashClient::ASKED_DUMPS - 1;

  /// Looks at the `pulses` of the run's threads, and returns the start or the end of a freeze.
  pub(crate) fn look(&mut self, pulses: Vec<ThreadPulse>) -> Option<GameCrashEvent> {
    self.threads = pulses
      .into_iter()
      .map(|pulse| {
        let looks: u32 = self
          .threads
          .iter()
          .find(|(earlier, _)| pulse.is_same_turn(earlier))
          .map_or(0, |(_, looks)| looks + 1);

        (pulse, looks)
      })
      .collect();

    let longest: u32 = self.threads.iter().map(|(_, looks)| *looks).max().unwrap_or_default();

    match self.frozen {
      Some(_) if longest >= Self::LIMIT => {
        self.frozen = Some(longest);

        None
      }
      Some(looks) => {
        self.frozen = None;

        Some(GameCrashEvent::Unfrozen {
          seconds: Self::to_seconds(looks),
        })
      }
      None if longest >= Self::LIMIT && self.count < Self::MOST => {
        self.frozen = Some(longest);
        self.count += 1;

        Some(GameCrashEvent::Frozen(self.describe()))
      }
      None => None,
    }
  }

  fn describe(&self) -> GameFreeze {
    let mut threads: Vec<GameFrozenThread> = self
      .threads
      .iter()
      .filter(|(_, looks)| *looks >= Self::NAMED)
      .map(|(pulse, looks)| GameFrozenThread {
        name: String::from(pulse.name),
        id: pulse.thread.0,
        seconds: Self::to_seconds(*looks),
      })
      .collect();

    threads.sort_by_key(|thread| std::cmp::Reverse(thread.seconds));

    GameFreeze { threads, end: None }
  }

  fn to_seconds(looks: u32) -> u32 {
    (Self::PERIOD * looks).as_secs() as u32
  }
}
