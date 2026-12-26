use serde::{Deserialize, Serialize};

/// Effect of the host's acoustics on a scene's sound: whether they run, the walls they trace, and the reverb around the
/// listener.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSoundAcousticsReport {
  /// Reason the scene plays dry, placed by distance and panning alone; `None` while the acoustics run.
  pub failure: Option<String>,
  /// Triangles the acoustics trace; `None` while the level's walls are being built or when there are none.
  pub triangles: Option<u32>,
  /// Reason the walls have no effect although the acoustics run.
  pub geometry_failure: Option<String>,
  /// Decay time of the listener's reverb per band (below 800 Hz, to 8 kHz, above), in seconds.
  pub reverb_times: [f32; 3],
  /// Time taken to read and build the walls, in milliseconds.
  pub build_ms: f32,
  /// Time taken by the last simulation of the sounds' paths through the walls, in milliseconds.
  pub direct_ms: f32,
  /// Time taken by the last reverb simulation, in milliseconds.
  pub reflections_ms: f32,
}
