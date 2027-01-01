use std::fmt;
use std::sync::{Arc, OnceLock};

use crate::session::record::game_replay_outcome::GameReplayOutcome;
use crate::session::record::game_replay_parted_field::GameReplayPartedField;

/// Shared slot of a replay's verdict, set once at the recording's end.
pub(crate) type GameReplayVerdictSlot = Arc<OnceLock<GameReplayVerdict>>;

/// Verdict of a replay at its recording's end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameReplayVerdict {
  /// End tick of the recording.
  pub end: u64,
  /// Number of digests that matched before any mismatch.
  pub matched: usize,
  /// Number of digests in the recording up to its end.
  pub recorded: usize,
  /// Tick of the first mismatched digest; `None` when every digest matched.
  pub parted_at: Option<u64>,
  /// Fields that differed at any digest since `parted_at`, in the order they first did; `None` for a recording that
  /// names no fields.
  pub parted_fields: Option<Vec<GameReplayPartedField>>,
  /// Whether the replay was recorded again, so mismatches are expected.
  pub is_recorded_again: bool,
}

impl GameReplayVerdict {
  /// Returns the outcome: passed when every digest matched or the replay was recorded again, else parted.
  pub fn get_outcome(&self) -> GameReplayOutcome {
    if self.parted_at.is_none() || self.is_recorded_again {
      GameReplayOutcome::Passed
    } else {
      GameReplayOutcome::Parted
    }
  }
}

impl fmt::Display for GameReplayVerdict {
  /// Formats the verdict for the log: every digest matched, the recording holds none, or the first mismatch, the count
  /// before it and the differing fields by tick.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self.parted_at {
      None if self.recorded == 0 => write!(
        formatter,
        "The replay reached its recording's end at tick {}, which holds no state digest to compare",
        self.end
      ),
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
          Some(fields) => {
            for (index, parted) in fields.chunk_by(|field, next| field.tick == next.tick).enumerate() {
              let paths: Vec<&str> = parted.iter().map(|field| field.path.as_str()).collect();

              write!(
                formatter,
                "{} by tick {} in {}",
                if index == 0 { ", the state parting" } else { ";" },
                parted[0].tick,
                paths.join(", ")
              )?;
            }

            Ok(())
          }
          None => write!(formatter, "; the recording names no fields"),
        }
      }
    }
  }
}
