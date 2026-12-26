use std::time::Duration;

use xrf_collections::HashMap;

use crate::acoustics::scene::scene_geometry_state::SceneGeometryState;
use crate::acoustics::scene::source_acoustics::SourceAcoustics;

/// Latest result of a scene's simulation: each source's occlusion, the listener's reverb, and the state of the
/// geometry.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SceneAcousticsState {
  pub(crate) sources: HashMap<u64, SourceAcoustics>,
  /// Reverb decay time around the listener in each band, in seconds.
  pub(crate) reverb_times: [f32; 3],
  pub(crate) geometry: SceneGeometryState,
  pub(crate) direct_time: Duration,
  pub(crate) reflections_time: Duration,
}

impl SceneAcousticsState {
  /// Creates a state without sources or reverb.
  pub(crate) fn new(geometry: SceneGeometryState) -> Self {
    Self {
      sources: HashMap::new(),
      reverb_times: [0.0; 3],
      geometry,
      direct_time: Duration::ZERO,
      reflections_time: Duration::ZERO,
    }
  }
}
