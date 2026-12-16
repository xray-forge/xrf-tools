use std::fmt;
use std::sync::{Arc, OnceLock};

use crate::session::record::game_replay_outcome::GameReplayOutcome;

/// A replay's verdict shared between its check, which sets it once at the recording's end, and its readers.
pub(crate) type GameReplayVerdictSlot = Arc<OnceLock<GameReplayVerdict>>;

/// How a replay met its recording by the recording's end: the digests matched before any parting, the tick it parted
/// by and the fields it parted in, if it did, and whether it was being recorded again, where a parting is expected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameReplayVerdict {
  /// Recording's end tick.
  pub end: u64,
  /// Digests that matched before any parting.
  pub matched: usize,
  /// Digests the recording holds up to its end.
  pub recorded: usize,
  /// Tick by which the replay parted from its recording; `None` when every digest matched.
  pub parted_at: Option<u64>,
  /// The fields the state parted in at `parted_at`, by path, empty when it did not part; `None` for a recording that
  /// names no fields.
  pub parted_fields: Option<Vec<String>>,
  /// Whether the replay was recorded again, its partings expected.
  pub is_recorded_again: bool,
}

impl GameReplayVerdict {
  /// Returns whether the replay passed: every digest matched, or it was recorded again; else it parted.
  pub fn get_outcome(&self) -> GameReplayOutcome {
    if self.parted_at.is_none() || self.is_recorded_again {
      GameReplayOutcome::Passed
    } else {
      GameReplayOutcome::Parted
    }
  }
}

impl fmt::Display for GameReplayVerdict {
  /// Formats as the log tells the end: all matched, or where it parted and how many matched before.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self.parted_at {
      None => write!(
        formatter,
        "The replay followed its recording to its end at tick {}: all {} state digests matched",
        self.end, self.recorded
      ),
      Some(tick) => {
        write!(
          formatter,
          "The replay reached its recording's end at tick {} having parted from it by tick {tick}: {} of {} state \
           digests matched before",
          self.end, self.matched, self.recorded
        )?;

        match &self.parted_fields {
          Some(fields) => write!(formatter, ", the state parting in fields {}", fields.join(", ")),
          None => write!(formatter, "; the recording names no fields"),
        }
      }
    }
  }
}
