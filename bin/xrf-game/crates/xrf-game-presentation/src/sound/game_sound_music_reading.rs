use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldSoundMusicReport;

/// Level music for agents, from [`WorldSoundMusicReport`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundMusicReading<'a> {
  /// Name of the playing track; null between tracks.
  pub(crate) track: Option<&'a str>,
  /// Milliseconds the track has played.
  #[serde(with = "xrf_units::duration_ms")]
  pub(crate) position_ms: Duration,
  /// Length of the track in milliseconds; zero between tracks.
  #[serde(with = "xrf_units::duration_ms")]
  pub(crate) length_ms: Duration,
  /// Level milliseconds until the next pick; zero while a track plays.
  #[serde(with = "xrf_units::duration_ms")]
  pub(crate) wait_ms: Duration,
  /// Track picked by hand; null while the schedule picks.
  pub(crate) chosen: Option<&'a str>,
  /// Names of the level's tracks, sorted.
  pub(crate) tracks: &'a [String],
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
