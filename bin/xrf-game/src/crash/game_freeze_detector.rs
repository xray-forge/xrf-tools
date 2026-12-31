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
  /// Looks for which the run has been frozen, with the freeze as last told; `None` while it is not.
  frozen: Option<(u32, GameFreeze)>,
  /// Freezes found.
  count: usize,
}

impl GameFreezeDetector {
  /// Time between two looks.
  pub(crate) const PERIOD: Duration = Duration::from_secs(1);

  /// Looks after which a thread that stays in one turn is a freeze: 30 s, far above the longest load of a turn on
  /// a slow machine.
  pub(crate) const LIMIT: u32 = 30;

  /// Looks after which a thread is named beside the one that reached the limit, as it may have stopped later.
  const NAMED: u32 = Self::LIMIT / 2;

  /// Freezes told of a run: as many as get a dump, with one left for a panic. A run that keeps freezing tells nothing
  /// new.
  pub(crate) const MOST: usize = CrashClient::ASKED_DUMPS - 1;

  /// Looks at the `pulses` of the run's threads, and returns a freeze's start, spread or end.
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

    let Some((looks, told)) = &mut self.frozen else {
      if longest < Self::LIMIT || self.count == Self::MOST {
        return None;
      }

      let freeze: GameFreeze = Self::describe(&self.threads);

      self.frozen = Some((longest, freeze.clone()));
      self.count += 1;

      return Some(GameCrashEvent::Frozen(freeze));
    };

    if longest < Self::LIMIT {
      let seconds: u32 = Self::count_seconds(*looks);

      self.frozen = None;

      return Some(GameCrashEvent::Unfrozen { seconds });
    }

    // Counted on its own, since the thread that stands still longest may change.
    *looks += 1;

    let is_told = |name: &str| told.threads.iter().any(|thread| thread.name == name);

    if self
      .threads
      .iter()
      .all(|(pulse, looks)| *looks < Self::LIMIT || is_told(pulse.name))
    {
      return None;
    }

    told.add(Self::describe(&self.threads));

    Some(GameCrashEvent::Spread(told.clone()))
  }

  /// Describes the threads that stand still, the longest first.
  fn describe(threads: &[(ThreadPulse, u32)]) -> GameFreeze {
    // The main thread is the first to have a heartbeat, and it waits for others rather than they for it, so of threads
    // that stopped at the same look the last comes first.
    let mut threads: Vec<GameFrozenThread> = threads
      .iter()
      .rev()
      .filter(|(_, looks)| *looks >= Self::NAMED)
      .map(|(pulse, looks)| GameFrozenThread {
        name: String::from(pulse.name),
        id: pulse.thread.0,
        seconds: Self::count_seconds(*looks),
      })
      .collect();

    threads.sort_by_key(|thread| std::cmp::Reverse(thread.seconds));

    GameFreeze { threads, end: None }
  }

  fn count_seconds(looks: u32) -> u32 {
    (Self::PERIOD * looks).as_secs() as u32
  }
}
