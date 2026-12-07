use std::collections::BTreeMap;

use xrf_game_loop::{LoopObserver, LoopStepper};

use crate::record::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;

/// Replay check against the recording: at each tick with a recorded digest the state digest is compared. The first
/// mismatch is logged with its tick, and the end with the matched count: as errors, or as information for a replay
/// recorded again, whose digests are expected to have moved.
pub struct GameReplayCheck {
  /// Recorded digests by tick.
  digests: BTreeMap<u64, String>,
  /// End tick of the recording.
  end: u64,
  matched: usize,
  /// Tick of the first mismatched digest.
  parted_at: Option<u64>,
  /// Level a parting is logged at.
  parting_level: log::Level,
}

impl GameReplayCheck {
  /// Creates a check of a replay up to tick `end` against `digests` by tick.
  pub fn new(digests: BTreeMap<u64, String>, end: u64) -> Self {
    Self {
      digests,
      end,
      matched: 0,
      parted_at: None,
      parting_level: log::Level::Error,
    }
  }

  /// Checks a replay recorded again, logging a parting as information.
  pub fn recorded_again(self) -> Self {
    Self {
      parting_level: log::Level::Info,
      ..self
    }
  }

  /// Returns how many digests matched so far.
  pub fn count_matched(&self) -> usize {
    self.matched
  }

  /// Returns the tick of the first mismatched digest; `None` while the replay matches.
  pub fn get_parted_at(&self) -> Option<u64> {
    self.parted_at
  }

  /// Compares `state` at `tick` with the recording when it holds a digest for the tick and no mismatch happened yet.
  pub fn compare(&mut self, tick: u64, state: &GameState) {
    if self.parted_at.is_some() {
      return;
    }

    let Some(recorded) = self.digests.get(&tick) else {
      return;
    };
    let digest: String = GameStateDigest::of(tick, state).to_string();

    if digest == *recorded {
      self.matched += 1;
    } else {
      self.parted_at = Some(tick);
      log::log!(
        self.parting_level,
        "The replay parted from its recording by tick {tick}: the state's digest is {digest}, recorded {recorded}"
      );
    }
  }

  fn log_end(&self) {
    let count: usize = self.digests.range(..=self.end).count();

    match self.parted_at {
      None => log::info!(
        "The replay followed its recording to its end at tick {}: all {count} state digests matched",
        self.end
      ),
      Some(tick) => log::log!(
        self.parting_level,
        "The replay reached its recording's end at tick {} having parted from it by tick {tick}: {} of {count} state \
         digests matched before",
        self.end,
        self.matched
      ),
    }
  }
}

impl LoopObserver<GameState> for GameReplayCheck {
  fn on_commands(&mut self, _tick: u64, _commands: &[GameCommand]) {}

  fn on_step(&mut self, stepper: &LoopStepper<GameState>) {
    let tick: u64 = stepper.get_time().tick;

    if tick > self.end {
      return;
    }

    self.compare(tick, stepper.get_state());

    if tick == self.end {
      self.log_end();
    }
  }
}
