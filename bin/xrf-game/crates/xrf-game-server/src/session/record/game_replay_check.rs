use std::sync::{Arc, OnceLock};

use xrf_collections::{BTreeMap, VecDeque};
use xrf_game_loop::{LoopObserver, LoopStepper};
use xrf_game_state::{GameCommand, GameState, GameStateDigest, GameStateDigests};

use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_replay_parted_field::GameReplayPartedField;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};

/// Check of a replay against the digests of its recording, part by part, as a load starts another range of ticks.
///
/// The first mismatch is logged with its tick and the fields that differ. After it only the fields are compared, so the
/// verdict names every field that differed and since when, the cause before its effects. Mismatches and the verdict are
/// logged as errors, or as information for a replay recorded again.
pub(crate) struct GameReplayCheck {
  /// Recorded digests by tick of each part, from the one replaying on.
  parts: VecDeque<BTreeMap<u64, GameRecordedDigest>>,
  /// Fields named by the recording, in the order each digest holds their values; empty in a recording that names no
  /// fields.
  fields: Vec<String>,
  /// End tick of the recording, counted in its last part.
  end: u64,
  /// Number of digests in the recording up to its end.
  recorded: usize,
  matched: usize,
  /// Tick of the first mismatched digest.
  parted_at: Option<u64>,
  /// Fields that differed at any digest since `parted_at`, in the order they first did.
  parted_fields: Vec<GameReplayPartedField>,
  /// Whether the replay is recorded again, so mismatches are logged as information.
  is_recorded_again: bool,
  /// Verdict, set once at the end.
  verdict: GameReplayVerdictSlot,
}

impl GameReplayCheck {
  /// Creates the check of a replay without loads, up to tick `end`. `digests` are by tick and hold the values of
  /// `fields`.
  #[cfg(test)]
  pub(crate) fn new(digests: BTreeMap<u64, GameRecordedDigest>, end: u64, fields: Vec<String>) -> Self {
    Self::of_parts(vec![digests], end, fields)
  }

  /// Creates the check of a replay up to tick `end` of its last part. `parts` holds the digests of each part by tick,
  /// with the values of `fields`.
  pub(crate) fn of_parts(parts: Vec<BTreeMap<u64, GameRecordedDigest>>, end: u64, fields: Vec<String>) -> Self {
    let last: usize = parts.len().saturating_sub(1);
    let recorded: usize = parts
      .iter()
      .enumerate()
      .map(|(index, digests)| {
        if index == last {
          digests.range(..=end).count()
        } else {
          digests.len()
        }
      })
      .sum();

    Self {
      parts: VecDeque::from(parts),
      fields,
      end,
      recorded,
      matched: 0,
      parted_at: None,
      parted_fields: Vec::new(),
      is_recorded_again: false,
      verdict: Arc::new(OnceLock::new()),
    }
  }

  /// Marks the replay as recorded again, so mismatches are logged as information.
  pub(crate) fn recorded_again(self) -> Self {
    Self {
      is_recorded_again: true,
      ..self
    }
  }

  /// Returns the shared slot of the verdict, set at the replay's end.
  pub(crate) fn share_verdict(&self) -> GameReplayVerdictSlot {
    Arc::clone(&self.verdict)
  }

  /// Returns the number of digests that matched so far.
  #[cfg(test)]
  pub(crate) fn count_matched(&self) -> usize {
    self.matched
  }

  /// Returns the tick of the first mismatched digest; `None` while the replay matches.
  #[cfg(test)]
  pub(crate) fn get_parted_at(&self) -> Option<u64> {
    self.parted_at
  }

  /// Compares `state` with the digest recorded at `tick`, if any: whole until the first mismatch, then by field.
  pub(crate) fn compare(&mut self, tick: u64, state: &GameState) {
    let Some(recorded) = self.parts.front().and_then(|digests| digests.get(&tick)) else {
      return;
    };

    if self.parted_at.is_some() {
      let parted: Vec<String> = self.find_parted_fields(recorded, tick, state);

      self.add_parted_fields(tick, parted);

      return;
    }

    let digest: String = GameStateDigest::of(tick, state).to_string();

    if digest == recorded.whole {
      self.matched += 1;

      return;
    }

    let parted: Vec<String> = self.find_parted_fields(recorded, tick, state);
    let fields: String = if self.fields.is_empty() {
      String::from("; the recording names no fields")
    } else {
      format!(", parting in fields {}", parted.join(", "))
    };

    log::log!(
      self.get_parting_level(),
      "The replay parted from its recording by tick {tick}: the state's digest is {digest}, recorded {}{fields}",
      recorded.whole
    );
    self.parted_at = Some(tick);
    self.add_parted_fields(tick, parted);
  }

  /// Finds the fields in which `state` at `tick` differs from `recorded`, by path; empty for a recording that names no
  /// fields.
  fn find_parted_fields(&self, recorded: &GameRecordedDigest, tick: u64, state: &GameState) -> Vec<String> {
    if self.fields.is_empty() {
      return Vec::new();
    }

    recorded.find_parted_fields(&self.fields, &GameStateDigests::of(tick, state))
  }

  /// Adds the fields `paths` that differ at `tick` for the first time.
  fn add_parted_fields(&mut self, tick: u64, paths: Vec<String>) {
    for path in paths {
      if !self.parted_fields.iter().any(|field| field.path == path) {
        self.parted_fields.push(GameReplayPartedField { path, tick });
      }
    }
  }

  /// Logs the verdict and sets it in the shared slot.
  fn conclude(&self) {
    let verdict: GameReplayVerdict = GameReplayVerdict {
      end: self.end,
      matched: self.matched,
      recorded: self.recorded,
      parted_at: self.parted_at,
      parted_fields: (!self.fields.is_empty()).then(|| self.parted_fields.clone()),
      is_recorded_again: self.is_recorded_again,
    };
    let level: log::Level = match verdict.parted_at {
      None => log::Level::Info,
      Some(_) => self.get_parting_level(),
    };

    log::log!(level, "{verdict}");
    // Never fails, as the end tick is stepped once.
    let _ = self.verdict.set(verdict);
  }

  /// Returns the log level of a mismatch: an error, or information for a replay recorded again.
  fn get_parting_level(&self) -> log::Level {
    if self.is_recorded_again {
      log::Level::Info
    } else {
      log::Level::Error
    }
  }
}

impl LoopObserver<GameState> for GameReplayCheck {
  fn on_commands(&mut self, _tick: u64, _commands: &[GameCommand]) {}

  fn on_step(&mut self, stepper: &LoopStepper<GameState>) {
    let tick: u64 = stepper.get_time().tick;
    let is_last: bool = self.parts.len() <= 1;

    // The replay is over once concluded. Live play after it is not checked, even when a load returns to the recording's
    // ticks.
    if self.verdict.get().is_some() || (is_last && tick > self.end) {
      return;
    }

    self.compare(tick, stepper.get_state());

    if is_last && tick == self.end {
      self.conclude();
    }
  }

  fn on_restore(&mut self, _from: u64, _stepper: &LoopStepper<GameState>) {
    // A load starts the next part. The last part's digests stay, as a live load may follow the replay's end.
    if self.parts.len() > 1 {
      self.parts.pop_front();
    }
  }
}
