use serde::{Deserialize, Serialize};

use crate::wire::game_frame_section::GameFrameSection;

/// What a read asks the game to answer as JSON, named by `what`: what one developer panel shows, read through the
/// panel's own read. Counts left out take the panel's own; the game bounds every count and span it is given.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum GameReadSubject {
  /// Where the game stands: its level, tick, time of day and factor, the camera, A-Life's counts, whether a replay
  /// plays.
  Status,
  /// Where A-Life stands, its last update, and up to `rows` online objects and squads nearest the player.
  Alife {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// One object of the registry by the id `inspect` takes; named apart from the request's own `id`, which shares its
  /// line.
  Object { object_id: u64 },
  /// The latest frame report's `sections`, the frame times summed over the last `seconds`.
  Frame {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sections: Option<Vec<GameFrameSection>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seconds: Option<f32>,
  },
  /// The weather presentation plays and the view's report of it, with the time of day.
  Weather,
  /// What the level shown plays and how it is heard, up to `voices` voices, the loudest first.
  Sound {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    voices: Option<u64>,
  },
}
