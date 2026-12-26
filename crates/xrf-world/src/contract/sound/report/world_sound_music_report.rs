use std::time::Duration;

use serde::{Deserialize, Serialize};

/// State of a level's music: the current track and its progress, or the wait until the next pick.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSoundMusicReport {
  /// Entry name of the current track; `None` between tracks.
  pub track: Option<String>,
  /// Time played so far.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub position: Duration,
  /// Length of the track; zero between tracks.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub length: Duration,
  /// Level time until the next pick; zero while a track plays.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub wait: Duration,
  /// Track chosen by hand in place of the schedule; `None` while the schedule picks.
  pub chosen: Option<String>,
  /// Names of every track of the level, sorted.
  pub tracks: Vec<String>,
}
