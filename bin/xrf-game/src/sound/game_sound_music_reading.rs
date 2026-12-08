use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldSoundMusicReport;

/// Where a level's music stands as agents read it, its times named with their units, as [`WorldSoundMusicReport`]
/// keeps them.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundMusicReading<'a> {
  /// The track playing, by its entry's name; null between tracks.
  pub track: Option<&'a str>,
  /// Milliseconds it has played.
  #[serde(with = "xrf_units::duration_ms")]
  pub position_ms: Duration,
  /// Milliseconds it plays, nought between tracks.
  #[serde(with = "xrf_units::duration_ms")]
  pub length_ms: Duration,
  /// Level milliseconds until the next pick, zero while a track plays.
  #[serde(with = "xrf_units::duration_ms")]
  pub wait_ms: Duration,
  /// The track played by hand in place of the schedule; null while the schedule picks.
  pub chosen: Option<&'a str>,
  /// Every track the level has, by name, sorted.
  pub tracks: &'a [String],
}

impl<'a> GameSoundMusicReading<'a> {
  /// Creates the reading of `music`.
  pub(crate) fn of(music: &'a WorldSoundMusicReport) -> Self {
    Self {
      track: music.track.as_deref(),
      position_ms: music.position,
      length_ms: music.length,
      wait_ms: music.wait,
      chosen: music.chosen.as_deref(),
      tracks: &music.tracks,
    }
  }
}
