use serde::{Deserialize, Serialize};

use crate::wire::game_frame_section::GameFrameSection;

/// What a read asks the game to answer as JSON, named by `what`: what one developer panel shows, read through the
/// panel's own read. Counts left out take the panel's own; one past its bound is refused (`check`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum GameReadSubject {
  /// Where the game stands: its level, tick, time of day and factor, the camera, A-Life's counts, whether a replay
  /// plays, and what presentation shows.
  Status,
  /// Where A-Life stands, its last update, and up to `rows` online objects and squads nearest the player.
  Alife {
    /// Rows of objects and of squads, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// One object of the registry by the id `inspect` takes; named apart from the request's own `id`, which shares its
  /// line.
  Object {
    /// The object's id, at most [`Self::MOST_OBJECT_ID`].
    object_id: u64,
  },
  /// The latest frame report's `sections`, the frame times summed over the last `seconds`.
  Frame {
    /// The sections answered, `GameFrameSection::DEFAULT` unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sections: Option<Vec<GameFrameSection>>,
    /// How far back the frame times are summed, above 0 and at most [`Self::MOST_SECONDS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seconds: Option<f32>,
  },
  /// The weather presentation plays and the view's report of it, with the time of day.
  Weather,
  /// What the level shown plays and how it is heard, up to `voices` voices, the loudest first.
  Sound {
    /// Voices listed, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    voices: Option<u64>,
  },
}

impl GameReadSubject {
  /// The most rows of objects and squads, or voices, a read may ask for: four times the panels' own.
  pub const MOST_ROWS: u64 = 200;

  /// The longest span the frame times may be summed over, in seconds: what the game keeps of them.
  pub const MOST_SECONDS: f32 = 10.0;

  /// The largest object id: the 53 bits an id holds, the largest whole number a JSON client writes exactly.
  pub const MOST_OBJECT_ID: u64 = (1 << 53) - 1;

  /// Why the read cannot be taken, none where it can: a count past [`Self::MOST_ROWS`], a span that is no finite number
  /// above 0 and at most [`Self::MOST_SECONDS`], or an id past [`Self::MOST_OBJECT_ID`].
  pub fn check(&self) -> Option<String> {
    match self {
      Self::Alife { rows: Some(rows) } => Self::check_rows("rows", *rows),
      Self::Sound { voices: Some(voices) } => Self::check_rows("voices", *voices),
      Self::Object { object_id } if *object_id > Self::MOST_OBJECT_ID => Some(format!(
        "{object_id} is no object id: an id is a number of at most 53 bits, as an alife row gives it"
      )),
      Self::Frame {
        seconds: Some(seconds), ..
      } if !(seconds.is_finite() && *seconds > 0.0 && *seconds <= Self::MOST_SECONDS) => Some(format!(
        "{seconds} is no span: give seconds above 0 and at most {}",
        Self::MOST_SECONDS
      )),
      _ => None,
    }
  }

  /// Why `count`, the argument `name`, cannot be read, none within [`Self::MOST_ROWS`].
  fn check_rows(name: &str, count: u64) -> Option<String> {
    (count > Self::MOST_ROWS).then(|| format!("'{name}' {count} is past the {} a read lists", Self::MOST_ROWS))
  }
}
