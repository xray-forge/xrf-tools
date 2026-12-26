use std::sync::{Arc, OnceLock};

use xrf_collections::{BTreeMap, VecDeque};
use xrf_game_loop::{LoopObserver, LoopStepper};
use xrf_game_state::{GameCommand, GameState, GameStateDigest, GameStateDigests};

use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_replay_parted_field::GameReplayPartedField;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};

/// Replay check against the recording: at each tick with a recorded digest the state digest is compared, part by part,
/// as a load the recording took starts the next part's ticks over. The first mismatch is logged with its tick and the
/// fields that moved, by the values the recording keeps of the fields its header names. From there on only the fields
/// are compared, so the verdict at the end names every field that moved and since when, the cause before what it
/// spread to. The verdict is logged, and handed to whoever shares it (`share_verdict`). Both are errors, or information
/// for a replay recorded again, whose digests are expected to have moved.
pub(crate) struct GameReplayCheck {
  /// Recorded digests by tick of each part not yet left, the one replaying first.
  parts: VecDeque<BTreeMap<u64, GameRecordedDigest>>,
  /// The fields the recording names, whose values each digest holds in this order; none in an older recording.
  fields: Vec<String>,
  /// End tick of the recording, in its last part.
  end: u64,
  /// Digests the recording holds up to its end.
  recorded: usize,
  matched: usize,
  /// Tick of the first mismatched digest.
  parted_at: Option<u64>,
  /// Each field the state parted in at any digest since `parted_at`, in the order they parted.
  parted_fields: Vec<GameReplayPartedField>,
  /// Whether the replay is recorded again, where a parting is information.
  is_recorded_again: bool,
  /// Verdict, set once at the end.
  verdict: GameReplayVerdictSlot,
}

impl GameReplayCheck {
  /// Creates a check of a replay with no load, up to tick `end`, against `digests` by tick, which hold the values of
  /// `fields`.
  #[cfg(test)]
  pub(crate) fn new(digests: BTreeMap<u64, GameRecordedDigest>, end: u64, fields: Vec<String>) -> Self {
    Self::of_parts(vec![digests], end, fields)
  }

  /// Creates a check of a replay up to tick `end` of its last part against each part's digests by tick, which hold the
  /// values of `fields`.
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

  /// Checks a replay recorded again, logging a parting as information.
  pub(crate) fn recorded_again(self) -> Self {
    Self {
      is_recorded_again: true,
      ..self
    }
  }

  /// Returns the verdict this check sets once the replay reaches its end, for the main thread to read.
  pub(crate) fn share_verdict(&self) -> GameReplayVerdictSlot {
    Arc::clone(&self.verdict)
  }

  /// Returns how many digests matched so far.
  #[cfg(test)]
  pub(crate) fn count_matched(&self) -> usize {
    self.matched
  }

  /// Returns the tick of the first mismatched digest; `None` while the replay matches.
  #[cfg(test)]
  pub(crate) fn get_parted_at(&self) -> Option<u64> {
    self.parted_at
  }

  /// Compares `state` at `tick` with the recording when it holds a digest for the tick: whole until the first mismatch,
  /// by field from it on.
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

  /// Returns the fields `state` at `tick` parts from `recorded` in, by path; none for a recording that names none.
  fn find_parted_fields(&self, recorded: &GameRecordedDigest, tick: u64, state: &GameState) -> Vec<String> {
    if self.fields.is_empty() {
      return Vec::new();
    }

    recorded.find_parted_fields(&self.fields, &GameStateDigests::of(tick, state))
  }

  /// Keeps those of `paths`, parted at `tick`, that had not parted before.
  fn add_parted_fields(&mut self, tick: u64, paths: Vec<String>) {
    for path in paths {
      if !self.parted_fields.iter().any(|field| field.path == path) {
        self.parted_fields.push(GameReplayPartedField { path, tick });
      }
    }
  }

  /// Logs the verdict at the end and hands it over.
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
    // Set once: the end tick is stepped once.
    let _ = self.verdict.set(verdict);
  }

  /// Returns the level a parting is logged at: an error, or information for a replay recorded again.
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

    // Concluded, the replay is over: live play after it, a load back to the recording's ticks included, is the
    // player's own.
    if self.verdict.get().is_some() || (is_last && tick > self.end) {
      return;
    }

    self.compare(tick, stepper.get_state());

    if is_last && tick == self.end {
      self.conclude();
    }
  }

  fn on_restore(&mut self, _from: u64, _stepper: &LoopStepper<GameState>) {
    // The load starts the next part's ticks; the last part's digests stay for a live load after the replay's end.
    if self.parts.len() > 1 {
      self.parts.pop_front();
    }
  }
}
