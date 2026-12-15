use serde::Serialize;
use xrf_world::WorldSoundAcousticsReport;

/// How the host's acoustics shape a scene's sound as agents read it, every time named with its unit, as
/// [`WorldSoundAcousticsReport`] keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundAcousticsReading<'a> {
  /// Why the scene plays dry, placed by distance and panning alone; null while the acoustics run.
  pub(crate) failure: Option<&'a str>,
  /// The triangles the acoustics trace; null while the level's walls are built or where there are none.
  pub(crate) triangles: Option<u32>,
  /// Why the walls shape nothing though the acoustics run.
  pub(crate) geometry_failure: Option<&'a str>,
  /// The listener's reverb, each band's decay time in seconds (below 800 Hz, to 8 kHz, above).
  pub(crate) reverb_times_s: [f32; 3],
  /// How long the walls took to read and build.
  pub(crate) build_ms: f32,
  /// How long the last simulation of the sounds' ways through the walls took.
  pub(crate) direct_ms: f32,
  /// How long the last simulation of the reverb took.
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
