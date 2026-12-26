use serde::Serialize;
use xrf_world::WorldSoundAcousticsReport;

/// Acoustics of a scene for agents, from [`WorldSoundAcousticsReport`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundAcousticsReading<'a> {
  /// Reason the scene plays dry, with only distance and panning; null while the acoustics run.
  pub(crate) failure: Option<&'a str>,
  /// Number of traced triangles; null while the level's walls are built or when it has none.
  pub(crate) triangles: Option<u32>,
  /// Reason the walls have no effect while the acoustics run.
  pub(crate) geometry_failure: Option<&'a str>,
  /// Decay times of the listener's reverb in seconds, by band: below 800 Hz, to 8 kHz, above.
  pub(crate) reverb_times_s: [f32; 3],
  /// Milliseconds it took to read and build the walls.
  pub(crate) build_ms: f32,
  /// Milliseconds of the last simulation of the direct sound paths through the walls.
  pub(crate) direct_ms: f32,
  /// Milliseconds of the last simulation of the reverb.
  pub(crate) reflections_ms: f32,
}

impl<'a> GameSoundAcousticsReading<'a> {
  /// Creates the reading of `acoustics`.
  pub(crate) fn of(acoustics: &'a WorldSoundAcousticsReport) -> Self {
    Self {
      failure: acoustics.failure.as_deref(),
      triangles: acoustics.triangles,
      geometry_failure: acoustics.geometry_failure.as_deref(),
      reverb_times_s: acoustics.reverb_times,
      build_ms: acoustics.build_ms,
      direct_ms: acoustics.direct_ms,
      reflections_ms: acoustics.reflections_ms,
    }
  }
}
