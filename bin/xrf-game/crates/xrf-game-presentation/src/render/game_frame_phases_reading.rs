use serde::Serialize;
use xrf_renderer_contract::RenderFramePhases;

/// Phases of the render thread for agents, from [`RenderFramePhases`], in mean milliseconds a frame over the report's
/// span.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameFramePhasesReading {
  /// Advancing cameras and weather, feeding the scenes and uploading textures.
  pub(crate) update_ms: f32,
  /// Waiting for the window's next image.
  pub(crate) acquire_ms: f32,
  /// Requesting the resources each view draws with.
  pub(crate) load_ms: f32,
  /// Preparing uniforms, culling arguments, lights, particles and water.
  pub(crate) prepare_ms: f32,
  /// Recording the passes of the level and the window.
  pub(crate) record_ms: f32,
  /// Preparing the pipelines of the window pass.
  pub(crate) compose_ms: f32,
  /// Encoding the recorded passes into commands of the graphics API.
  pub(crate) encode_ms: f32,
  /// Submitting the encoded frame to the queue.
  pub(crate) submit_ms: f32,
  /// Presenting the frame.
  pub(crate) present_ms: f32,
}

impl GameFramePhasesReading {
  /// Creates the reading of `phases`.
  pub fn of(phases: &RenderFramePhases) -> Self {
    Self {
      update_ms: phases.update,
      acquire_ms: phases.acquire,
      load_ms: phases.load,
      prepare_ms: phases.prepare,
      record_ms: phases.record,
      compose_ms: phases.compose,
      encode_ms: phases.encode,
      submit_ms: phases.submit,
      present_ms: phases.present,
    }
  }
}
