/// State of a scene's acoustics as of its last tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioAcousticsReport {
  /// Reason the scene plays dry, by distance and panning alone, or `None` while the acoustics run.
  pub failure: Option<String>,
  /// Number of triangles the simulation traces, or `None` while the geometry is built or when there is none.
  pub triangles: Option<u32>,
  /// Reason the walls have no effect while the acoustics run: the scene has no geometry, or the geometry failed.
  pub geometry_failure: Option<String>,
  /// Decay time of the listener's reverb in each band (below 800 Hz, to 8 kHz, above), in seconds.
  pub reverb_times: [f32; 3],
  /// Time taken to read and build the geometry, in milliseconds.
  pub build_ms: f32,
  /// Duration of the last occlusion simulation, in milliseconds.
  pub direct_ms: f32,
  /// Duration of the last reverb simulation, in milliseconds.
  pub reflections_ms: f32,
}
