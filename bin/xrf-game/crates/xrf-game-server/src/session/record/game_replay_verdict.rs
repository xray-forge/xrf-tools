use std::fmt;
use std::sync::{Arc, OnceLock};

use crate::session::record::game_replay_outcome::GameReplayOutcome;
use crate::session::record::game_replay_parted_field::GameReplayPartedField;

/// A replay's verdict shared between its check, which sets it once at the recording's end, and its readers.
pub(crate) type GameReplayVerdictSlot = Arc<OnceLock<GameReplayVerdict>>;

/// How a replay met its recording by the recording's end: the digests matched before any parting, the tick it parted
/// by and every field it parted in from there to the end, if it did, and whether it was being recorded again, where a
/// parting is expected.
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
  /// Each field the state parted in at any digest since `parted_at`, in the order they parted, empty when it did not
  /// part; `None` for a recording that names no fields.
  pub parted_fields: Option<Vec<GameReplayPartedField>>,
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
  /// Formats as the log tells the end: all matched, or where it parted, how many matched before and the fields that
  /// parted by each tick.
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
